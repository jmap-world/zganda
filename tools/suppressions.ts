// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Finds suppressions in tracked text files, and the ignore and configuration files of betterleaks
 * and gitleaks. Every pattern brackets one character, so this file never matches itself. Markdown
 * is scanned only for the forms REUSE, betterleaks and gitleaks read there: the documents quote
 * the rest. There is no allowlist: an accepted exclusion lives in the tool's own configuration.
 *
 * Two forms are accepted in Rust. The first, because nobody reads the expansion of a macro: an
 * expect attribute on the declaration of a module (`mod name;`) whose file holds a CXX-Qt or cxx
 * bridge, naming only the lints below and giving a reason. The second, while the store is built
 * from its lowest module up: a cfg_attr that applies, outside tests only, an expect naming
 * `dead_code` alone with a reason, on the declaration of a module (`mod name;`) in a file under
 * `crates/store/src/`. Outside tests the expect fails the build once the module is used, so each
 * such line is removed as its module gains a user; the unit tests use the module already, so the
 * attribute leaves their build alone.
 * docs/ANALYZER-CONFIG.md holds both grants. An allow, another lint, a missing reason, a module
 * that is no bridge or a store attribute of any other shape is refused like any other
 * suppression.
 */

import * as lib from "./lib";
import { $, file as openFile, stderr, write } from "bun";
import path from "node:path";
import process from "node:process";
import { readdir } from "node:fs/promises";

const SPACE = "[[:space:]]";
const FORMS = [
  `#!?[[]${SPACE}*(allow|expect)${SPACE}*[(]`,
  "cfg_attr[(].*(allow|expect)[(]",
  "rustfmt[:][:]skip",
  `qmllint${SPACE}+disable`,
  "(oxlint|eslint)[-]disable",
  "oxfmt[-]ignore",
  "prettier[-]ignore",
  "@ts[-](ignore|expect-error|nocheck)",
  `clang-format${SPACE}+off`,
  "REUSE[-]Ignore(Start|End)",
  `zizmor[:]${SPACE}*ignore`,
  `shellcheck${SPACE}+disable`,
  "betterleaks[:]allow",
  "gitleaks[:]allow",
  `#pragma${SPACE}+warning${SPACE}+[d]isable`,
  `#nullable${SPACE}+[d]isable`,
  // An applied attribute, so that BannedSymbols.txt, which names the attribute types, is not one.
  `[[]${SPACE}*(assembly${SPACE}*:${SPACE}*)?([[:alnum:]_.:]+[.])?(Unconditional)?SuppressMessage(Attribute)?${SPACE}*[(]`,
];
// Tools that read these inside Markdown too: REUSE's ignore block, and the allow comments.
const MARKDOWN_FORMS = ["REUSE[-]Ignore(Start|End)", "betterleaks[:]allow", "gitleaks[:]allow"];
// Rustfmt breaks a long attribute over lines, which leaves `allow(` or `expect(` first on one.
const RUST_BROKEN = `^${SPACE}*(allow|expect)[(]`;
/** The lints that fire in the generated code of a bridge, which the grant lets its module expect. */
const GRANTED_LINTS = new Set([
  "clippy::shadow_reuse",
  "clippy::multiple_inherent_impl",
  "clippy::must_use_candidate",
  "missing_debug_implementations",
]);
/** The directory whose module declarations the store grant covers. */
const STORE_SOURCE = "crates/store/src/";
const ATTRIBUTES = String.raw`(?:#\[[^\]]*\]\s*)*`;
// An expect attribute with a reason, between the other attributes of a module declared out of line.
const GRANT = new RegExp(
  `(?<before>${ATTRIBUTES})#\\[expect\\((?<lints>[^)]*?),\\s*reason\\s*=\\s*"[^"]+"\\s*,?\\s*\\)\\]\\s*` +
    `(?<after>${ATTRIBUTES})(?:pub\\s+)?mod\\s+(?<module>\\w+);`,
  "gu",
);
/**
 * The store grant: `dead_code` alone, outside tests, with a reason, among the other attributes of a
 * module declared out of line. Its hit is reported on the line of the word expect.
 */
const STORE_GRANT = new RegExp(
  String.raw`#\[cfg_attr\(\s*not\(\s*test\s*\)\s*,\s*expect\(\s*dead_code\s*,\s*reason\s*=\s*"[^"]+"\s*,?\s*\)\s*,?\s*\)\]\s*` +
    String.raw`${ATTRIBUTES}(?:pub\s+)?mod\s+\w+;`,
  "gu",
);
const PATH_ATTRIBUTE = /#\[path\s*=\s*"(?<relative>[^"]+)"\]/gu;
const BRIDGE = /#\[cxx(?:_qt)?::bridge/u;
const IGNORE_FILES = new Set([
  ".betterleaksignore",
  ".gitleaksignore",
  ".betterleaks.toml",
  ".gitleaks.toml",
]);
const NONE = 0;
const NO_MATCH = 1;

interface Hit {
  readonly name: string;
  readonly line: number;
  readonly text: string;
}

