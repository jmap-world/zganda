// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The books of Rust's toolchain, for tools/reference.ts, from the `rust-docs` component Rust
 * publishes with each release. The component is HTML, the only form that holds rustc's lint
 * listing, which Rust's build generates.
 */

import * as lib from "./lib";
import { $, Glob, file, write } from "bun";
import type { Download } from "./reference-pins";

/** The component differs by platform in the standard library's pages alone, which are not copied,
 * so one platform's serves every host and needs one checksum. */
const TARGET = "x86_64-unknown-linux-gnu";
const SITE = "https://static.rust-lang.org/dist";
const BOOKS = ["cargo", "rustc", "clippy", "reference", "edition-guide", "error_codes"];
/** The directories above a book in the tarball: the component's, its name's and its path's. */
const HTML = "rust-docs/share/doc/rust/html";
const ABOVE_BOOK = 6;
const MAIN = "<main>";
const MAIN_END = "</main>";
const NOT_FOUND = -1;

/** The component's tarball for a version of Rust. */
export const booksTarball = (version: string): string => `rust-docs-${version}-${TARGET}.tar.xz`;

export const booksUrl = (version: string): string => `${SITE}/${booksTarball(version)}`;

/**
 * The text of a book's page without the frame mdBook repeats around each, some 20 kB of menus
 * and scripts; the empty string for a page with no text of its own, such as a redirection.
 */
export const pageText = (html: string): string => {
  const start = html.indexOf(MAIN);
  const end = html.lastIndexOf(MAIN_END);
  if (start === NOT_FOUND || end < start) {
    return "";
  }
  return `${html.slice(start + MAIN.length, end).trim()}\n`;
};

const trimPage = async (page: string): Promise<void> => {
  const text = pageText(await file(page).text());
  if (text === "") {
    await file(page).delete();
    return;
  }
  await write(page, text);
};

/** Unpacks each book's pages into `<into>/<book>`, without the page that repeats a whole book. */
export const unpackBooks = async (
  download: Download,
  downloads: string,
  into: string,
): Promise<void> => {
  const top = download.name.replace(/\.tar\.xz$/u, "");
  const members = BOOKS.map((book) => `${top}/${HTML}/${book}`);
  await lib.say(`== ${download.into}`);
  await $`mkdir -p ${into}`;
  await $`tar -xJf ${downloads}/${download.name} -C ${into} --strip-components=${ABOVE_BOOK} ${members}`;
  await $`find ${into} -type f ${"("} -not -name ${"*.html"} -or -name print.html ${")"} -delete`;
  const pages = await Array.fromAsync(new Glob("**/*.html").scan({ absolute: true, cwd: into }));
  await Promise.all(
    pages.map(async (page) => {
      await trimPage(page);
    }),
  );
  await $`find ${into} -type d -empty -delete`;
};
