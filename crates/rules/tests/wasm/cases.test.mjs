// Rollway's rules as WebAssembly, built for size with no custom section
// (a-tools-webassembly-module-has-one-recipe-built-for-size), held to
// the two tables of cases in bun: each case of crates/rules/tests/cases
// judged by the module's `judge`, and each case of
// crates/rules/tests/readings, the readings' table, read by its `proposed`
// and its `part_standings`. Each answer is compared with the JSON that its
// insta snapshot holds after its header, or the error that the snapshot
// holds expected thrown as an `Error` with its words
// (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
// Each case of crates/rules/tests/amendments is judged by its `amendments`.
// Each case of crates/rules/tests/rests_on is read by its `rests_on`.
// Each case of crates/rules/tests/due is read by its `due`, and each of
// crates/rules/tests/briefs by its `unit_brief`, whose answer is Markdown,
// and each of crates/rules/tests/since by its `since_made`.
// Each case of crates/rules/tests/milestones is read by its `milestones`.
// Beside the tables, `proposed` is held to the state that the module's
// `judge` leaves a proposal in at each answer of the table of cases, and
// to the repositories that the standing holds for a proposal.
// held.mjs reads the snapshots and the module's custom sections.
// The machine's build writes the snapshots (tests/rules/cases.rs,
// readings.rs, amendments.rs, due.rs, brief.rs, since.rs and milestones.rs).
// crates/rules/test-wasm.sh builds the module and names its folder in
// ROLLWAY_RULES_WASM.

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { customSections, expectHeld, snapshot, thrown } from "./held.mjs";

const folder = process.env.ROLLWAY_RULES_WASM;
if (!folder) {
  throw new Error("ROLLWAY_RULES_WASM names no module: run crates/rules/test-wasm.sh");
}
const rules = await import(join(folder, "rollway_rules.js"));
const bytes = readFileSync(join(folder, "rollway_rules_bg.wasm"));
rules.initSync({ module: bytes });

const tests = join(import.meta.dir, "..");
const snapshots = join(tests, "rules", "snapshots");
/** The word that the rules' snapshots put before a refusal. */
const refusal = "error: ";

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
 * `call`, whose refusal has no ` at line N column N` at its end, as the snapshots of
 * the amendments and of what an attempt rests on have none.
 */
function withNoColumn(call) {
  return () => {
    try {
      return call();
    } catch (error) {
      if (error instanceof Error) {
        error.message = error.message.replace(/ at line \d+ column \d+$/, "");
      }
      throw error;
    }
  };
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
        snapshot(snapshots, `rules__cases__each_case_answers_as_its_snapshot@${file}`),
        refusal,
      );
    });
  }
});

describe("the module reads each case of the readings as the machine's build does", () => {
  for (const file of readings) {
    for (const reader of readers) {
      test(`${reader}: ${file}`, () => {
        const standing = standingOf(file);
        expectHeld(
          () => rules[reader](text(standing)),
          snapshot(snapshots, `rules__readings__${reader}@${file}`),
          refusal,
        );
      });
    }
  }
});

describe("the module says what is due as the machine's build does", () => {
  for (const file of table("due")) {
    test(file, () => {
      const { standing, places, amended, newest } = JSON.parse(
        readFileSync(join(tests, "due", file), "utf8"),
      );
      expectHeld(
        () =>
          rules.due(text(standing), text(places), amended && text(amended), newest && text(newest)),
        snapshot(snapshots, `rules__due__due@${file}`),
        refusal,
      );
    });
  }
});

describe("the module says what is left of each milestone as the machine's build does", () => {
  for (const file of table("milestones")) {
    test(file, () => {
      const { standing, met } = JSON.parse(readFileSync(join(tests, "milestones", file), "utf8"));
      expectHeld(
        () => rules.milestones(text(standing), text(met)),
        snapshot(snapshots, `rules__milestones__milestones@${file}`),
        refusal,
      );
    });
  }
});

