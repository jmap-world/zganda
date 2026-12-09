// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
  type Observation,
  RECEIVED_ANY,
  plainBreaks,
  plainEnd,
  tlsCut,
  unbroken,
} from "./breaks";
import { RefusalError, inOrder } from "../lib";
import { type Run, type Step, step, through } from "./broken";
import { accountId, call } from "./jmap";
import { child, list } from "../workflows";
import { faultText, resultOf, scanCuts, seenText, windowOf, yesNo } from "./verdicts";
import { Buffer } from "node:buffer";
import { OUTSIDE } from "./checks";
import type { ServerInfo } from "./info";
import { getRandomValues } from "node:crypto";
import { plainLengths } from "./break-imap";
import { sinkHolds } from "./sink";
import { sleep } from "bun";

const USING = ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"];
const COMMAND = "EHLO client.example.test\r\n";
const QUIT = "QUIT";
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

/** The message of one submission, told apart from every other by its token. */
const message = (info: ServerInfo, token: string): string =>
  [
    `From: <${info.accounts.alice.address}>`,
    `To: <${OUTSIDE}>`,
    `Subject: zganda-break ${token}`,
    `Date: ${new Date().toUTCString().replace("GMT", "+0000")}`,
    `Message-ID: <${token}@example.test>`,
    "MIME-Version: 1.0",
    "Content-Type: text/plain; charset=us-ascii",
    "",
    "Sent through the fault-injecting proxy.",
    ".",
    "",
  ].join("\r\n");

const saslPlain = (info: ServerInfo): string => {
  const { login, password } = info.accounts.alice;
  return Buffer.from(`\0${login}\0${password}`).toString("base64");
};

const smtp = (name: string, fields: Readonly<{ accepts: string; send: string }>): Step =>
  step(name, { accepts: fields.accepts, framing: "smtp", send: fields.send });

const submissionSteps = (info: ServerInfo, token: string): Step[] => [
  smtp("the greeting", { accepts: "220", send: "" }),
  smtp("EHLO", { accepts: "250", send: COMMAND }),
  smtp("STARTTLS", { accepts: "220", send: "STARTTLS\r\n" }),
  step("the TLS handshake", { handshake: true }),
  smtp("EHLO in TLS", { accepts: "250", send: COMMAND }),
  smtp("AUTH", { accepts: "235", send: `AUTH PLAIN ${saslPlain(info)}\r\n` }),
  smtp("MAIL", { accepts: "250", send: `MAIL FROM:<${info.accounts.alice.address}>\r\n` }),
  smtp("RCPT bob", { accepts: "250", send: `RCPT TO:<${info.accounts.bob.address}>\r\n` }),
  smtp("RCPT outside", { accepts: "250", send: `RCPT TO:<${OUTSIDE}>\r\n` }),
  smtp("DATA", { accepts: "354", send: "DATA\r\n" }),
  smtp("the message", { accepts: "250", send: message(info, token) }),
  smtp(QUIT, { accepts: "221", send: `${QUIT}\r\n` }),
];

/** Whether the client saw the server take the message: its answer to the message arrived. */
const accepted = (seen: Observation): boolean => seen.ending === "whole" || seen.step === QUIT;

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
  readonly point: BreakPoint;
  readonly run: Run;
  readonly token: string;
  readonly bytes: number;
}

/** A break to send, and the byte count of its cut where it is one in the encrypted part. */
interface ToSend {
  readonly point: BreakPoint;
  readonly bytes: number;
}

/** Sends submissions through proxies, each with its break's fault set, and keeps each. */
interface Sender {
  readonly submit: (point: ToSend) => Promise<Sent>;
  readonly count: () => number;
  readonly all: () => readonly Sent[];
}

const newSender = (info: ServerInfo): Sender => {
  const sent: Sent[] = [];
  return {
    all: () => sent,
    count: () => sent.length,
    submit: async (point: ToSend): Promise<Sent> => {
      const token = Buffer.from(getRandomValues(new Uint8Array(TOKEN_BYTES))).toString("hex");
      const run = await through(
        info,
        {
          endpoint: "submission-starttls",
          fault: point.point.fault,
          name: `zganda-submission-${sent.length}`,
        },
        submissionSteps(info, token),
      );
      const done = { bytes: point.bytes, point: point.point, run, token };
      sent.push(done);
      return done;
    },
  };
};

/** A cut in the encrypted part, whose outcome is judged against the delivery afterwards. */
const tlsPoint = (bytes: number): ToSend => ({
  bytes,
  point: {
    expected: { acted: true, ending: "whole", received: RECEIVED_ANY, step: "" },
    fault: tlsCut(bytes),
    point: `cut at byte ${bytes} towards the client`,
  },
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
  fault: faultText(each.done.point.fault),
  ok:
    each.delivery.inbox === each.delivery.sink &&
    (!accepted(each.done.run.observation) || each.delivery.inbox),
  point: each.done.point.point,
  seen: seenText(each.done.run.observation),
});

/** The window in which the client reported a failure and the message was delivered. */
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

/** Sends the plain-text breaks, then scans the encrypted part; returns how many were plain. */
const sendAll = async (sender: Sender): Promise<number> => {
  const whole = await sender.submit({ bytes: NONE, point: unbroken(true) });
  const lengths = plainLengths(whole.run, COMMAND);
  const steps = { command: "EHLO", greeting: "the greeting", handshake: "the TLS handshake" };
  await inOrder(plainBreaks(lengths, steps), async (point: BreakPoint) => {
    await sender.submit({ bytes: NONE, point });
  });
  const plain = sender.count();
  await scan(sender, plainEnd(lengths));
  return plain;
};

const plainResult = (each: Delivered): BreakResult =>
  resultOf("submission", each.done.point, {
    acted: each.delivery.inbox && each.delivery.sink,
    actedText: deliveryText(each.delivery),
    seen: each.done.run.observation,
  });

/** Every submission break, its delivery asked once local delivery and the relay have had time. */
export const submissionResults = async (info: ServerInfo): Promise<BreakResult[]> => {
  const sender = newSender(info);
  const plain = await sendAll(sender);
  await sleep(DELIVERY_MILLISECONDS);
  const delivered: Delivered[] = [];
  await inOrder(sender.all(), async (done: Sent) => {
    delivered.push({ delivery: await deliveryOf(info, done.token), done });
  });
  const tries = delivered
    .slice(plain)
    .toSorted((left: Delivered, right: Delivered) => left.done.bytes - right.done.bytes);
  return [
    ...delivered.slice(NONE, plain).map((each) => plainResult(each)),
    ...tries.map((each) => tlsResult(each)),
    windowResult(tries),
  ];
};
