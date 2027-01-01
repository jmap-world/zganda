// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { checkMsvc, fullVersionOf, linkerVariable, parseMsvc } from "./platform-msvc";
import { describe, expect, test } from "bun:test";

const SUM_BYTES = 32;
const SUM = "ab".repeat(SUM_BYTES);
const PINNED = {
  compiler: "19.52.37032",
  sha256: SUM,
  url: "https://host/x.exe",
  version: "18.13.2",
};
const BANNER = "Microsoft (R) C/C++ Optimizing Compiler Version 19.52.37032 for ARM64\r\nusage: cl";

const tableWith = (sha256: string): string =>
  `[msvc]\nversion = "18.13.2"\ncompiler = "19.52.37032"\nurl = "https://host/x.exe"\nsha256 = "${sha256}"\n`;

describe("the Build Tools pin", () => {
  test("is read whole", () => {
    expect(parseMsvc(tableWith(SUM))).toEqual(PINNED);
  });

  test("is refused when it is missing or its checksum is not one", () => {
    expect(() => parseMsvc("[variants]\n")).toThrow("is not a string");
    expect(() => parseMsvc(tableWith("abcd"))).toThrow("is not 64 hexadecimal digits");
  });
});

describe("the compiler", () => {
  test("has the full version its banner gives", () => {
    expect(fullVersionOf(BANNER)).toBe("195237032");
    expect(fullVersionOf("Compiler Version 19.5.123 for x64")).toBe("190500123");
    expect(() => fullVersionOf("cl: not found")).toThrow("printed no `Version");
  });

  test("is refused unless it is the build the variant records", () => {
    checkMsvc(BANNER, "195237032", PINNED);
    expect(() => {
      checkMsvc(BANNER, "195237033", PINNED);
    }).toThrow("is not the platform's 195237033");
  });
});

test("the linker's variable names the Rust target of the processor", () => {
  expect(linkerVariable("x64")).toBe("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER");
  expect(linkerVariable("arm64")).toBe("CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_LINKER");
  expect(() => linkerVariable("ia32")).toThrow("no Rust target");
});