describe("the module gives a unit's brief as the machine's build does", () => {
  for (const file of table("briefs")) {
    test(file, () => {
      const { standing, unit, drive, serves } = JSON.parse(
        readFileSync(join(tests, "briefs", file), "utf8"),
      );
      const held = snapshot(snapshots, `rules__brief__unit_brief@${file}`);
      const given = () => rules.unit_brief(text(standing), unit, drive, serves && text(serves));
      if (held.startsWith(refusal)) {
        expectHeld(given, held, refusal);
      } else {
        // The brief is Markdown, compared as text.
        expect(given()).toBe(held);
      }
    });
  }
});

describe("the module judges the amendments of an attempt as the machine's build does", () => {
  const reasons = ["landed", "ended", "follows", "claims", "made_by"];
  for (const file of table("amendments")) {
    test(file, () => {
      const { given, ledger } = JSON.parse(readFileSync(join(tests, "amendments", file), "utf8"));
      const held = snapshot(snapshots, `rules__amendments__amendments@${file}`);
      expectHeld(
        withNoColumn(() => rules.amendments(text(given), text(ledger))),
        held,
        refusal,
      );
      if (held.startsWith(refusal)) {
        return;
      }
      for (const { answer, reason } of JSON.parse(held)) {
        expect(answer === "refuse" ? reasons : [null]).toContain(reason);
      }
    });
  }
});

describe("the module says what an attempt rests on as the machine's build does", () => {
  for (const file of table("rests_on")) {
    test(file, () => {
      const { given } = JSON.parse(readFileSync(join(tests, "rests_on", file), "utf8"));
      const held = snapshot(snapshots, `rules__amendments__rests_on@${file}`);
      expectHeld(
        withNoColumn(() => rules.rests_on(text(given))),
        held,
        refusal,
      );
    });
  }
});

describe("the module gives what came in since a proposal was made", () => {
  /** The case of the file `file`: its standing and its signed changes. */
  const caseOf = (file) => JSON.parse(readFileSync(join(tests, "since", file), "utf8"));

  for (const file of table("since")) {
    test(file, () => {
      const { standing, signed } = caseOf(file);
      expectHeld(
        () => rules.since_made(text(standing), text(signed)),
        snapshot(snapshots, `rules__since__each_case_reads_as_its_snapshot@${file}`),
        refusal,
      );
    });
  }

  test("a draft's unit is added, and a unit that a member changed has no mark", () => {
    const { standing, signed } = caseOf("a-draft-and-a-member-changed-it.json");
    const [{ changes }] = standing.proposals;
    const drafted = changes[0].change.unit.id;
    const [number] = signed[0].signed;
    const membered = changes.find((each) => each.number === number).change.unit;
    const [{ marks }] = JSON.parse(rules.since_made(text(standing), text(signed)));
    expect(marks[drafted]).toBe("added");
    expect(marks).not.toHaveProperty(membered);
  });
});

test("the module takes the move of a bolt that the act names by its hash, and gives its line", () => {
  const { standing, act } = read("a-bolt-moved-to-the-head-of-its-line.json");
  const verdict = JSON.parse(rules.judge(JSON.stringify(standing), JSON.stringify(act)));
  const { repository } = standing.plan.bolts.find((each) => each.bolt === act.args.bolt);
  expect(verdict.taken.plan.lines[repository][0]).toBe(act.args.bolt);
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
      subject: act.args.subject,
      intents: act.args.intents,
      kind: act.args.kind,
      state: "waiting",
    },
  ]);
});

