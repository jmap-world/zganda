// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

import { describe, expect, test } from "bun:test";
import { miseVersion, pinOf, renovateVersion, taggedCommit, withPins } from "./reference-tools";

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
