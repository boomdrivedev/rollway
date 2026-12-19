// Rollway's rules as WebAssembly, built for size with no custom section
// (rollways-flake-gives-its-rules-as-webassembly-built-for-size), held to
// the two tables of cases in bun: each case of crates/rules/tests/cases
// judged by the module's `judge`, and each case of
// crates/rules/tests/readings, the readings' table, read by its `proposed`
// and its `part_standings`. Each answer is compared with the JSON that its
// insta snapshot holds after its header, or the error that the snapshot
// holds expected thrown as an `Error` with its words
// (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
// Beside the tables, `proposed` is held to the state that the module's
// `judge` leaves a proposal in at each answer of the table of cases, and
// to the repositories that the standing holds for a proposal.
// The reader of custom sections is boom's customSections, in its
// crates/judge/tests/wasm/examples.test.mjs at boomdrivedev/boom 82fa703d.
// The machine's build writes the snapshots (tests/cases.rs and
// tests/readings.rs).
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
const bytes = readFileSync(join(folder, "rollway_rules_bg.wasm"));
rules.initSync({ module: bytes });

const tests = join(import.meta.dir, "..");
/** The file of each case of the table of cases in the folder `name`. */
function table(name) {
  return readdirSync(join(tests, name))
    .filter((file) => file.endsWith(".json"))
    .sort();
}

const cases = table("cases");
const readings = table("readings");

/** The two readings, each the name of its export and of its snapshots. */
const readers = ["proposed", "part_standings"];

/** The case of the file `file`: its standing and its act. */
function read(file) {
  return JSON.parse(readFileSync(join(tests, "cases", file), "utf8"));
}

/** The standing of the readings' case of the file `file`. */
function standingOf(file) {
  return JSON.parse(readFileSync(join(tests, "readings", file), "utf8")).standing;
}

/**
 * The text that a case gives `judge` for `value`: a string as it is, as
 * the machine's table gives it, and any other value as its JSON.
 */
function text(value) {
  return typeof value === "string" ? value : JSON.stringify(value);
}

/**
 * What the insta snapshot named `name` holds after its header, the block
 * between its first two lines of `---`.
 */
function snapshot(name) {
  const held = readFileSync(join(tests, "snapshots", `${name}.snap`), "utf8");
  return held.split(/^---$/m).slice(2).join("---").trim();
}

/**
 * The name of each custom section of the module `bytes`, in order: each
 * section is its id, a byte, and its size, an unsigned LEB128, and a
 * custom section, of id 0, begins with its name.
 */
