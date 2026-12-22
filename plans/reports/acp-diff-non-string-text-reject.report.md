### What this was about

This is about the sessions Farhelm draws itself, over the agent's own protocol (ACP). Antigravity (ACP) is the only
agent that uses them so far. When it asks permission for an edit, Farhelm shows you the edit's diff and lets you allow
or refuse it. If the agent sent that diff in a malformed way, with the new text missing or either text not being text at
all, Farhelm didn't notice. It showed a missing new text as an empty file, and an unreadable old text as a brand-new
file. You could then allow an edit that wasn't the one on screen.

You had this recorded in triage as a plain code fix, since the rules already say a request that can't be shown whole is
refused. Farhelm now does that here too: it cancels the request, so the agent hears a refusal, and shows a warning that
it couldn't show the details in full.

### Things you should know

- Ordinary edits are unaffected. Emptying a file, creating an empty file and creating a new file without an old text all
  still ask as before, and the test covers each.
- If an agent reports a malformed diff on a running tool and later asks permission for that tool without repeating the
  details, that request is cancelled too.
- The tool's drawer now leaves a malformed diff out instead of showing it with empty text. The drawer doesn't say so,
  the same as for an image or anything else it can't show. The warning comes only with a permission request.
- A request that was already waiting when Farhelm is updated is not rechecked. If an earlier version had stored a
  malformed diff as empty text, you could still allow it, because the stored text looks the same as a real empty one.
- This needs an agent that sends malformed data. I didn't check whether a released Antigravity does, because the fix is
  the same either way.

### Open questions and possible follow-ups

None.

### PRs

- [#5959](https://github.com/scode/farhelm/pull/5959/changes): the fix, its test cases and a changelog entry. It also
  removes the review finding from the queue and archives its triage record.

### Checks

- Run: all 144 tests of the ACP agent driver, passing (recorder run `e255776c-7922-4254-8381-36a44b2e7b66`). Only one
  code comment changed afterwards. The command was `cargo nextest run -p farhelm-supervisor --lib`, filtered to the ACP
  driver. The new cases are in the existing test for requests that can't be shown whole.
- Run: that test with the old behavior put back. It failed as it should, on a diff without its new text (recorder run
  `f47fc319-daed-4ef8-87a3-b4c8642db7a6`).
- Run, all passing: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format` and `scripts/spec-for check`.
- Reused: none.
- Skipped: a real agent, because the case needs malformed data that a real agent can't be made to send on request. Also
  the rest of the supervisor's tests and the desktop app, helm, browser and installer tests, because the change is
  limited to reading an ACP agent's diffs.

### Review gate

- Code review (opus, high): no bugs. It had one small finding, an inaccurate code comment, which is fixed.
- Spec-compliance review: reviewed clean at this revision. Only the PR link in the archived triage record was added
  afterwards.
- User-facing text review: skipped, because no text in the app changed. The warning shown is an existing one.

### Landing

#### What else landed

This plan landed together with nine other small fixes, in this order: interrupted clicks on terminal links
(`terminal-non-left-outside-press-cancel`, #5966), link and file previews that must be on screen first
(`osc8-file-disclosure-presentation-wait`, #5965), the pause before a permission request takes an answer
(`ask-bar-covered-guard`, #5961), the slash menu's pick after a mouse click (`slash-pick-mouse-down-preserve`, #5957),
Tab in the slash menu (`slash-tab-unseen-moved-default`, #5960), hidden carriage returns (`layout-lines-keep-lone-cr`,
#5962), agent commands that share an ID (`acp-duplicate-call-id-isolation`, #5958), malformed diffs
(`acp-diff-non-string-text-reject`, #5959), unreadable command details (`acp-malformed-tool-call-field-parse`, #5963)
and the size of an imported configuration file (`config-bundle-unpack-oom-cap`, #5969). Since the oldest of these
branched, main had also gained tables in agent replies (`direct-agent-reply-tables`, #5922 to #5951) and three fixes to
held clicks and look-alike command names (#5954, #5955, #5956).

The plan about unreadable command details (#5963), which landed right after this one, does the same for the other
details of a command, such as its title or the files it touches. One gap remains after both: if an update's own command
ID is unreadable, Farhelm can't tell which command it is about and ignores it, so a later request can still show that
command's older details. That was so before, is outside both plans, and has its own queued plan, `lost-tool-details`.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how the ten plans and the
recent changes on main work together. Neither found a problem. I added a sentence to the changelog draft saying that the
plan had asked for no release note, so that whoever puts the notes together can decide.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 10eb10f8,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4966 passed in all (runs 758880ac-18b5-4d58-ab99-001f1ce7ca22 and 4b456ea0-1723-4337-8029-8090f27dcd47).
  The 4 other tests in the suite are ignored by design.
- The new test for an opened line that becomes a table's heading row, with its fix taken out on purpose: it fails, as it
  should (run 69d18d2b-5de1-4527-bb56-d991ee7784f2).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, on a boat sandbox, passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fixes, which changed the app's code in one place (how an opened line of a table is
remembered) and otherwise only texts:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2557 passed (run e8a91eec-4e6e-4bfa-92b6-f392003fb2ee). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2337 passed (run
  4c7a5a7c-fc8f-4d0b-92e8-e7c7f0ee8802). The 2 others are ignored by design.
- The desktop app library suite as it was then: 4965 passed (runs 4cd4e951-3d52-46c5-8831-31c2fb4efcc8 and
  f844f191-db68-4208-aa2f-6afe59fa7c3d).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py --scene '*direct*'`, which compares every direct session scene with its
  reference picture: all match (run 756c1fbe-2df5-4618-883a-537e30b5b897).

These were not repeated, because the last code change affects only which lines of a reply stay open, and the desktop
suite covers that.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The end-to-end, installer and provisioning tests, because the changes are inside the desktop app, the part that runs
  directly integrated agents and the reading of a configuration file, and the library suites cover those.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to send malformed data on request.
- On-demand CI. Landing does not require it.
