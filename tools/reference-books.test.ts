// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

import { describe, expect, test } from "bun:test";
import { pageText } from "./reference-books";

describe("a page of a book", () => {
  test("is cut down to its text", () => {
    const page = "<body><nav>menu</nav><main>\n  <h1>Title</h1>\n</main><script></script></body>";
    expect(pageText(page)).toBe("<h1>Title</h1>\n");
  });

  test("with no text of its own gives nothing", () => {
    expect(pageText('<p>Redirecting to <a href="b.html">b</a></p>')).toBe("");
  });
});
