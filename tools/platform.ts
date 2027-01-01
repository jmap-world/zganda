// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The zganda-platform variant this machine builds against, under build/platform/. Commands, each
 * taking the kind of variant, `debug` when none is given:
 * `fetch [kind]` verifies the provenance of the pinned index, pulls its layers, unpacks them in
 * the index's order, stamps the prefix and writes its environment file, which mise loads;
 * `check [kind]` exits 1 when the prefix is missing or is not the pinned one, or when this
 * machine's compiler cannot link it;
 * `run <kind> -- <command>` runs a command with the environment of that variant.
 * On Windows each runs in the environment vcvarsall.bat sets up, since the environment file
 * names MSVC's linker. One more command, `msvc <directory>`, downloads the installer of the
 * Visual Studio Build Tools that platform.toml pins.
 */

import * as lib from "./lib";
import * as msvc from "./platform-msvc";
import * as pins from "./platform-pins";
import { $, file, spawn, write } from "bun";
import process, { argv, env, platform } from "node:process";
import { child } from "./workflows";
import { readdir } from "node:fs/promises";

const ROOT = `${pins.REPO}/build/platform`;
const SOURCE = "jmap-world/zganda-platform";
const INDEX = "application/vnd.oci.image.index.v1+json";
const STAMP = "zganda-platform.ref";
const COMMAND_ARGUMENT = 2;
const KIND_ARGUMENT = 3;
const NONE = 0;
const FIRST = 1;

/** Where a variant is unpacked. */
const prefixOf = (pin: pins.Pin): string => `${ROOT}/${pin.key}`;

/** The environment file of a variant: mise loads the one of this machine's debug variant. */
const envFileOf = (pin: pins.Pin): string => `${ROOT}/${pin.key}.env`;

/**
 * Refuses an index whose provenance GitHub does not attest: built from the platform's main
 * branch by its publishing workflow on a hosted runner. Each flag closes one way round the
 * others, so none is left out.
 */
const verify = async (pin: pins.Pin): Promise<void> => {
  await $`gh attestation verify oci://${pin.repository}@${pin.digest} --repo ${SOURCE} --signer-workflow ${SOURCE}/.github/workflows/publish.yml --source-ref refs/heads/main --deny-self-hosted-runners`;
};

/** The digests of the index's layers, in the order they are unpacked. */
const layersOf = async (pin: pins.Pin): Promise<string[]> => {
  const index: unknown = await $`oras manifest fetch ${pin.repository}@${pin.digest}`
    .quiet()
    .json();
  if (typeof index !== "object" || index === null || !("manifests" in index)) {
    throw new lib.RefusalError(`${pin.reference}: not an index of layers`);
  }
  const { manifests } = index;
  if (!("mediaType" in index) || index.mediaType !== INDEX || !Array.isArray(manifests)) {
    throw new lib.RefusalError(`${pin.reference}: not an index of layers`);
  }
  return manifests.map((manifest: unknown): string => {
    if (typeof manifest !== "object" || manifest === null || !("digest" in manifest)) {
      throw new lib.RefusalError(`${pin.reference}: a layer has no digest`);
    }
    return String(manifest.digest);
  });
};

/** Pulls one layer into a directory of its own, and returns its archive. */
const pull = async (pin: pins.Pin, digest: string, into: string): Promise<string> => {
  await $`oras pull -o ${into} ${pin.repository}@${digest}`.quiet();
  const names = await readdir(into);
  const archive = names.find((name) => name.endsWith(".tar.gz"));
  if (typeof archive !== "string") {
    throw new lib.RefusalError(`${pin.repository}@${digest}: the layer holds no .tar.gz archive`);
  }
  return `${into}/${archive}`;
};

/** The value each placeholder of the flags file stands for on this machine. */
const placeholders = async (prefix: string): Promise<Record<string, string>> => {
  const values: Record<string, string> = { "{build}": pins.REPO, "{prefix}": prefix };
  if (platform === "darwin") {
    values["{sdk}"] = lib.firstLine(await $`xcrun --sdk macosx --show-sdk-path`.quiet().text());
  }
  return values;
};

/** The environment of a build against the unpacked variant, from its flags file. */
const environmentOf = async (pin: pins.Pin): Promise<Record<string, string>> => {
  const prefix = prefixOf(pin);
  const written = await file(`${prefix}/${pins.FLAGS_FILE}`).text();
  const variables = pins.buildEnv(
    pins.fillPlaceholders(written, await placeholders(prefix)),
    prefix,
    pin.digest,
  );
  if (platform === "win32") {
    return Object.assign(variables, await msvc.windowsEnv());
  }
  return variables;
};

/**
 * The `tar` that unpacks a layer: on Windows the system's own, by its path. Git's shell puts GNU
 * tar first on the path, which reads `D:/...` as a file on a machine named `D`.
 */
const tarProgram = (): string => {
  if (platform === "win32") {
    return `${lib.setting("SystemRoot").replaceAll("\\", "/")}/System32/tar.exe`;
  }
  return "tar";
};

/** The directory of a variant's host tools, `qmlcachegen` among them, under its prefix. */
const hostTools = (): string => {
  if (platform === "win32") {
    return "host/bin";
  }
  return "host/libexec";
};

/**
 * What tells the host tools where the variant's QML modules lie, relative to the file's own
 * directory.
 */
const QML_IMPORTS = "[Paths]\nPrefix=..\nQmlImports=../qml\n";

/**
 * Gives the host tools a `qt.conf` unless the variant brought one. `qmlcachegen` looks for QML
 * modules beside itself, where there are none, and CXX-Qt passes it no import path: without the
 * file it knows no type of Qt Quick, and writes bytecode alone for every QML file.
 */