test("the module folds a store's events by their numbers, and takes an answer over what it leaves", () => {
  const drive = "local";
  const head = "0".repeat(64);
  const fold = (standing, act, number) =>
    JSON.parse(rules.judge_at(JSON.stringify(standing), JSON.stringify(act), number));
  /** The signed act `name` of a member who read `standing`, left by event `number`. */
  const made = (standing, name, own, number) => {
    const maker = { drive, read_up_to: { number, head }, signers_last_act: null };
    const texts = [JSON.stringify(own), JSON.stringify(maker)];
    const { args } = JSON.parse(rules.made_act(JSON.stringify(standing), name, ...texts));
    return { name: `v1.${name}`, args: { ...args, signature: "signed" } };
  };
  const { act: proposed } = read("an-elaboration-proposed-beside-a-waiting-proposal.json");
  const { standing: planned } = read("waits-set-on-a-unit-of-its-own-bolt-to-run.json");
  const { elaboration } = proposed.args;
  const unit = planned.plan.units[2].id;
  const at = "2026-12-29T09:00:00Z";

  const looked = fold(planned, proposed, 7).taken;
  expect(looked.elaborations[0].last_event).toBe(7);
  const own = { elaboration, answer: "dropped", starts: null, host: null, signals: [] };
  const answer = made(looked, "ElaborationAnswered", { ...own, notes: "", at }, 7);
  const answered = fold(looked, answer, 8).taken;
  expect(answered.elaborations[0]).toMatchObject({ state: "dropped", last_event: 8 });

  const asked = JSON.parse(rules.judge(JSON.stringify(planned), JSON.stringify(proposed))).taken;
  expect(asked.elaborations[0]).not.toHaveProperty("last_event");
  expect(fold(asked, answer, 8).refused.rule).toBe("elaboration-changed-since");

  const waits = made(answered, "UnitWaitsSet", { unit, waits: [], at }, 8);
  const set = fold(answered, waits, 9).taken;
  expect(set.plan.units.find(({ id }) => id === unit).waits_set).toBe(9);
});

test("the module throws an Error for an event's number that is none", () => {
  const { standing, act } = read("an-elaboration-proposed-beside-a-waiting-proposal.json");
  const texts = [JSON.stringify(standing), JSON.stringify(act)];
  const last = Number.MAX_SAFE_INTEGER;
  for (const number of [0, -1, 1.5, last + 1, Number.NaN, Number.POSITIVE_INFINITY, undefined]) {
    const error = thrown(() => rules.judge_at(...texts, number));
    expect(error).toBeInstanceOf(Error);
    expect(error.message).toStartWith(
      `the event's number is a whole number from 1 to ${last}, and `,
    );
  }
  for (const number of [1, last]) {
    expect(thrown(() => rules.judge_at(...texts, number))).toBeUndefined();
  }
});

test("the module takes a yes of one of two parts, and gives the part's yes with the plan as it stood", () => {
  const { standing, act } = read("the-first-of-two-yeses.json");
  expect(act.name).toBe("v1.ProposalPartAnswered");
  const [proposal] = standing.proposals;
  expect(proposal.parts.at(-1).parts.map((part) => part.owner)).toHaveLength(2);
  const verdict = JSON.parse(rules.judge(JSON.stringify(standing), JSON.stringify(act)));
  const [taken] = verdict.taken.proposals;
  expect(taken.state).toBe("waiting");
  expect(taken.answers).toEqual([
    {
      owner: act.args.owner,
      answer: "approved",
      changes: act.args.changes,
      part_hash: expect.stringMatching(/^[0-9a-f]{64}$/),
    },
  ]);
  expect(verdict.taken.plan).toEqual(standing.plan);
});

test("the module makes the published yes, gives the bytes that its member signs, and checks it", () => {
  const { steps } = JSON.parse(readFileSync(join(tests, "signed", "published.json"), "utf8"));
  const yes = steps.pop().args;
  const empty = { plan: { bolts: [], units: [], lines: {} }, proposals: [] };
  const standing = steps.reduce(
    (before, step) => JSON.parse(rules.judge(JSON.stringify(before), JSON.stringify(step))).taken,
    empty,
  );
  const { proposal, owner, answer, changes, units, notes, at } = yes;
  const { drive, read_up_to, signers_last_act, signature } = yes;
  const own = { proposal, owner, answer, changes, units, notes, at };
  const maker = { drive, read_up_to, signers_last_act };
  const made = JSON.parse(
    rules.made_act(
      JSON.stringify(standing),
      "ProposalPartAnswered",
      JSON.stringify(own),
      JSON.stringify(maker),
    ),
  );
  expect({ ...made.args, signature }).toEqual(yes);
  const checked = (args) =>
    rules.check_act(
      JSON.stringify(standing),
      JSON.stringify({ name: "v1.ProposalPartAnswered", args }),
      JSON.stringify({ drive, before: read_up_to.number, head: read_up_to.head, signers_last_act }),
    );
  expect(JSON.parse(checked(yes)).signed).toBe(made.signed);
  const error = thrown(() => checked({ ...yes, drive: "local" }));
  expect(error.message).toContain('signed for the drive "local"');
});

