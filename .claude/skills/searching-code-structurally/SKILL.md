---
name: searching-code-structurally
description: "Use when searching zganda's Rust, C++ or TypeScript for a shape of code rather than a string (every call of a method whatever its receiver and arguments, every function returning a Result, every match on a type), or when making the same mechanical change at many places across crates"
---

# Searching and rewriting code by its syntax tree

## Overview

`ast-grep` in `mise.toml` matches a pattern written as code against each file's syntax tree, so
whitespace, line breaks and comments do not matter and a match is always a whole expression,
statement or item. Use it where ripgrep would need a fragile regular expression, and for a
rewrite across many files. It reads `.gitignore`, so `references/` and `target/` are skipped.

It is a search tool only: no `sgconfig.yml`, no rule files and no `ast-grep scan` in this
repository. A rule that should hold is a lint in Clippy, Oxlint or qmllint
(`docs/ANALYZER-CONFIG.md`).

## Patterns

`mise exec -- ast-grep run -p '<pattern>' -l <rust|cpp|ts> <paths>`

| In a pattern | Matches |
| --- | --- |
| `$X` | one node: an expression, a type, a name |
| `$$$ARGS` | any number of nodes, such as arguments or statements |
| `$_` | one node, not captured |
| the same `$X` twice | the same text in both places |

| To find | Pattern |
| --- | --- |
| Every `unwrap` | `$X.unwrap()` |
| Functions returning a `Result` | `fn $NAME($$$ARGS) -> Result<$T, $E> { $$$ }` |
| Calls of one function, any arguments | `Id::from_raw($$$)` |
| C++ returns | `return $X;` with `-l cpp` |

`--json=stream` prints one JSON object per match, with `file`, `range.start.line` (counted from
0), `text` and each captured `metaVariables.single.<NAME>.text`; pipe it to `jq`.

## Rewriting

1. `-r '<replacement>'` beside `-p` prints each change as a diff and writes nothing. The
   replacement uses the pattern's metavariables: `-p '$X.unwrap()' -r '$X.expect("...")'`.
2. Read the diff. Narrow the paths or the pattern until every change in it is wanted.
3. Add `-U` to write them all; then `just fmt`, and build and test as for any change.

For renaming one item everywhere, rust-analyzer's rename follows the item's uses, imports and
re-exports, which a pattern cannot; use that.

## Common mistakes

- **Searching inside a macro call.** A macro's arguments are tokens, not a syntax tree, so
  `$X.is_some()` misses `assert!(x.is_some())`, and nothing inside a CXX-Qt bridge's macros or
  a `format!` matches. Search those with ripgrep.
- **QML.** It has no QML grammar; search QML with ripgrep.
- **A pattern that is not valid code on its own.** `-p 'unwrap()'` matches only a call of a free
  function named `unwrap`; write the receiver: `$X.unwrap()`.
- **Writing `-U` without reading the diff first.**
