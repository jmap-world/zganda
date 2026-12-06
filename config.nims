# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri
#
# begin Nimble config (version 2)
--noNimblePath
when withDir(thisDir(), system.fileExists("nimble.paths")):
  include "nimble.paths"
# end Nimble config

system.switch("path", system.thisDir() & "/src")
system.switch("nimcache", system.thisDir() & "/nimcache/$projectName")

# Memory management — ORC (the default): button handlers are closures kept
# alive by Qt, which can form reference cycles that ARC would leak.
system.switch("mm", "orc")

# Threading
system.switch("threads", "on")
# Defect handling — Defects are programmer errors; abort immediately
system.switch("panics", "on")

# Experimental type safety
system.switch("experimental", "strictDefs")
system.switch("experimental", "strictEffects")

# styleCheck:error intentionally omitted from config.nims: a global switch
# would hit testament test files that use underscored block names
# (rfc8620_S1_2_..., regression_2026_03_...) as a deliberate traceability
# convention. Enforcement over src/ lives in the `just lint-style` recipe,
# which runs --styleCheck:error + --hintAsError:Name per-file over src/ only.

# =============================================================================
# Warnings as errors — every on-by-default warning promoted to an error.
# Grouped by category for readability.
# =============================================================================

# --- Correctness ---
when not defined(nimMegatest):
  # testament joins the joinable tests into one generated megatest.nim
  # (-d:nimMegatest) that imports each test module only for its side
  # effects, which UnusedImport would reject.
  system.switch("warningAsError", "UnusedImport")
system.switch("warningAsError", "Deprecated")
system.switch("warningAsError", "XIsNeverRead")
system.switch("warningAsError", "XmightNotBeenInit")
system.switch("warningAsError", "UnreachableCode")
system.switch("warningAsError", "UnreachableElse")
system.switch("warningAsError", "ResultShadowed")
system.switch("warningAsError", "UnsafeDefault")
system.switch("warningAsError", "UnsafeCode")
system.switch("warningAsError", "ImplicitDefaultValue")
# Off-by-default, explicitly enabled: experimental strict funcs analysis
system.switch("warning", "ObservableStores:on")
system.switch("warningAsError", "ObservableStores")
system.switch("warningAsError", "CaseTransition")
# Nim 2.2.14+: a user-defined `>`/`>=` that could be a `<`/`<=`
system.switch("warningAsError", "InvalidCmpOp")

# --- Type safety ---
system.switch("warningAsError", "CStringConv")
system.switch("warningAsError", "EnumConv")
system.switch("warningAsError", "HoleEnumConv")
system.switch("warningAsError", "PtrToCstringConv")
system.switch("warningAsError", "CastSizes")
system.switch("warningAsError", "EachIdentIsTuple")
system.switch("warningAsError", "InheritFromException")
# Off-by-default, explicitly enabled: stricter than EnumConv
system.switch("warning", "AnyEnumConv:on")
system.switch("warningAsError", "AnyEnumConv")
# Off-by-default, explicitly enabled: bare except catches Defects
system.switch("warning", "BareExcept:on")
system.switch("warningAsError", "BareExcept")

# --- Initialisation & memory safety ---
system.switch("warningAsError", "ProveInit")
system.switch("warningAsError", "Uninit")
system.switch("warningAsError", "UnsafeSetLen")
system.switch("warningAsError", "WriteToForeignHeap")
system.switch("warningAsError", "GcMem")
system.switch("warningAsError", "GcUnsafe2")
system.switch("warningAsError", "Destructor")
system.switch("warningAsError", "CycleCreated")
system.switch("warningAsError", "GlobalVarConstructorTemporary")

# --- Thread safety ---
system.switch("warningAsError", "LockLevel")
system.switch("warningAsError", "Effect")

# --- Compiler/config ---
system.switch("warningAsError", "CannotOpenFile")
system.switch("warningAsError", "CannotOpen")
system.switch("warningAsError", "FileChanged")
system.switch("warningAsError", "ConfigDeprecated")
system.switch("warningAsError", "UnknownMagic")
system.switch("warningAsError", "UnknownNotes")
system.switch("warningAsError", "UnknownSubstitutionX")
system.switch("warningAsError", "RedefinitionOfLabel")
system.switch("warningAsError", "IgnoredSymbolInjection")
system.switch("warningAsError", "ImplicitTemplateRedefinition")

