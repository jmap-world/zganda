// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The breaks of a submission over STARTTLS on Stalwart: alice signs in and sends a message to
 * bob and to an outside address, which goes to the sink. The plain text before STARTTLS is cut
 * at protocol points. After it the stream is TLS, where a byte count is not a protocol point, so
 * the stream towards the client is cut at byte counts across the end of the exchange, to find
 * the cuts at which the client reports a failure and the message is delivered all the same.
 * Delivery is asked of bob's inbox, over JMAP on the published HTTPS port, and of the sink.
 */

import {
  type BreakPoint,
  type BreakResult,
  type Fault,
  plainBreaks,
  plainEnd,
  tlsCut,
  unbroken,
} from "./breaks";
import { COMMAND, accepted, submissionSteps } from "./submission-steps";
import { RefusalError, inOrder } from "../lib";
import { type Run, through } from "./broken";
import { accountId, call } from "./jmap";
import { child, list } from "../workflows";
import { faultText, resultOf, scanCuts, seenText, windowOf, yesNo } from "./verdicts";
import { Buffer } from "node:buffer";
import { OUTSIDE } from "./submission-check";
import type { ServerInfo } from "./info";
import { getRandomValues } from "node:crypto";
import { plainLengths } from "./break-imap";
import { sinkHolds } from "./sink";
import { sleep } from "bun";

const USING = ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"];
/** How long local delivery and the relay to the sink are given before they are asked. */
const DELIVERY_MILLISECONDS = 5000;
/** A cut beyond every byte of a submission, which lets it run whole. */
const SEARCH_TOP = 65_536;
/** How far below the first cut the client sees accepted the scan starts, and its step. */
const WINDOW_SPAN = 200;
const WINDOW_STEP = 4;
const TOKEN_BYTES = 6;
const ARGUMENTS = 1;
const NONE = 0;
const ONE = 1;
const HALF = 2;

/** Where a submission went: bob's inbox, and the sink for the outside copy. */
interface Delivery {
  readonly inbox: boolean;
  readonly sink: boolean;
}

const deliveryOf = async (info: ServerInfo, token: string): Promise<Delivery> => {
  const [answer] = await call(info, "bob", {
    methodCalls: [
      ["Email/query", { accountId: await accountId(info, "bob"), filter: { subject: token } }, "q"],
    ],
    using: USING,
  });
  const inbox = list(child(list(answer)[ARGUMENTS], "ids", [])).length > NONE;
  const sink = await sinkHolds(info, { recipients: [{ address: OUTSIDE, field: "to" }], token });
  return { inbox, sink };
};

const deliveryText = (delivery: Delivery): string =>
  `in bob's inbox: ${yesNo(delivery.inbox)}; in the sink: ${yesNo(delivery.sink)}`;

/** A submission sent through a proxy, kept until its delivery is asked. */
interface Sent {
  readonly point: string;
  readonly fault: Fault;
  readonly run: Run;
  readonly token: string;
  readonly bytes: number;
}

/**
 * A break to send: its name, its fault, and the byte count of its cut where it is one in the
 * encrypted part.
 */
interface ToSend {
  readonly point: string;
  readonly fault: Fault;
  readonly bytes: number;
}

const plainSend = (point: BreakPoint): ToSend => ({
  bytes: NONE,
  fault: point.fault,
  point: point.point,
});

/** Sends submissions through proxies, each with its break's fault set, and keeps each. */
interface Sender {
  readonly submit: (point: ToSend) => Promise<Sent>;
  readonly all: () => readonly Sent[];
}

const newSender = (info: ServerInfo): Sender => {
  const sent: Sent[] = [];
  return {
    all: () => sent,
    submit: async (point: ToSend): Promise<Sent> => {
      const token = Buffer.from(getRandomValues(new Uint8Array(TOKEN_BYTES))).toString("hex");
      const run = await through(
        info,
        {
          endpoint: "submission-starttls",
          fault: point.fault,
          name: `zganda-submission-${sent.length}`,
        },
        submissionSteps(info, token),
      );
      const done = { bytes: point.bytes, fault: point.fault, point: point.point, run, token };
      sent.push(done);
      return done;
    },
  };
};

/**
 * A cut in the encrypted part. It has no expected outcome of its own: where it falls in the
 * exchange is not known, so it is judged against the delivery afterwards.
 */
const tlsPoint = (bytes: number): ToSend => ({
  bytes,
  fault: tlsCut(bytes),
  point: `cut at byte ${bytes} towards the client`,
});

/**
 * The lowest cut at which the client sees the server take the message, found by halving the
 * bytes between a cut where it does not and one where it does.
 */