function customSections(bytes) {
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
function thrown(call) {
  try {
    call();
  } catch (error) {
    return error;
  }
  return undefined;
}

/**
 * Holds the answer of `call` to what a snapshot holds, `held`: JSON text
 * equal to its JSON, or, where it holds `error: ` and words, an `Error`
 * thrown with those words.
 */
function expectHeld(call, held) {
  const words = held.startsWith("error: ") ? held.slice("error: ".length) : undefined;
  if (words === undefined) {
    expect(JSON.parse(call())).toEqual(JSON.parse(held));
  } else {
    const error = thrown(call);
    expect(error).toBeInstanceOf(Error);
    expect(error.message).toBe(words);
  }
}

describe("the module built for size", () => {
  test("holds no custom section: no debug data, no names, no producers and no target features", () => {
    expect(customSections(bytes)).toEqual([]);
  });

  test("finds the custom section of a module that holds one", () => {
    const header = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    const types = [0x01, 0x01, 0x00];
    const name = [0x00, 0x05, 0x04, ...new TextEncoder().encode("name")];
    expect(customSections(Uint8Array.from([...header, ...types, ...name]))).toEqual(["name"]);
  });
});

describe("the module answers each case as the machine's build does", () => {
  for (const file of cases) {
    test(file, () => {
      const { standing, act } = read(file);
      expectHeld(
        () => rules.judge(text(standing), text(act)),
        snapshot(`cases__each_case_answers_as_its_snapshot@${file}`),
      );
    });
  }
});

describe("the module reads each case of the readings as the machine's build does", () => {
  for (const file of readings) {
    for (const reader of readers) {
      test(`${reader}: ${file}`, () => {
        const standing = standingOf(file);
        expectHeld(() => rules[reader](text(standing)), snapshot(`readings__${reader}@${file}`));
      });
    }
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

test("the module reads a changed proposal, with its unit under its new name", () => {
  const standing = standingOf("a-changed-proposal.json");
  const [proposal] = standing.proposals;
  const [{ number, change }] = proposal.changes;
  expect(change.act).toBe("rename-unit");
  const entries = JSON.parse(rules.proposed(JSON.stringify(standing)));
  expect(entries).toHaveLength(1);
  const [entry] = entries;
  expect(entry.proposal).toBe(proposal.proposal);
  expect(entry.changes).toBe(number);
  expect(entry.changes).toBe(1);
  expect(entry.units.find((unit) => unit.id === change.unit).name).toBe(change.name);
});

test("the module reads a standing with no proposal as no entry", () => {
  const standing = standingOf("a-standing-with-no-proposal.json");
  expect(standing.proposals).toEqual([]);
  for (const reader of readers) {
    expect(JSON.parse(rules[reader](JSON.stringify(standing)))).toEqual([]);
  }
});

test("the module reads a yes beside a part that waits", () => {
  const standing = standingOf("a-yes-beside-a-part-that-waits.json");
  const [proposal] = standing.proposals;
  expect(proposal.state).toBe("waiting");
  const [yes] = proposal.answers;
  expect(yes.answer).toBe("approved");
  const [entry] = JSON.parse(rules.part_standings(JSON.stringify(standing)));
  expect(entry.proposal).toBe(proposal.proposal);
  expect(entry.parts).toHaveLength(2);
  const approved = entry.parts.find((each) => each.part.owner === yes.owner);
  expect(approved.state).toBe("approved");
  expect(approved.answer).toEqual(yes);
  expect(approved.stands).toBe(true);
  const waiting = entry.parts.find((each) => each.part.owner !== yes.owner);
  expect(waiting.state).toBe("waiting");
  expect(waiting.answer).toBeNull();
  expect(waiting.stands).toBe(false);
});

test("the module reads a yes that no longer stands", () => {
  const standing = standingOf("a-yes-that-no-longer-stands.json");
  const [proposal] = standing.proposals;
  expect(proposal.state).toBe("waiting");
  const [yes] = proposal.answers;
  expect(yes.answer).toBe("approved");
  const [{ number, change }] = proposal.changes;
  expect(number).toBeGreaterThan(yes.changes);
  const [entry] = JSON.parse(rules.part_standings(JSON.stringify(standing)));
  expect(entry.changes).toBe(number);
  const part = entry.parts.find((each) => each.part.owner === yes.owner);
  expect(part.part.units.map((unit) => unit.id)).toContain(change.unit);
  expect(part.state).toBe("waiting");
  expect(part.answer).toEqual(yes);
  expect(part.stands).toBe(false);
});

test("the module's readings throw an Error for a standing that lacks its proposals", () => {
  const standing = standingOf("a-standing-that-lacks-its-proposals.json");
  expect(JSON.parse(standing)).not.toHaveProperty("proposals");
  for (const reader of readers) {
    const error = thrown(() => rules[reader](standing));
    expect(error).toBeInstanceOf(Error);
    expect(error.message).toMatch(/^the standing cannot be read: missing field `proposals`/);
  }
});

/** The state of each part of the entry `entry` of `part_standings`, in its order. */
function partStates(entry) {
  return entry.parts.map((part) => part.state);
}

// Each answer of the table of cases, judged by the module, leaves its
// proposal in the state that the module's `proposed` gives of the standing
// it leaves, with its parts as `part_standings` gives them. A part sent
// back leaves its proposal waiting, since it waits on the planner and its
// repositories stay in a waiting proposal
// (a-proposal-takes-a-yes-for-each-owners-part;
// a-repository-is-in-at-most-one-waiting-proposal).
const answers = [
  ["the-first-of-two-yeses.json", ["waiting", "waiting"], "waiting", ["approved", "waiting"]],
  ["the-last-yes.json", ["approved", "waiting"], "approved", ["approved", "approved"]],
  ["one-part-sent-back.json", ["approved", "waiting"], "waiting", ["approved", "sent-back"]],
  ["each-part-dropped.json", ["dropped", "waiting"], "dropped", ["dropped", "dropped"]],
  ["a-proposal-sent-back.json", ["waiting"], "sent-back", ["waiting"]],
];

describe("the module's proposed reading gives the state that each answer leaves", () => {
  for (const [file, partsBefore, state, partsAfter] of answers) {
    test(file, () => {
      const { standing, act } = read(file);
      const before = JSON.stringify(standing);
      const [waiting] = JSON.parse(rules.proposed(before));
      expect(waiting.state).toBe("waiting");
      const [waitingParts] = JSON.parse(rules.part_standings(before));
      expect(partStates(waitingParts)).toEqual(partsBefore);

      const { taken } = JSON.parse(rules.judge(before, JSON.stringify(act)));
      const after = JSON.stringify(taken);
      const entries = JSON.parse(rules.proposed(after));
      expect(entries).toHaveLength(1);
      const [entry] = entries;
      expect(entry.proposal).toBe(taken.proposals[0].proposal);
      expect(entry.state).toBe(state);
      const [parts] = JSON.parse(rules.part_standings(after));
      expect(partStates(parts)).toEqual(partsAfter);
    });
  }
});

test("the module's proposed reading gives the repositories that the standing holds, and derives none", () => {
  const standing = standingOf("a-proposal-that-covers-a-repository-it-holds-no-work-in.json");
  const [proposal] = standing.proposals;
  const [entry] = JSON.parse(rules.proposed(JSON.stringify(standing)));
  expect(entry.repositories).toEqual(proposal.repositories);
  const ofWork = new Set([...entry.bolts, ...entry.units].map((each) => each.repository));
  expect(ofWork.size).toBeLessThan(proposal.repositories.length);
});

test("the module's readings throw an Error for a proposal that lacks its repositories", () => {
  const standing = standingOf("a-standing-whose-proposal-lacks-its-repositories.json");
  expect(JSON.parse(standing).proposals[0]).not.toHaveProperty("repositories");
  for (const reader of readers) {
    const error = thrown(() => rules[reader](standing));
    expect(error).toBeInstanceOf(Error);
    expect(error.message).toMatch(/^the standing cannot be read: missing field `repositories`/);
  }
});