# --- Style & formatting ---
system.switch("warningAsError", "DotLikeOps")
system.switch("warningAsError", "SmallLshouldNotBeUsed")
system.switch("warningAsError", "Spacing")
system.switch("warningAsError", "OctalEscape")
system.switch("warningAsError", "LongLiterals")
system.switch("warningAsError", "UnnamedBreak")
system.switch("warningAsError", "StmtListLambda")
system.switch("warningAsError", "TypelessParam")
system.switch("warningAsError", "UseBase")
system.switch("warningAsError", "AboveMaxSizeSet")
system.switch("warningAsError", "IndexCheck")
system.switch("warningAsError", "StrictNotNil")
# Off-by-default, explicitly enabled: flag ambiguous std/ imports
system.switch("warning", "StdPrefix:on")
system.switch("warningAsError", "StdPrefix")

# --- Documentation ---
system.switch("warningAsError", "AmbiguousLink")
system.switch("warningAsError", "BrokenLink")
system.switch("warningAsError", "warnRstStyle")
system.switch("warningAsError", "CommentXIgnored")
system.switch("warningAsError", "LanguageXNotSupported")
system.switch("warningAsError", "FieldXNotSupported")
system.switch("warningAsError", "UnusedImportdoc")

# --- Meta ---
system.switch("warningAsError", "User")

# Hints as errors
system.switch("hintAsError", "DuplicateModuleImport")
system.switch("hintAsError", "XCannotRaiseY")                  # raises list contains impossible exception
system.switch("hintAsError", "UnknownRaises")                  # forward decl without explicit .raises
system.switch("hintAsError", "ExprAlwaysX")                    # expression constant-folds to literal
system.switch("hintAsError", "CondTrue")                       # condition always true
system.switch("hintAsError", "CondFalse")                      # condition always false
system.switch("hintAsError", "ConvToBaseNotNeeded")            # redundant upcast to base object
system.switch("hintAsError", "XDeclaredButNotUsed")            # unused symbol
system.switch("hintAsError", "ConvFromXtoItselfNotNeeded")     # T(x) where x: T
# Note: "Name" deliberately NOT listed here. The hint only fires under
# --styleCheck:hint|error, which config.nims omits (see rationale above).
# Enforcement for src/ happens via `just lint-style`.

# Float safety
system.switch("floatChecks", "on")

# Integer overflow safety
system.switch("overflowChecks", "on")


# --- New in Nim 2.4, off by default, explicitly enabled ---
system.switch("warning", "ImplicitCyclicImport:on")
system.switch("warningAsError", "ImplicitCyclicImport")

# =============================================================================
# srcOnly — switches the build cannot carry globally
# =============================================================================
# Nim applies switches to every module it compiles, and nim-seaqt is
# generated code not written against this battery. Each entry below fails
# in the bindings (or in stdlib code they instantiate), so it is left out
# of the global build. Project code is still held to it: under
# -d:zgandaStrict (`just lint`, scripts/lint.nims) these come back on as
# plain warnings, and the lint fails on any that land in src/ or tests/.
# Empty today: every battery switch passes in nim-seaqt at the pinned
# commit. Add an entry, with the module and diagnostic, only when a
# binding update fails one.
const srcOnlyWarnings: seq[string] = @[]
when defined(zgandaStrict):
  for w in srcOnlyWarnings:
    system.switch("warning", w & ":on")
  system.switch("styleCheck", "hint")

# =============================================================================
# Explicit runtime safety checks — default-on, made explicit to survive -d:danger
# =============================================================================
system.switch("boundChecks", "on")
system.switch("objChecks", "on")
system.switch("rangeChecks", "on")
system.switch("fieldChecks", "on")
system.switch("assertions", "on")

# =============================================================================
# Intentionally omitted — each fires in stdlib or dependencies, unfixable
# =============================================================================

# --- Warnings NOT promoted to errors ---
#
#   SystemRangeConversion — new in Nim 2.4 and off by default. It fires on
#     provably safe literals (`buttonLabel(0)` with a Natural parameter)
#     and inside stdlib generics such as system.add (system.nim:1253) when
#     nim-seaqt instantiates them in QApplication.create, so it could only
#     run as a lint over src/ and would demand `Natural(0)` at every call.
#     Same standing as ImplicitRangeConversion below.
#
#   ResultUsed — through Nim 2.2.10 the `hasWarn(c.config, warnResultUsed)`
#     site in compiler/semexprs.nim sat inside the
#     `of skVar, skLet, skResult, skForVar:` branch with no guard on
#     `s.kind == skResult`, so it fired on every variable access. Nim 2.2.14
#     adds that guard (and a second site for bare `return`), so the warning
#     now means what it says. It stays off only because adopting it is a
#     separate decision from upgrading the compiler, as with
#     ImplicitRangeConversion below.
#
#   ImplicitRangeConversion — detects implicit narrowing conversions to
#     range types (int -> Natural, int -> Positive, etc.). Under 2.2.8 this
#     fired throughout stdlib generic bodies that receive int / int-literal
#     arguments into Natural/Positive-typed parameters — initTable, newSeq,
#     newStringOfCap, HashSet, strutils.find, strutils.toHex — and was
#     reported at the stdlib file/line rather than the user's instantiation
#     site, so no {.push warning[...]: off.} in user code could reach it.
#     Nim 2.2.10 stopped the literal cases firing, and the probe below is
#     now clean end to end: zero diagnostics, stdlib included (verified
#     2026-08-30, src/ clean since 2026-04-23). The blocker on promoting
#     this to a permanent warningAsError is therefore gone; it stays behind
#     the probe only because turning it on is a separate decision from
#     upgrading the compiler.
#
#   ProveField — experimental dataflow analysis for case-object field access.
#     Extremely noisy; fires on valid patterns in both project and stdlib code.
#
#   ProveIndex — experimental dataflow analysis for array/seq indexing.
#     Extremely noisy; fires on valid patterns in both project and stdlib code.
#
#   GcUnsafe — fires from proc callback parameters in generic functions
#     (hidden pointer indirection). GcUnsafe2 covers real GC-safety issues
#     without false-positiving on callback signatures.