const firstAccepted = async (
  sender: Sender,
  bounds: Readonly<{ low: number; high: number }>,
): Promise<number> => {
  if (bounds.high - bounds.low <= ONE) {
    return bounds.high;
  }
  const middle = Math.floor((bounds.low + bounds.high) / HALF);
  const done = await sender.submit(tlsPoint(middle));
  if (accepted(done.run.observation)) {
    const lower = await firstAccepted(sender, { high: middle, low: bounds.low });
    return lower;
  }
  const higher = await firstAccepted(sender, { high: bounds.high, low: middle });
  return higher;
};

/** A submission and where it went. */
interface Delivered {
  readonly done: Sent;
  readonly delivery: Delivery;
}

/**
 * A cut in the encrypted part is as expected unless the client saw the message taken and it was
 * not delivered, or it reached bob's inbox and not the sink, or the other way round.
 */
const tlsResult = (each: Delivered): BreakResult => ({
  acted: deliveryText(each.delivery),
  exchange: "submission",
  fault: faultText(each.done.fault),
  ok:
    each.delivery.inbox === each.delivery.sink &&
    (!accepted(each.done.run.observation) || each.delivery.inbox),
  point: each.done.point,
  seen: seenText(each.done.run.observation),
});

/**
 * The window in which the client reported a failure and the message was delivered. It is a
 * finding, not a check: where the window falls is what the scan is for, so it never fails.
 */
const windowResult = (tries: readonly Delivered[]): BreakResult => {
  const window = windowOf(
    tries.map((each) => ({
      accepted: accepted(each.done.run.observation),
      bytes: each.done.bytes,
      delivered: each.delivery.inbox,
    })),
  );
  const result = { acted: "", exchange: "submission", fault: "the cuts above", ok: true };
  if (!window.found) {
    const seen = "no cut left the client reporting a failure with the message delivered";
    return Object.assign(result, { point: "the window", seen });
  }
  const seen = `the client reported a failure and the message was delivered for cuts from ${window.from} to ${window.to}`;
  return Object.assign(result, { point: "the window", seen });
};

/** Scans the encrypted part: the first cut the client sees accepted, and the bytes below it. */
const scan = async (sender: Sender, low: number): Promise<void> => {
  const top = await sender.submit(tlsPoint(SEARCH_TOP));
  if (!accepted(top.run.observation)) {
    throw new RefusalError(
      `submission: a cut past the end fails: ${seenText(top.run.observation)}`,
    );
  }
  const first = await firstAccepted(sender, { high: SEARCH_TOP, low });
  const from = Math.max(low, first - WINDOW_SPAN);
  await inOrder(
    scanCuts({ from, step: WINDOW_STEP, to: first }).map((bytes) => tlsPoint(bytes)),
    async (point: ToSend) => {
      await sender.submit(point);
    },
  );
};

/**
 * Sends the plain-text breaks, then scans the encrypted part; returns the plain breaks, which
 * were sent first and in this order.
 */
const sendAll = async (sender: Sender): Promise<BreakPoint[]> => {
  const first = unbroken(true);
  const whole = await sender.submit(plainSend(first));
  const lengths = plainLengths(whole.run, COMMAND);
  const steps = { command: "EHLO", greeting: "the greeting", handshake: "the TLS handshake" };
  const points = plainBreaks(lengths, steps);
  await inOrder(points, async (point: BreakPoint) => {
    await sender.submit(plainSend(point));
  });
  await scan(sender, plainEnd(lengths));
  return [first, ...points];
};

/**
 * Whether the server acted, judged the strict way for what the break expects: a break that
 * should deliver must reach both bob's inbox and the sink, and one that should not must reach
 * neither.
 */
const actedFor = (point: BreakPoint, delivery: Delivery): boolean => {
  if (point.expected.acted) {
    return delivery.inbox && delivery.sink;
  }
  return delivery.inbox || delivery.sink;
};

const plainResult = (point: BreakPoint, each: Delivered): BreakResult =>
  resultOf("submission", point, {
    acted: actedFor(point, each.delivery),
    actedText: deliveryText(each.delivery),
    seen: each.done.run.observation,
  });

/** Every submission break, its delivery asked once local delivery and the relay have had time. */
export const submissionResults = async (info: ServerInfo): Promise<BreakResult[]> => {
  const sender = newSender(info);
  const points = await sendAll(sender);
  const plain = points.length;
  await sleep(DELIVERY_MILLISECONDS);
  const delivered: Delivered[] = [];
  await inOrder(sender.all(), async (done: Sent) => {
    delivered.push({ delivery: await deliveryOf(info, done.token), done });
  });
  const tries = delivered
    .slice(plain)
    .toSorted((left: Delivered, right: Delivered) => left.done.bytes - right.done.bytes);
  return [
    ...points.map((point, index) => {
      const each = delivered[index];
      if (typeof each !== "object") {
        throw new RefusalError(`submission: ${point.point} was not sent`);
      }
      return plainResult(point, each);
    }),
    ...tries.map((each) => tlsResult(each)),
    windowResult(tries),
  ];
};
