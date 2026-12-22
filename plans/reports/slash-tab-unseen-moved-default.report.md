## What this was about

In an Antigravity (ACP) session, typing `/` in Farhelm's own prompt box opens a menu of commands, with one row
highlighted by default. Enter runs the highlighted row. Tab only completes it, writing the command's name into the
prompt box.

Enter already protects you when that default is not what your screen shows. If the agent changes its list of commands
just before you press the key, so that a different row is now the default, Enter refuses, keeps your draft and attached
files, and asks you to choose again. If you scrolled the default row out of view, Enter scrolls it back instead of
running it.

Tab had neither protection. It completed the row you could not see, and Farhelm then treated that as your own choice, so
an Enter pressed right after Tab ran it. That could send a command you never saw, with your attached files, or run
`/clear`, which starts a new conversation and discards prompts still waiting to be sent, after you had scrolled it away.
It worked even when Enter alone had just refused the same row. A code review found this by reading the code.

At triage you chose to fix all five gaps found in this menu's protections. This plan is the one about Tab.

Tab now follows the same rule as Enter. For a default row that changed before your screen updated, it completes nothing,
keeps your draft and files, and asks you to choose again. For a default row scrolled out of view, it scrolls the row
back and completes nothing. Once your screen shows the row highlighted, both keys work as usual.

## Things you should know

- A row you picked yourself with the arrow keys still works when scrolled out of view, with Tab as with Enter. That is
  unchanged, and Tab now has a test for it.
- When Tab declines, the cursor stays in the prompt box. Shift+Tab still moves to the conversation, as before.
- The spec rule for this menu (R-51AQN) now says that Tab is held to the same check as Enter, as the plan listed. It
  also now says outright that Tab completes a row you picked with the arrows even out of view, which it already did.
- As the plan settled, this gets no highlight in the release notes. The change extends the unreleased changelog entry
  for the matching Enter fix, because a reader of that entry would otherwise think Tab was still unprotected.

## Open questions and possible follow-ups

None new from this plan. One known gap remains. If the agent changes the default and then changes it back just as a key
is refused, the "choose again" message can end too early. Enter or Tab then acts on the original command, and Enter can
send it with your attached files, while the screen still shows the other one. It was left out because it is a separate
one of the five fixes you chose, with its own queued plan (`slash-moved-default-pre-refusal-frame`), which was waiting
for this one. Enter and Tab now share one check, so that fix can cover both keys.

## The PRs

- [#5960](https://github.com/scode/farhelm/pull/5960/changes): holds Tab to the default row the screen shows, adds three
  tests, updates the rule, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-gui --lib`, filtered to the tests of the agent conversation view: 518 of 518
  passed (run `60b3b335-b3ec-46f9-b1cd-d004bed3249d`). Only the rule's wording and the PR's number in the triage record
  changed after it.
- The same command, filtered to the three new tests, with Tab's new check switched off on purpose. The two tests about
  an unseen default failed, as they should, and the one about an arrow-key pick passed, as it should (run
  `1a49975e-3c9d-445c-81bb-75f247c8bf7d`).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed. `dprint check` passed on the Markdown files this change edits, except the
  archive of triage decisions, which it was not run on: older entries there do not match the formatter and must not be
  rewritten, and this change only adds one at the end.

Reused: nothing.

Skipped:

- The wider test suites and the stored pictures of the app, because the change affects only what Tab does in this menu,
  not how anything is drawn.
- Nobody tried it by hand in the running app, because the main case needs an agent that changes its commands in the
  instant before a key press.
- Nothing was built or run on a Mac, because this change has no Mac-only code.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bugs. Its three optional suggestions were all taken:
  the test for Tab on an arrow-key pick, clearer changelog wording, and code comments that still named only Enter.
- The spec-compliance review covered the whole change: reviewed, then corrected locally. Its one finding was that the
  rule did not say Tab completes a row picked with the arrows when it is out of view. The sentence was added. No
  behavior changed, so the review was not repeated.
- The user-facing text review was skipped, because no wording in the app changed.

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

The plan about the menu's pick after a click (#5957), which landed just before this one, changes the same menu and the
same rule. The two agree: closing the menu with a click also ends the "choose again" state that this plan uses. The only
conflict was in the history file, where I kept both entries.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how the ten plans and the
recent changes on main work together. Both found nothing to fix here.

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