describe("the module looks for a secret before a member's key signs", () => {
  // Made up as the test runs, so that no file of the tree holds a secret's form.
  const letters = (length) =>
    Array.from({ length }, (_, at) =>
      at % 3 === 0
        ? String.fromCharCode(97 + (at % 26))
        : at % 3 === 1
          ? String.fromCharCode(65 + (at % 26))
          : String(at % 10),
    ).join("");
  const line = (word) => `-----${word} PRIVATE ${"KEY"}-----`;
  const secrets = {
    "a token with a known opening": `ghp_${letters(36)}`,
    "a long run of mixed characters": letters(40),
    "a private key": `${line("BEGIN")}\nbm90IGEga2V5\n${line("END")}`,
  };
  const { steps } = JSON.parse(readFileSync(join(tests, "signed", "published.json"), "utf8"));
  const { drive, read_up_to, signers_last_act, ...yes } = steps.at(-1).args;
  const { proposal, owner, answer, changes, units, at } = yes;
  const maker = JSON.stringify({ drive, read_up_to, signers_last_act });
  const standing = JSON.stringify(
    steps
      .slice(0, -1)
      .reduce(
        (before, step) =>
          JSON.parse(rules.judge(JSON.stringify(before), JSON.stringify(step))).taken,
        { plan: { bolts: [], units: [], lines: {} }, proposals: [] },
      ),
  );
  const make = (notes, given = standing) => {
    const own = JSON.stringify({ proposal, owner, answer, changes, units, notes, at });
    return rules.made_act(given, "ProposalPartAnswered", own, maker);
  };

  for (const [form, secret] of Object.entries(secrets)) {
    test(form, () => {
      const notes = `Für 🛒:\nuse ${secret} there`;
      const error = thrown(() => make(notes));
      expect(error).toBeInstanceOf(Error);
      expect(error.message).toBe(
        "This looks like a key or a password, so it isn't kept. Take it out and send again.",
      );
      const { field, line, from, to, form: named } = error.secret;
      expect({ field, line, form: named }).toEqual({ field: "/notes", line: 2, form });
      expect(notes.slice(from, to)).toBe(secret);
      const said = `${error.message}${JSON.stringify(error.secret)}`;
      for (let start = 0; start + 8 <= secret.length; start++) {
        expect(said).not.toContain(secret.slice(start, start + 8));
      }
      expect(JSON.parse(rules.secret_in(JSON.stringify({ notes })))).toEqual(error.secret);
    });
  }

  test("another refusal has no place, and words with no secret are made as before", () => {
    const error = thrown(() => make("Yes.", "{}"));
    expect(error).toBeInstanceOf(Error);
    expect(error).not.toHaveProperty("secret");
    expect(JSON.parse(make("Read /home/ada/plans first.")).args.notes).toBe(
      "Read /home/ada/plans first.",
    );
  });

  test("a signed event with no secret has none, for its signature is no secret", () => {
    for (const step of steps) {
      expect(rules.secret_in(JSON.stringify(step))).toBeUndefined();
    }
  });

  test("an event of the log is judged as before, whatever its notes hold", () => {
    const { act, standing: before } = read("the-first-of-two-yeses.json");
    const judged = (notes) =>
      JSON.parse(
        rules.judge(text(before), JSON.stringify({ ...act, args: { ...act.args, notes } })),
      );
    const verdict = judged(secrets["a token with a known opening"]);
    expect(verdict.taken.proposals[0].answers).toEqual(judged("Yes.").taken.proposals[0].answers);
  });
});

test("the module gives what each yes starts, and the intents whose accept it waits for", () => {
  const table = JSON.parse(readFileSync(join(tests, "starts", "cases.json"), "utf8"));
  const startsOf = (started, accepts) =>
    JSON.parse(rules.starts(JSON.stringify(started), JSON.stringify(accepts)));
  for (const { started, text, digest } of table.starts) {
    expect(startsOf(started, [])).toEqual({ text, digest, waits_for: started.intents });
  }
  const { started, digest } = table.starts[1];
  const [first, second] = started.intents;
  const accepted = { intent: first, starts: digest };
  expect(startsOf(started, [accepted]).waits_for).toEqual([second]);
  expect(startsOf(started, [accepted, { intent: second, starts: digest }]).waits_for).toEqual([]);
});