const writeQmlImports = async (prefix: string): Promise<void> => {
  const conf = `${prefix}/${hostTools()}/qt.conf`;
  if (!(await file(conf).exists())) {
    await write(conf, QML_IMPORTS);
  }
};

/** Unpacks the pinned variant afresh: nothing of an earlier one is left under the prefix. */
const fetchVariant = async (pin: pins.Pin): Promise<void> => {
  const [prefix, downloads] = [prefixOf(pin), `${ROOT}/${pin.key}.downloads`];
  await lib.say(`verifying ${pin.reference}`);
  await verify(pin);
  const layers = await layersOf(pin);
  await $`rm -rf ${prefix} ${downloads} && mkdir -p ${prefix} ${downloads}`;
  let count = NONE;
  await lib.inOrder(
    layers.map((digest) => ({ digest })),
    async ({ digest }: { readonly digest: string }) => {
      count += FIRST;
      await lib.say(`layer ${count} of ${layers.length}: ${digest}`);
      const archive = await pull(pin, digest, `${downloads}/${count}`);
      await $`${tarProgram()} -xzf ${archive} -C ${prefix}`;
      await $`rm -rf ${downloads}/${count}`;
    },
  );
  await $`rm -rf ${downloads}`;
  await writeQmlImports(prefix);
  await write(`${prefix}/${STAMP}`, `${pin.reference}\n`);
};

/** What the prefix is stamped with, or false when it has no stamp. */
const stampOf = async (pin: pins.Pin): Promise<string | false> => {
  const stamp = file(`${prefixOf(pin)}/${STAMP}`);
  if (!(await stamp.exists())) {
    return false;
  }
  const written = await stamp.text();
  return written.trim();
};

/** Whether the environment file holds what this machine would write. */
const isEnvFileCurrent = async (pin: pins.Pin): Promise<boolean> => {
  const written = file(envFileOf(pin));
  if (!(await written.exists())) {
    return false;
  }
  const held = await written.text();
  return held === pins.envFileText(await environmentOf(pin));
};

/** How the prefix differs from the pin: "missing", "stale: …", or "" when it is the pinned one. */
const staleness = async (pin: pins.Pin): Promise<string> => {
  const stamped = await stampOf(pin);
  if (typeof stamped !== "string") {
    return "missing";
  }
  if (stamped !== pin.reference) {
    return `stale: it holds ${stamped}`;
  }
  if (!(await isEnvFileCurrent(pin))) {
    return "stale: its environment file is not what this machine would write";
  }
  return "";
};

/** A version the variant's toolchain record holds under `key`. */
const recorded = async (pin: pins.Pin, key: string): Promise<string> => {
  const path = `${prefixOf(pin)}/toolchain/toolchain.json`;
  const version = child(await file(path).json(), key, "");
  if (typeof version !== "string" || version === "") {
    throw new lib.RefusalError(`${path} records no \`${key}\``);
  }
  return version;
};

/** Refuses a compiler that cannot link the variant's libraries. */
const checkCompilers = async (pin: pins.Pin): Promise<void> => {
  if (platform === "darwin") {
    const rustc = await $`rustc -vV`.quiet().text();
    pins.checkLlvm(pins.llvmOfRustc(rustc), await recorded(pin, "llvm"));
  } else if (platform === "win32") {
    const pinned = msvc.parseMsvc(await file(pins.PINS).text());
    msvc.checkMsvc(await msvc.clBanner(), await recorded(pin, "msvc_full_version"), pinned);
  }
};

const fetchCommand = async (pin: pins.Pin): Promise<void> => {
  if ((await staleness(pin)) === "") {
    await lib.say(`${prefixOf(pin)} is ${pin.reference} already`);
    return;
  }
  const stamped = await stampOf(pin);
  if (stamped !== pin.reference) {
    await fetchVariant(pin);
  }
  await write(envFileOf(pin), pins.envFileText(await environmentOf(pin)));
  await lib.say(`${prefixOf(pin)} is ${pin.reference}`);
};

const checkCommand = async (pin: pins.Pin): Promise<void> => {
  const found = await staleness(pin);
  if (found !== "") {
    throw new lib.RefusalError(
      `${prefixOf(pin)} is ${found}; run \`just platform ${pin.key.split("-").at(-FIRST)}\``,
    );
  }
  await checkCompilers(pin);
};

/** Runs a command with the variant's environment over this one's, and exits as it does. */
const runCommand = async (pin: pins.Pin, command: readonly string[]): Promise<void> => {
  await checkCommand(pin);
  if (command.length === NONE) {
    throw new lib.RefusalError("usage: platform.ts run <kind> -- <command>");
  }
  const variables = await environmentOf(pin);
  const inherited: Record<string, string | undefined> = {};
  const running = spawn([...command], {
    env: Object.assign(inherited, env, variables),
    stderr: "inherit",
    stdin: "inherit",
    stdout: "inherit",
  });
  process.exitCode = await running.exited;
};

const main = async (): Promise<void> => {
  const { [COMMAND_ARGUMENT]: command = "fetch", [KIND_ARGUMENT]: kind = "debug" } = argv;
  if (command === "msvc") {
    await msvc.fetchInstaller(kind);
    return;
  }
  const pin = await pins.readPin(pins.hostKey(kind));
  if (command === "fetch") {
    await fetchCommand(pin);
  } else if (command === "check") {
    await checkCommand(pin);
  } else if (command === "run" && argv.includes("--")) {
    await runCommand(pin, argv.slice(argv.indexOf("--") + FIRST));
  } else {
    throw new lib.RefusalError("usage: platform.ts fetch|check [kind], or run <kind> -- <command>");
  }
};

await lib.runMain(main);
