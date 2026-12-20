// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What the checks that read the workflows share: the tracked workflow files, parsed, and
 * lookups into parsed YAML that take and give `unknown`, so a missing key is a fallback and
 * never an error.
 */

import * as lib from "./lib";
import { YAML, file } from "bun";

const NONE = 0;
const WORKFLOW = /^\.github\/workflows\/[^/]+\.ya?ml$/u;

/** Whether a parsed value is an object (an array is not one here). */
export const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

/** Whether a parsed value is an object that has the key. */
export const hasKey = (value: unknown, key: string): boolean => isRecord(value) && key in value;

/** The key's value in a parsed object, or the fallback when it is not an object or lacks it. */
export const child = (value: unknown, key: string, fallback: unknown): unknown => {
  if (isRecord(value) && key in value) {
    return value[key];
  }
  return fallback;
};

/** A parsed array, or an empty one when the value is not an array. */
export const list = (value: unknown): unknown[] => {
  if (Array.isArray(value)) {
    return value;
  }
  return [];
};

/** A parsed string or number as text, or the empty string. */
export const text = (value: unknown): string => {
  if (typeof value === "string" || typeof value === "number") {
    return String(value);
  }
  return "";
};

/** Every object anywhere in a parsed document, the document's own root first. */
export const objectsIn = (value: unknown): unknown[] => {
  if (Array.isArray(value)) {
    return value.flatMap((item: unknown) => objectsIn(item));
  }
  if (!isRecord(value)) {
    return [];
  }
  return [value, ...Object.values(value).flatMap((item) => objectsIn(item))];
};

/** Every tracked workflow, parsed, by path. None is a refusal: a missing workflow is no pass. */
export const readWorkflows = async (): Promise<Map<string, unknown>> => {
  const tracked = await lib.readTracked();
  const names = tracked.filter((name) => WORKFLOW.test(name));
  if (names.length === NONE) {
    throw new lib.RefusalError(".github/workflows: no workflow is tracked");
  }
  const documents = await Promise.all(
    names.map(async (name) => {
      const body = await file(name).text();
      return body;
    }),
  );
  return new Map(names.map((name, index) => [name, YAML.parse(documents[index] ?? "")]));
};