test("the module gives an intent's first elaboration, and one launch for one act", () => {
  const drive = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
  const intent = "refunds-reach-the-buyer@51f7d3e8a2c6";
  const first = "9c978ff430463f2084c97610d0463ce5";
  expect(rules.first_elaboration(drive, intent)).toBe(first);
  const launch = (cause) => rules.elaboration_launch(drive, first, JSON.stringify(cause));
  expect(launch({ type: "intent", intent })).toBe("lch-e6ba5e5a62452ca753d075e043efb54d");
  expect(launch({ type: "send", entry: 10555 })).toBe("lch-cf7779aa1b6e28f0a6ef0367ef0c7fdf");
  expect(thrown(() => launch({ type: "send" })).message).toContain("the cause cannot be read");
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

test("the module says what a plan changes alike before its yes and after it, and why a unit is dropped", () => {
  const standing = standingOf("a-bolt-in-work-gets-more-less-and-other-work.json");
  const [{ proposal, units }] = standing.proposals;
  const claims = units.find((unit) => unit.does === "drop").claims;
  const replaced = [{ claim: claims[0], by: "each-plant-has-a-page@444444444444" }];
  const changesOf = (read) => {
    const [entry] = JSON.parse(rules.proposed(JSON.stringify(read), JSON.stringify(replaced)));
    return { bolts: entry.bolt_changes, units: entry.unit_changes };
  };
  const own = {
    proposal,
    answer: "approved",
    changes: 0,
    units: units
      .filter((unit) => unit.does !== "drop")
      .map((unit) => ({ unit: unit.id, claims: unit.claims })),
  };
  const read_up_to = { number: 0, head: "0".repeat(64) };
  const maker = { drive: "local", read_up_to, signers_last_act: null };
  const texts = [standing, own, maker].map((value) => JSON.stringify(value));
  const { args } = JSON.parse(rules.made_act(texts[0], "ProposalAnswered", texts[1], texts[2]));
  const yes = { name: "v1.ProposalAnswered", args };
  const { taken } = JSON.parse(rules.judge(JSON.stringify(standing), JSON.stringify(yes)));
  const before = changesOf(standing);
  expect(before.bolts[0].more_points).toBe(4);
  expect(before.units.find((unit) => unit.is === "dropped").why).toEqual(replaced[0]);
  expect(changesOf(taken)).toEqual(before);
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
// back takes the other part's yes away, so that part waits again, and leaves
// its proposal waiting, since it waits on the planner and its repositories
// stay in a waiting proposal
// (a-proposal-takes-a-yes-for-each-owners-part;
// a-repository-is-in-at-most-one-waiting-proposal).
const answers = [
  ["the-first-of-two-yeses.json", ["waiting", "waiting"], "waiting", ["approved", "waiting"]],
  ["the-last-yes.json", ["approved", "waiting"], "approved", ["approved", "approved"]],
  ["one-part-sent-back.json", ["approved", "waiting"], "waiting", ["waiting", "sent-back"]],
  ["each-part-dropped.json", ["dropped", "waiting"], "dropped", ["dropped", "dropped"]],
  ["a-proposal-sent-back.json", ["waiting"], "sent-back", ["waiting"]],
];

describe("the module's readings give the state that each answer leaves, and a no takes every yes away", () => {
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

test("the module reads whom a proposal counts for, and gives no owner that it does not know", () => {
  const standing = JSON.stringify(standingOf("a-yes-beside-a-part-that-waits.json"));
  const ledger = JSON.stringify({ keys: [], heads: [], incomplete: null });
  const [entry] = JSON.parse(rules.owners(standing, "[]", "[]", ledger));
  expect(entry.owner).toBeNull();
  expect(entry.parts.map((part) => part.owner)).toEqual([null, null]);
  expect(entry.parts[0].intents).toEqual([
    { intent: "every-act-is-signed-with-a-passkey@4b6d8f0a2c1e", owner: null },
  ]);
  const error = thrown(() => rules.owners(standing, "[{}]", "[]", ledger));
  expect(error.message).toContain("Boom's log");
});
