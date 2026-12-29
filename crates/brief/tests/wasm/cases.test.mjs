// The planning brief's crate as WebAssembly, built for size with no custom
// section, held to its two tables of cases in bun: each case of
// crates/brief/tests/composed, what is due, through the module's `compose`,
// and each case of crates/brief/tests/briefs, a brief, through its `read`.
// Each answer is compared with what the case's insta snapshot of the
// machine's build holds, or the refusal that it holds expected thrown as an
// `Error` with its words
// (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run;
// a-tools-webassembly-module-has-one-recipe-built-for-size). The machine's
// build writes the snapshots (tests/brief/composed.rs and
// tests/brief/briefs.rs).
// Its `waiting` is held to the answers that the cases of
// crates/rules/tests/waiting hold themselves, as rules:test holds the
// machine's build to them.
// crates/brief/test-wasm.sh builds the module and names its folder in
// ROLLWAY_BRIEF_WASM.

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { customSections, expectHeld, snapshot, thrown } from "../../../rules/tests/wasm/held.mjs";

const folder = process.env.ROLLWAY_BRIEF_WASM;
if (!folder) {
  throw new Error("ROLLWAY_BRIEF_WASM names no module: run crates/brief/test-wasm.sh");
}
const brief = await import(join(folder, "rollway_brief.js"));
const bytes = readFileSync(join(folder, "rollway_brief_bg.wasm"));
brief.initSync({ module: bytes });

const tests = join(import.meta.dir, "..");
const snapshots = join(tests, "brief", "snapshots");
/** The word that the brief's snapshots put before a refusal. */
const refusal = "refused: ";

/** The file of each case of the table of cases in the folder `name`. */
function table(name) {
  return readdirSync(join(tests, name))
    .filter((file) => file.endsWith(".json"))
    .sort();
}

/**
 * The text that the case `file` of the table `name` gives in its field
 * `field`: a string as it is, as the machine's table gives it, and any
 * other value as its JSON.
 */
function given(name, file, field) {
  const value = JSON.parse(readFileSync(join(tests, name, file), "utf8"))[field];
  return typeof value === "string" ? value : JSON.stringify(value);
}

test("the module built for size holds no custom section", () => {
  expect(customSections(bytes)).toEqual([]);
});

describe("the module composes each case as the machine's build does", () => {
  for (const file of table("composed")) {
    test(file, () => {
      const due = given("composed", file, "due");
      const held = snapshot(
        snapshots,
        `brief__composed__each_case_answers_as_its_snapshot@${file}`,
      );
      expectHeld(() => brief.compose(due), held, refusal);
      if (!held.startsWith(refusal)) {
        // The text itself is the launch's parameters, so it is one text.
        expect(brief.compose(due)).toBe(held);
      }
    });
  }
});

describe("the module reads each case as the machine's build does", () => {
  for (const file of table("briefs")) {
    test(file, () => {
      expectHeld(
        () => brief.read(given("briefs", file, "brief")),
        snapshot(snapshots, `brief__briefs__each_case_answers_as_its_snapshot@${file}`),
        refusal,
      );
    });
  }
});

describe("the module says which rules wait for a plan as the machine's build does", () => {
  const waiting = join(tests, "..", "..", "rules", "tests", "waiting");
  for (const file of readdirSync(waiting).sort()) {
    test(file, () => {
      const { given, answer } = JSON.parse(readFileSync(join(waiting, file), "utf8"));
      expect(JSON.parse(brief.waiting(JSON.stringify(given)))).toEqual(answer);
    });
  }

  test("throws an Error for text that does not read", () => {
    expect(thrown(() => brief.waiting("{}"))).toBeInstanceOf(Error);
  });
});

test("the module throws an Error for a brief past the bound", () => {
  const due = JSON.parse(given("composed", "an-ask-of-one-repository.json", "due"));
  due.repositories[0].claims[0].statement = "a".repeat(16_384);
  const error = thrown(() => brief.compose(JSON.stringify(due)));
  expect(error).toBeInstanceOf(Error);
  expect(error.message).toContain("at most 16384");
});