# --- Experimental features NOT enabled ---
#
#   staticBoundChecks — compile-time array/seq bounds proving. Fires inside
#     stdlib (system/indices.nim, collections/tables.nim) on internal index
#     arithmetic. Cannot be suppressed from user code.
#
#   strictFuncs — stricter side-effect analysis for `func` declarations.
#     Catches mutations through object fields and reference indirection that
#     the default checker misses. Already partially covered: the
#     ObservableStores warning (enabled above) is the diagnostic this
#     feature produces. Cannot enable because std/json's JsonNode is a ref
#     type whose core operations (%, []=, add) are side-effectful procs.
#     Enabling strictFuncs would force every toJson/fromJson func in the
#     serde layer to become proc, losing the func purity guarantee on the
#     entire serialisation surface despite the functions being logically pure.
#
#   strictNotNil — compile-time nil safety. Generic/template instantiation
#     from stdlib (Option[T], seq, Table) fires inside user modules even
#     with per-module {.experimental: "strictNotNil".} pragmas. Unfixable
#     in Nim 2.2.
#
#   strictCaseObjects — not enabled globally here because stdlib/JsonNode
#     patterns fire under the checker. Enabled per-file in src/ via
#     {.experimental: "strictCaseObjects".}; see CLAUDE.md. Requires the
#     nim-results fork pinned in jmap_client.nimble, which case-wraps the
#     raise*/map*Err helpers that cannot be expressed strict-clean under
#     upstream 0.5.1.
#
#   views — enables borrowing/view types (`openArray` as first-class view,
#     `lent` returns). Experimental lifetime tracking; fires on valid stdlib
#     patterns. Better suited to per-module opt-in once stable.
#
#   inferGenericTypes — allows omitting explicit generic type parameters
#     when the compiler can infer them from arguments. Young feature;
#     interaction with the project's heavy use of distinct types is untested.
#
#   openSym — changes symbol capture in generic routines and templates to
#     prefer the symbol visible at instantiation over the one at definition.
#     Intended to become the default in a future Nim version. Not yet stable;
#     may change template expansion semantics in subtle ways.
#
#   genericsOpenSym — alternative to openSym scoped to generic routines only.
#     Same maturity concerns as openSym.
#
#   vtables — switches method dispatch from inline-if chains to vtable
#     lookup. This project does not use `method`; flag is irrelevant.
#
#   typeBoundOps — allows user-defined `=copy`, `=sink`, `=destroy`, `=dup`,
#     `=deepCopy` as regular overloaded procs rather than type-bound hooks.
#     Not needed; the project does not define custom lifetime hooks.
#
#   dotOperators — enables custom `.` and `.=` operator overloading.
#     Not needed; the project does not define dot operators.
#
#   callOperator — enables `()` operator overloading on non-proc types.
#     Not needed; the project does not overload the call operator.
#
#   parallel — enables the `parallel` statement for structured parallelism
#     with compile-time data-race checking. Requires the threadpool module.
#     Not needed; the project uses explicit threading, not spawn/parallel.
#
#   codeReordering — allows top-level declarations in any order within a
#     module. Fragile; known to interact poorly with macros and templates.
#
#   compiletimeFFI — allows calling C libraries at compile time via the VM.
#     Requires building Nim with -d:nimHasLibFFI. Not needed.
#
#   vmopsDanger — enables dangerous VM operations (file I/O, process exec)
#     at compile time. Security risk; not needed.
#
#   flexibleOptionalParams — relaxes rules for optional parameters in
#     routine signatures. Not needed; all project signatures use explicit
#     defaults.
#
#   dynamicBindSym — enables runtime symbol lookup in macros via bindSym
#     with a non-literal argument. Not needed; the project does not use
#     dynamic macro symbol resolution.

