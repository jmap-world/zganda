// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What Flatpak has installed for the user of the SDK and its extensions, for tools/sdk.ts.
 */

import * as lib from "./lib";
import { languageProblem, missingLanguages } from "./sdk-sandbox";
import { $ } from "bun";
import type { Component } from "./sdk-pins";
import { readdir } from "node:fs/promises";

const NONE = 0;

/** The installed commit of a reference, or false when it is not installed. */
export const commitOf = async (ref: string): Promise<string | false> => {
  const shown = await $`flatpak info --user --show-commit ${ref}`.quiet().nothrow();
  if (shown.exitCode !== NONE) {
    return false;
  }
  return lib.firstLine(shown.stdout.toString());
};

/** The languages that have a directory under `path`, where Flatpak keeps a hidden file too. */
export const languagesIn = async (path: string): Promise<string[]> => {
  const names = await readdir(path);
  return names.filter((name) => !name.startsWith("."));
};

/**
 * The languages installed of a component, or none when it is installed whole. They are read from
 * its files: Flatpak also lists a language that was asked for and that the commit does not hold.
 */
export const languagesOf = async (component: Component, ref: string): Promise<string[]> => {
  if (component.languages.length === NONE) {
    return [];
  }
  const location = lib.firstLine(
    await $`flatpak info --user --show-location ${ref}`.quiet().text(),
  );
  const languages = await languagesIn(`${location}/files`);
  return languages;
};

/** The pinned languages that are not installed of a component. */
export const missingOf = async (component: Component, ref: string): Promise<string[]> =>
  missingLanguages(component, await languagesOf(component, ref));

/** What is wrong with the languages installed of a component, or the empty string. */
export const problemOf = async (component: Component, ref: string): Promise<string> =>
  languageProblem(component, await languagesOf(component, ref));
