# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

# Package

version = "0.1.0"
author = "Aryan Ameri"
description = "Cross-platform desktop email client"
license = "GPL-3.0-only"
srcDir = "src"
bin = @["zganda"]
binDir = "bin"

# Dependencies

requires "nim >= 2.4.2"
# nim-seaqt is a preview that may be rebased: pinned by full commit on the
# qt-6.12 branch, and nimble.lock records the checksum.
requires "https://github.com/seaqt/nim-seaqt#03780b0b9624bdf94cab23a30edad239365ca4ba"

# =============================================================================
# Compiler switches — mirrored from config.nims, which is the copy that
# counts: the Nim compiler reads config.nims but NOT .nimble files, so
# nim c, testament and nim check never see these lines. They are kept
# here so the package metadata states the battery it is built under.
# Edit config.nims first, then this list; comments and rationale live
# there.
# =============================================================================

--mm:
  orc
--threads:
  on
--panics:
  on
--experimental:
  strictDefs
--experimental:
  strictEffects
# --- Correctness ---
--warningAsError:
  UnusedImport
--warningAsError:
  Deprecated
--warningAsError:
  XIsNeverRead
--warningAsError:
  XmightNotBeenInit
--warningAsError:
  UnreachableCode
--warningAsError:
  UnreachableElse
--warningAsError:
  ResultShadowed
--warningAsError:
  UnsafeDefault
--warningAsError:
  UnsafeCode
--warningAsError:
  ImplicitDefaultValue
--warning:
  ObservableStores:on
--warningAsError:
  ObservableStores
--warningAsError:
  CaseTransition
--warningAsError:
  InvalidCmpOp
# --- Type safety ---
--warningAsError:
  CStringConv
--warningAsError:
  EnumConv
--warningAsError:
  HoleEnumConv
--warningAsError:
  PtrToCstringConv
--warningAsError:
  CastSizes
--warningAsError:
  EachIdentIsTuple
--warningAsError:
  InheritFromException
--warning:
  AnyEnumConv:on
--warningAsError:
  AnyEnumConv
--warning:
  BareExcept:on
--warningAsError:
  BareExcept
# --- Initialisation & memory safety ---
--warningAsError:
  ProveInit
--warningAsError:
  Uninit
--warningAsError:
  UnsafeSetLen
--warningAsError:
  WriteToForeignHeap
--warningAsError:
  GcMem
--warningAsError:
  GcUnsafe2
--warningAsError:
  Destructor
--warningAsError:
  CycleCreated
--warningAsError:
  GlobalVarConstructorTemporary
# --- Thread safety ---
--warningAsError:
  LockLevel
--warningAsError:
  Effect
# --- Compiler/config ---
--warningAsError:
  CannotOpenFile
--warningAsError:
  CannotOpen
--warningAsError:
  FileChanged
--warningAsError:
  ConfigDeprecated
--warningAsError:
  UnknownMagic
--warningAsError:
  UnknownNotes
--warningAsError:
  UnknownSubstitutionX
--warningAsError:
  RedefinitionOfLabel
--warningAsError:
  IgnoredSymbolInjection
--warningAsError:
  ImplicitTemplateRedefinition
# --- Style & formatting ---
--warningAsError:
  DotLikeOps
--warningAsError:
  SmallLshouldNotBeUsed
--warningAsError:
  Spacing
--warningAsError:
  OctalEscape
--warningAsError:
  LongLiterals
--warningAsError:
  UnnamedBreak
--warningAsError:
  StmtListLambda
--warningAsError:
  TypelessParam
--warningAsError:
  UseBase
--warningAsError:
  AboveMaxSizeSet
--warningAsError:
  IndexCheck
--warningAsError:
  StrictNotNil
--warning:
  StdPrefix:on
--warningAsError:
  StdPrefix
# --- Documentation ---
--warningAsError:
  AmbiguousLink
--warningAsError:
  BrokenLink
--warningAsError:
  warnRstStyle
--warningAsError:
  CommentXIgnored
--warningAsError:
  LanguageXNotSupported
--warningAsError:
  FieldXNotSupported
--warningAsError:
  UnusedImportdoc
# --- Meta ---
--warningAsError:
  User
--hintAsError:
  DuplicateModuleImport
--floatChecks:
  on
--overflowChecks:
  on
# --- New in Nim 2.4, off by default, explicitly enabled ---
--warning:
  ImplicitCyclicImport:on
--warningAsError:
  ImplicitCyclicImport
--styleCheck:
  hint
--boundChecks:
  on
--objChecks:
  on
--rangeChecks:
  on
--fieldChecks:
  on
--assertions:
  on
# --- Warnings NOT promoted to errors ---
# --- Experimental features NOT enabled ---