interface Grant {
  readonly attributes: string;
  readonly line: number;
  readonly lints: string;
  readonly module: string;
}

/** The expect attributes of a file that have the granted shape, and where each starts. */
const grantsIn = (text: string): Grant[] => {
  const grants: Grant[] = [];
  for (const match of text.matchAll(GRANT)) {
    const { before = "", lints = "", after = "", module = "" } = match.groups ?? {};
    const preceding = text.slice(NONE, match.index + before.length);
    grants.push({ attributes: before + after, line: preceding.split("\n").length, lints, module });
  }
  return grants;
};

/** The files a module may be declared in: its path attribute names one, else its name does. */
const moduleFiles = (declaring: string, grant: Grant): string[] => {
  const beside = path.dirname(declaring);
  const given = [...grant.attributes.matchAll(PATH_ATTRIBUTE)];
  if (given.length === NONE) {
    return [path.join(beside, `${grant.module}.rs`), path.join(beside, grant.module, "mod.rs")];
  }
  const [{ groups = {} } = {}] = given;
  return [path.join(beside, groups["relative"] ?? "")];
};

const isBridge = async (name: string): Promise<boolean> => {
  const source = openFile(name);
  return (await source.exists()) && BRIDGE.test(await source.text());
};

/** Whether the grant names granted lints only, on a module whose file holds a bridge. */
const isBridgeGrant = async (declaring: string, grant: Grant): Promise<boolean> => {
  if (!grant.lints.split(",").every((lint) => GRANTED_LINTS.has(lint.trim()))) {
    return false;
  }
  const files = moduleFiles(declaring, grant);
  const holds = await Promise.all(
    files.map(async (name) => {
      const found = await isBridge(name);
      return found;
    }),
  );
  return holds.includes(true);
};

/** The lines where a store grant's expect starts, in a file of the store's sources. */
const storeGrantLines = (name: string, text: string): number[] => {
  if (!name.startsWith(STORE_SOURCE)) {
    return [];
  }
  const lines: number[] = [];
  for (const match of text.matchAll(STORE_GRANT)) {
    const start = match.index + match[NONE].indexOf("expect");
    lines.push(text.slice(NONE, start).split("\n").length);
  }
  return lines;
};

/** The lines of a file where a granted expect attribute starts. */
const grantedLines = async (name: string): Promise<Set<number>> => {
  const text = await openFile(name).text();
  const grants = grantsIn(text);
  const verdicts = await Promise.all(
    grants.map(async (grant) => {
      const verdict = await isBridgeGrant(name, grant);
      return verdict;
    }),
  );
  return new Set([
    ...grants.filter((_grant, index) => verdicts[index] === true).map((grant) => grant.line),
    ...storeGrantLines(name, text),
  ]);
};

/** Whether a hit is the first line of an expect attribute the grant allows. */
const isGranted = async (hit: Hit): Promise<boolean> => {
  if (!hit.name.endsWith(".rs")) {
    return false;
  }
  const lines = await grantedLines(hit.name);
  return lines.has(hit.line);
};

/** One hit per line that matches a form in the files the pathspecs name. */
const grep = async (forms: readonly string[], pathspecs: readonly string[]): Promise<Hit[]> => {
  const patterns = forms.flatMap((form) => ["-e", form]);
  const result = await $`git grep -z -I -i -n -E ${patterns} -- ${pathspecs}`.quiet().nothrow();
  if (result.exitCode === NO_MATCH) {
    return [];
  }
  if (result.exitCode !== NONE) {
    throw new lib.RefusalError(`git grep failed: ${result.stderr.toString().trim()}`);
  }
  return result.stdout
    .toString()
    .split("\n")
    .filter((hit) => hit !== "")
    .map((hit) => {
      const [name = "", line = "", text = ""] = hit.split("\0");
      return { line: Number(line), name, text: text.trim() };
    });
};

const inContents = async (): Promise<string[]> => {
  const found = await Promise.all([
    grep(FORMS, [".", ":(exclude)*.md"]),
    grep([RUST_BROKEN], ["*.rs"]),
    grep(MARKDOWN_FORMS, ["*.md"]),
  ]);
  const hits = found.flat();
  const granted = await Promise.all(
    hits.map(async (hit) => {
      const verdict = await isGranted(hit);
      return verdict;
    }),
  );
  return hits
    .filter((_hit, index) => granted[index] !== true)
    .map((hit) => lib.finding(hit.name, hit.line, `suppression: ${hit.text}`));
};

/** The ignore and configuration files tracked anywhere, and those present in the root. */
const ignoreFiles = async (): Promise<string[]> => {
  const [tracked, root] = await Promise.all([lib.readTracked(), readdir(process.cwd())]);
  const names = [...tracked, ...root].filter((name) => IGNORE_FILES.has(path.basename(name)));
  return [...new Set(names)].map((name) =>
    lib.fileFinding(name, "a file a tool reads to pass over findings"),
  );
};

await lib.runMain(async () => {
  const lines = [...(await inContents()), ...(await ignoreFiles())];
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
