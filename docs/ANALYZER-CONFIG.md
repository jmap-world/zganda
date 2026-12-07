# Analyzer configuration

This document records how the repository's checks are configured and why. It is written as the
stage's tasks land; a section that says "to be written" is owned by the task named beside it.

## Decisions

To be written.

## Versions

To be written.

## The files

To be written.

## What is on, and why

To be written.

## What is off, and why

To be written.

## Generated code

To be written.

## The gate

To be written.

## What is not enforced

To be written.

## Pitfalls

To be written.

## Verification log

One row per measurement and per planted violation.

| Date | Machine | Run | Seen |
| --- | --- | --- | --- |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just reuse` with `tools/planted.ts` (`export {};`, no header) | Failed, exit 1: `tools/planted.ts` listed as having no copyright and licensing information (42 of 43 files) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just reuse` after deleting `tools/planted.ts` | Passed, exit 0: every file compliant with REUSE 3.3 |
