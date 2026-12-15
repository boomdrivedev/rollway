// Rollway's rules as WebAssembly, built in release, held to the table of
// cases in bun: each case of crates/rules/tests/cases judged by the
// module's `judge`, and its verdict compared with the JSON that the case's
// insta snapshot holds after its header, or the error that the snapshot
// holds expected thrown as an `Error` with its words
// (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
// The machine's build writes the snapshots (tests/cases.rs).
// crates/rules/test-wasm.sh builds the module and names its folder in
// ROLLWAY_RULES_WASM.

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const folder = process.env.ROLLWAY_RULES_WASM;
if (!folder) {
  throw new Error("ROLLWAY_RULES_WASM names no module: run crates/rules/test-wasm.sh");
}
const rules = await import(join(folder, "rollway_rules.js"));
rules.initSync({ module: readFileSync(join(folder, "rollway_rules_bg.wasm")) });

const tests = join(import.meta.dir, "..");
const cases = readdirSync(join(tests, "cases"))
  .filter((file) => file.endsWith(".json"))
  .sort();

/** The case of the file `file`: its standing and its act. */
function read(file) {
  return JSON.parse(readFileSync(join(tests, "cases", file), "utf8"));
}

/**
 * The text that a case gives `judge` for `value`: a string as it is, as
 * the machine's table gives it, and any other value as its JSON.
 */
function text(value) {
  return typeof value === "string" ? value : JSON.stringify(value);
}

/**
 * What the insta snapshot of the case `file` holds after its header, the
 * block between its first two lines of `---`.
 */
function snapshot(file) {
  const held = readFileSync(
    join(tests, "snapshots", `cases__each_case_answers_as_its_snapshot@${file}.snap`),
    "utf8",
  );
  return held.split(/^---$/m).slice(2).join("---").trim();
}

/** What `call` throws, or undefined where it throws nothing. */
function thrown(call) {
  try {
    call();
  } catch (error) {
    return error;
  }
  return undefined;
}

describe("the module answers each case as the machine's build does", () => {
  for (const file of cases) {
    test(file, () => {
      const { standing, act } = read(file);
      const held = snapshot(file);
      const words = held.startsWith("error: ") ? held.slice("error: ".length) : undefined;
      if (words === undefined) {
        expect(JSON.parse(rules.judge(text(standing), text(act)))).toEqual(JSON.parse(held));
      } else {
        const error = thrown(() => rules.judge(text(standing), text(act)));
        expect(error).toBeInstanceOf(Error);
        expect(error.message).toBe(words);
      }
    });
  }
});

test("the module takes the hold of an open bolt, and gives the bolt held", () => {
  const { standing, act } = read("a-bolt-held.json");
  const verdict = JSON.parse(rules.judge(JSON.stringify(standing), JSON.stringify(act)));
  const bolt = verdict.taken.plan.bolts.find((each) => each.bolt === act.args.bolt);
  expect(bolt.held).toBe(true);
});

test("the module throws an Error for an event of no act", () => {
  const { standing, act } = read("an-event-of-no-act.json");
  expect(act.name).toBe("v1.UnitRenamed");
  const error = thrown(() => rules.judge(JSON.stringify(standing), JSON.stringify(act)));
  expect(error).toBeInstanceOf(Error);
  expect(error.message).toBe("the event v1.UnitRenamed is no act on the plan or a proposal");
});

test("the module takes an elaboration's event, and gives the elaboration waiting", () => {
  const { act } = read("an-elaboration-proposed-beside-a-waiting-proposal.json");
  const standing = { plan: { bolts: [], units: [], lines: {} }, proposals: [] };
  const verdict = JSON.parse(rules.judge(JSON.stringify(standing), JSON.stringify(act)));
  expect(verdict.taken.elaborations).toEqual([
    {
      elaboration: act.args.elaboration,
      intent: act.args.intent,
      kind: act.args.kind,
      state: "waiting",
    },
  ]);
});

test("the module takes a yes of one of two parts, and gives the part's yes with the plan as it stood", () => {
  const { standing, act } = read("the-first-of-two-yeses.json");
  expect(act.name).toBe("v5.PartAnswered");
  const [proposal] = standing.proposals;
  expect(proposal.parts.at(-1).parts.map((part) => part.owner)).toHaveLength(2);
  const verdict = JSON.parse(rules.judge(JSON.stringify(standing), JSON.stringify(act)));
  const [taken] = verdict.taken.proposals;
  expect(taken.state).toBe("waiting");
  expect(taken.answers).toEqual([
    { owner: act.args.owner, answer: "approved", changes: act.args.changes },
  ]);
  expect(verdict.taken.plan).toEqual(standing.plan);
});
