// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Whether a process runs inside the pinned Flatpak SDK, with its pinned extensions and their
 * languages, for tools/sdk.ts.
 */

import {
  type Arch,
  type Component,
  type FlatpakPin,
  parseKeyFile,
  refOf,
  runRefOf,
} from "./sdk-pins";

/** The file Flatpak writes at the root of every sandbox, naming the runtime and its commit. */
export const FLATPAK_INFO = "/.flatpak-info";

/** Where the SDK has the directory of each installed language. */
export const LANGUAGES = "/usr/share/runtime/locale";

const START = 0;
const FIRST = 1;

/** The runtime a sandbox was started from, as its /.flatpak-info names it. */
export interface Sandbox {
  /** `runtime/org.kde.Sdk/x86_64/6.12`. */
  readonly runtime: string;
  readonly commit: string;
  /** The commit of each extension mounted in it, by identifier. */
  readonly extensions: Readonly<Record<string, string>>;
}

/** The extensions of `runtime-extensions=id=commit;id=commit`, by identifier. */
const extensionsOf = (listed: string): Record<string, string> =>
  Object.fromEntries(
    listed
      .split(";")
      .filter((entry) => entry.includes("="))
      .map((entry): [string, string] => {
        const equals = entry.indexOf("=");
        return [entry.slice(START, equals), entry.slice(equals + FIRST)];
      }),
  );

/** The runtime, commit and extensions of a sandbox, from the text of its /.flatpak-info. */
export const parseFlatpakInfo = (written: string): Sandbox => {
  const keys = parseKeyFile(written);
  return {
    commit: keys.get("Instance.runtime-commit") ?? "",
    extensions: extensionsOf(keys.get("Instance.runtime-extensions") ?? ""),
    runtime: keys.get("Runtime.runtime") ?? "",
  };
};

/** What is wrong with an extension as the sandbox mounts it, or the empty string. */
const extensionProblem = (sandbox: Sandbox, extension: Component, arch: Arch): string => {
  const { id } = extension;
  const { [id]: mounted = "not mounted" } = sandbox.extensions;
  if (mounted !== extension.commits[arch]) {
    return `the extension ${id} is ${mounted}, not the pinned ${extension.commits[arch]}; run \`just platform\` outside the SDK`;
  }
  return "";
};

/** The pinned languages of a component that are not among those found. */
export const missingLanguages = (component: Component, found: readonly string[]): string[] =>
  component.languages.filter((language) => !found.includes(language));

/** What is wrong with the languages found of a component, or the empty string. */
export const languageProblem = (component: Component, found: readonly string[]): string => {
  const missing = missingLanguages(component, found);
  if (missing.length > START) {
    return `${component.id} holds no translations for ${missing.join(", ")}; run \`just platform\` outside the SDK`;
  }
  return "";
};

/**
 * What is wrong with running a build here, or the empty string when this process runs inside the
 * pinned SDK and extensions at their pinned commits. Outside any sandbox the remedy is to enter
 * it; at another commit, to move the installation, which only the host can do.
 */
export const sandboxProblem = (sandbox: Sandbox | false, pin: FlatpakPin, arch: Arch): string => {
  const entry = "run the recipe as `bun tools/sdk.ts run -- just <recipe>`";
  if (sandbox === false) {
    return `not inside the ${runRefOf(pin)} SDK; ${entry}`;
  }
  const wanted = `runtime/${refOf(pin.sdk, arch)}`;
  if (sandbox.runtime !== wanted) {
    return `inside the runtime \`${sandbox.runtime}\`, not ${wanted}; ${entry}`;
  }
  if (sandbox.commit !== pin.sdk.commits[arch]) {
    return `inside ${wanted} at commit ${sandbox.commit}, not the pinned ${pin.sdk.commits[arch]}; run \`just platform\` outside the SDK`;
  }
  return (
    extensionProblem(sandbox, pin.extension, arch) || extensionProblem(sandbox, pin.locale, arch)
  );
};
