// What the bun tests of Rollway's WebAssembly modules share, the rules'
// (crates/rules/tests/wasm) and the planning brief's
// (crates/brief/tests/wasm): the reading of an insta snapshot, the holding
// of a module's answer to it, and the list of a module's custom sections
// (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
// The reader of custom sections is boom's customSections, in its
// crates/judge/tests/wasm/examples.test.mjs at boomdrivedev/boom 82fa703d.

import { expect } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

/**
 * What the insta snapshot named `name` in the folder `folder` holds after
 * its header, the block between its first two lines of `---`.
 */
export function snapshot(folder, name) {
  const held = readFileSync(join(folder, `${name}.snap`), "utf8");
  return held.split(/^---$/m).slice(2).join("---").trim();
}

/**
 * The name of each custom section of the module `bytes`, in order: each
 * section is its id, a byte, and its size, an unsigned LEB128, and a
 * custom section, of id 0, begins with its name.
 */
export function customSections(bytes) {
  let at = 8;
  const number = () => {
    let value = 0;
    let shift = 0;
    let byte;
    do {
      byte = bytes[at++];
      value += (byte & 0x7f) * 2 ** shift;
      shift += 7;
    } while (byte & 0x80);
    return value;
  };
  const names = [];
  while (at < bytes.length) {
    const id = bytes[at++];
    const size = number();
    const end = at + size;
    if (id === 0) {
      const length = number();
      names.push(new TextDecoder().decode(bytes.subarray(at, at + length)));
    }
    at = end;
  }
  return names;
}

/** What `call` throws, or undefined where it throws nothing. */
export function thrown(call) {
  try {
    call();
  } catch (error) {
    return error;
  }
  return undefined;
}

/**
 * Holds the answer of `call` to what a snapshot holds, `held`: JSON text
 * equal to its JSON, or, where it holds `refusal`, the word that the
 * table's snapshots put before a refusal, such as `error: `, and words, an
 * `Error` thrown with those words.
 */
export function expectHeld(call, held, refusal) {
  const words = held.startsWith(refusal) ? held.slice(refusal.length) : undefined;
  if (words === undefined) {
    expect(JSON.parse(call())).toEqual(JSON.parse(held));
  } else {
    const error = thrown(call);
    expect(error).toBeInstanceOf(Error);
    expect(error.message).toBe(words);
  }
}
