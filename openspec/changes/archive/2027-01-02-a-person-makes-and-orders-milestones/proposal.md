# Proposal

## Why

`rollway milestones` shows a drive's milestones, and names `rollway milestone make <file>` to a person who has none. That command does not exist, so nobody can make a milestone, and the order of a drive's work stays in a member's head.

## What Changes

- `rollway milestone make <file>` reads a TOML file, makes one milestone or several, and puts each in its place. The same file can also change, move and drop milestones that stand. One touch of the member's key signs the whole file.
- `rollway milestone describe <milestone>` changes a name, a sentence or the targets. `move` changes its place, and `drop` drops it. Each does by its arguments what one entry of the file does.
- `rollway milestone end <milestone> [<words>]` ends a target in words, by the signed word of the member that it names.
- A target names an accepted claim and `on = "<component>/<place>"`. Rollway asks Boom which version is accepted, and timber whether the place is a channel or an installation and of which repository.
- Before the touch the terminal shows in plain words each change that the key signs, and after it the milestones that stand.
- Each refusal comes before the touch.
- In an agent's session each of the five is refused, and says that a person runs it.

## Capabilities

### New Capabilities

- `milestone-changes`: how a person makes, changes, orders and drops a drive's milestones and ends a target in words, from a file or by arguments, with one signature.

### Modified Capabilities

None. The acts and their refusals stand in `plan-rules`, and `milestone-commands` goes on saying what the list shows.

## Rules that the work keeps

- `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`: the file has the form that the rule draws, a target names a claim's accepted version and its place, and several changes take one touch. No unit, no bolt and no file of a repository holds a milestone.
- `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`: no command marks a target of a claim as met, and none writes that a milestone was reached.
- `a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`: `end` takes only the signed word of that member, once.
- `a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key@7592baf65466`, `rollway-signs-with-the-key-that-timber-names@d5f190da9546` and `who-signed-is-read-from-the-key@b2256fbe7d64`: the signature is made and checked as an approval's is, by the same code, and the ledger says who signed.
- `what-a-member-signed-is-handed-on-whole@f326c3935538`: what the key signs is what the store takes, and the page before the touch is drawn from it.
- `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44` and `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`: the store is shut while Boom, timber and the key are asked.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: `rollway-rules` decides what the file asks for, from facts that the command gives it.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`: each test runs the whole command in its own process, on fakes.
- `timber-answers-what-runs-where-and-rollways-rules-take-the-answer@81accb293a2e`: timber names the places, and Rollway reads no policy file and no store of timber's.
- `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`: the file is no settings file, and is held to the same: an unknown key is refused by file, table and key.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: one table holds what the file's reader answers and another what Rollway reads in timber's answer about a policy, each with a case for each kind of refusal and a snapshot for each case, and one property test holds that what is signed was shown.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: a secret in the file is refused by its field and never repeated.

## What this leaves out

| Part | What stays meanwhile | Who holds it |
|---|---|---|
| A milestone's page (`a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`, point 5) | A member uses the terminal | Planned in boomdrive-cloud |
| The line of a proposal for a milestone (the same point, and `a-proposal-offers-each-claim-it-plans-a-place-in-a-milestone@05a43833bcde`) | A member puts the claims into a milestone by `rollway milestone` | The unit `a-proposal-says-which-milestone-it-serves` of Rollway. Its card on the page is planned in boomdrive-cloud |
| An agent's own proposal of a change of the milestones (the same point) | An agent is told that a person makes the change | The unit `an-agent-proposes-a-change-of-the-milestones` of Rollway, which waits for a later form of the records |
| How a milestone orders the work that starts (`a-bolt-stands-in-the-order-of-the-first-milestone-it-serves@67d855ca929e`) | Work starts in the order that the plan has now | The unit `a-bolts-first-milestone-orders-its-launches` of Rollway |
| The ask for work of a target that has none, once it is set (`a-target-with-no-work-asks-for-it-once@f0ac15ba6be9`) | `rollway milestones` says that no work is planned, and a member runs `rollway ask` | The unit `a-target-with-no-work-asks-for-it-once`, as the archived change `rollway-shows-each-milestone` names it |
| A member shown by name and alias (`a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153`) | A member shows by id, as in `rollway milestones` | The unit `a-waiting-bolts-owner-shows-by-name` of Rollway |

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks for a planned piece of work for each part before the change lands. Each is planned as the table says.

## Impact

- `crates/rules`: one new module, `changing`. No act, no refusal of an act, no event, no hash and no answer of the WebAssembly module changes.
- `crates/rollway-command`: the command `milestone` with its five parts, the reader of the file, one more question to timber and one to Boom.
- `README.md` and the skill `using-rollway`: the new commands, and that an agent runs none of them.
- No new dependency and no moved pin.
