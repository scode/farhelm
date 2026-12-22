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
