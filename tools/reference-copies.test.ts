// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { $, file, write } from "bun";
import { type Rebuild, missing, rebuild } from "./reference-copies";
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { copyCheckout } from "./reference-checkout";
import { firstLine } from "./lib";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";

let root = "";
let commit = "";

/** A project with one document and one image, and the copies an earlier build left. */
beforeAll(async () => {
  root = await mkdtemp(`${tmpdir()}/reference-copies-`);
  const project = `${root}/project`;
  await write(`${project}/docs/page.md`, "new");
  await write(`${project}/docs/image.png`, "image");
  await $`git init -q --object-format=sha1 ${project} && git -C ${project} add .`;
  await $`git -C ${project} config uploadpack.allowFilter true`;
  await $`git -C ${project} config uploadpack.allowAnySHA1InWant true`;
  await $`git -C ${project} -c user.name=t -c user.email=t@example.org -c commit.gpgsign=false commit -qm t`;
  commit = firstLine(await $`git -C ${project} rev-parse HEAD`.text());
});

afterAll(async () => {
  await $`rm -rf ${root}`;
});

/** A rebuild of the copies in `<root>/<name>` from the given path of the project. */
const jobOf = async (name: string, path: string): Promise<Rebuild> => {
  const copies = `${root}/${name}`;
  await write(`${copies}/docs/page.md`, "old");
  await write(`${copies}/STAMP`, "old");
  const repository = `file://${root}/project`;
  const checkout = { commit, name: "project", paths: [path], repository, root: "" };
  const downloads = `${root}/${name}-downloads`;
  return {
    checkouts: [checkout],
    downloads,
    fetch: async (): Promise<void> => {
      await $`mkdir -p ${downloads}`;
    },
    fill: async (): Promise<void> => {
      await copyCheckout(checkout, downloads, copies);
    },
    outputs: [`${copies}/docs`, `${copies}/STAMP`],
  };
};

const textsOf = async (name: string): Promise<string[]> => {
  const texts = await Promise.all(
    ["docs/page.md", "STAMP"].map(async (each) => {
      const text = await file(`${root}/${name}/${each}`).text();
      return text;
    }),
  );
  return texts;
};

const offline = async (): Promise<void> => {
  await Promise.reject(new Error("offline"));
};

/** The message a rebuild fails with, or the empty string. */
const failureOf = async (job: Rebuild): Promise<string> => {
  try {
    await rebuild(job);
    return "";
  } catch (error) {
    return String(error);
  }
};

describe("a rebuild of the copies", () => {
  test("replaces the old ones, and leaves out images", async () => {
    await rebuild(await jobOf("good", "docs"));
    expect(await missing(`${root}/good`, ["docs/page.md", "docs/image.png", "STAMP"])).toEqual([
      "docs/image.png",
      "STAMP",
    ]);
    expect(await file(`${root}/good/docs/page.md`).text()).toBe("new");
  });

  test("leaves the old ones and their stamp when a project moved its documents", async () => {
    const job = await jobOf("moved", "documentation");
    expect(await failureOf(job)).toContain("pathspec 'documentation' did not match");
    expect(await textsOf("moved")).toEqual(["old", "old"]);
  });

  test("leaves the old ones and their stamp when a download fails", async () => {
    const job = await jobOf("offline", "docs");
    expect(await failureOf(Object.assign(job, { fetch: offline }))).toContain("offline");
    expect(await textsOf("offline")).toEqual(["old", "old"]);
  });
});
