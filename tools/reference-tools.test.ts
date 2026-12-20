// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import {
  type Wanted,
  docsOf,
  miseVersion,
  pinOf,
  refreshedPins,
  renovateVersion,
  taggedCommit,
  withPins,
} from "./reference-tools";
import { describe, expect, test } from "bun:test";

const COMMIT_DIGITS = 40;
const TAG_OBJECT = "a".repeat(COMMIT_DIGITS);
const COMMIT = "b".repeat(COMMIT_DIGITS);

/** A workflow whose one step has the given input. */
const workflow = (image: string): string =>
  ["jobs:", "  renovate:", "    steps:", "      - with:", `          ${image}`].join("\n");

describe("the version of a tool in mise.toml", () => {
  const toml = [
    "[tools]",
    'rust = [{ version = "1.2.3" }, { version = "nightly-2026-01-01" }]',
    'plain = "4.5.6"',
    'table = { version = "7.8.9", lazy = true }',
  ].join("\n");

  test("is read from a string, a table and the first entry of a list", () => {
    expect(["plain", "table", "rust"].map((tool) => miseVersion(toml, tool))).toEqual([
      "4.5.6",
      "7.8.9",
      "1.2.3",
    ]);
  });

  test("is refused when the tool is not there", () => {
    expect(() => miseVersion(toml, "absent")).toThrow("no version of absent in [tools]");
  });
});

describe("Renovate's version", () => {
  test("is the tag of the image the workflow runs", () => {
    const image = "renovate-image: ghcr.io/renovatebot/renovate:45.1.2@sha256:abc";
    expect(renovateVersion(workflow(image))).toBe("45.1.2");
  });

  test("is refused when the workflow names no image", () => {
    expect(() => renovateVersion(workflow("token: none"))).toThrow("with a version and a digest");
  });
});

describe("a tool's documentation", () => {
  const row = {
    into: "x",
    name: "x",
    paths: ["docs"],
    repository: "r",
    tag: "x-{version}",
    tool: "x",
  };

  test("is at the tag its pattern gives for the version", () => {
    expect(docsOf(row, "1.2.3").tag).toBe("x-1.2.3");
  });

  test("follows the release when the package has a fourth number", () => {
    const docs = docsOf(row, "1.2.3.4");
    expect([docs.tag, docs.version]).toEqual(["x-1.2.3", "1.2.3"]);
  });

  test("is refused for what is not a release", () => {
    expect(() => docsOf(row, "nightly")).toThrow("nightly is not a release's version");
  });
});

describe("the commit of a tag", () => {
  test("is the commit an annotated tag points at, not the tag object", () => {
    const listing = `${TAG_OBJECT}\trefs/tags/v1\n${COMMIT}\trefs/tags/v1^{}\n`;
    expect(taggedCommit(listing, "v1")).toBe(COMMIT);
  });

  test("is the hash of a lightweight tag", () => {
    expect(taggedCommit(`${COMMIT}\trefs/tags/v1\n`, "v1")).toBe(COMMIT);
  });

  test("is refused when the repository has no such tag", () => {
    expect(() => taggedCommit("", "v1")).toThrow("no tag v1");
  });
});

describe("the table of pins", () => {
  const toml = '# a comment\n[tool-docs-pins]\n"old-1" = "x"\n"old-2" = "y"\n\n# next\n[qt]\n';

  test("has its lines replaced, and nothing around them", () => {
    expect(withPins(toml, [["new-1", "z"]])).toBe(
      '# a comment\n[tool-docs-pins]\n"new-1" = "z"\n\n# next\n[qt]\n',
    );
  });

  test("gives the pin of the version asked for", () => {
    expect(pinOf({ "tool-2": COMMIT }, "tool-2", COMMIT_DIGITS)).toBe(COMMIT);
  });

  test("refuses a version it has no pin for, naming the command that writes it", () => {
    expect(() => pinOf({ "tool-1": COMMIT }, "tool-2", COMMIT_DIGITS)).toThrow(
      "lacks tool-2; run `bun tools/reference.ts pin-tools`",
    );
  });
});

describe("pinning the tools' documentation again", () => {
  const MOVED = "c".repeat(COMMIT_DIGITS);
  /** A line whose look-up gives a commit the table does not hold. */
  const wanted = (key: string): Wanted => ({
    digits: COMMIT_DIGITS,
    key,
    lookUp: async (): Promise<string> => {
      await Promise.resolve();
      return MOVED;
    },
  });

  test("keeps the commit of an unchanged version, though its tag has moved", async () => {
    expect(await refreshedPins({ "tool-1": COMMIT }, [wanted("tool-1")])).toEqual([
      ["tool-1", COMMIT],
    ]);
  });

  test("replaces the commit of a version that moved, and only that", async () => {
    const held = { "other-1": COMMIT, "tool-1": COMMIT };
    expect(await refreshedPins(held, [wanted("other-1"), wanted("tool-2")])).toEqual([
      ["other-1", COMMIT],
      ["tool-2", MOVED],
    ]);
  });

  test("looks up a value that is no commit", async () => {
    expect(await refreshedPins({ "tool-1": "" }, [wanted("tool-1")])).toEqual([["tool-1", MOVED]]);
  });
});
