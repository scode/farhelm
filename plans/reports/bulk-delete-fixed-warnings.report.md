## What this was about

With 25 sessions marked, the only running session or the only sandbox could be off screen. Pressing Enter could confirm
Delete without ever seeing what would be lost. Bulk Delete and Stop now keep a warning above the scrolling list. As
requested, the rows stay in sidebar order and keep their individual details.

## Things you should know

- Bulk Delete starts on Cancel if any listed session belongs to a sandbox or container, even a connected one. That
  includes Delete from the marked bar with just one mark and the combined menu for multiple marked rows. Right-clicking
  the only marked row still opens its own menu. Deleting one connected session there starts on Delete. Ordinary bulk
  Delete and bulk Stop still start on the confirming button.
- The warning says which checkouts skip Trash. It distinguishes deleting the last session, which removes the sandbox or
  container and all its files, from deleting a whole sandbox or container with every session in it. Deletion scope and
  the conditions for skipping confirmation are unchanged.
- The running count includes sessions with unknown status and failed agent sessions that may still be running. A
  separate count tells you how many sessions have terminal tabs that will close. An ended session with open tabs counts
  only towards the latter.
- Warnings update or disappear as the list changes. Screen readers encounter them before the rows. In very short windows
  the whole dialog scrolls so you can still reach everything.

## Open questions and possible follow-ups

None.

## PRs

- [#6758](https://github.com/scode/farhelm/pull/6758/changes) lets centered dialogs keep warnings above a scrolling
  list.
- [#6762](https://github.com/scode/farhelm/pull/6762/changes) adds the warnings and sets initial focus for bulk Delete.

## Checks run, reused and skipped

Linux runs through the test recorder had no runtime skips.

- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/prompt_tests::|components::tests::dialog::/)'` passed 76
  tests at fcf36b0d (69478a7c-ff0f-4c21-876e-2bff04f92b85). Adding `session_list::` to the filter passed 968 at 11f57031
  (a1667b18-408f-4153-8728-0e3abb1fee3e). This covers scrolling, screen reader order, focus and live updates.
- The same command with `-E 'test(/session_list::bulk_tests::/)'` passed 85 at 95e01075
  (2f0472fb-b763-4d70-8c79-8649af12498a) and again on the same tree as ac8176ed (bd66d4c9, run
  c31f2619-da71-4df4-95c0-6e727f35a386). I reused the broader run for the rest. Only warning text, test assertions,
  comments and spec files changed after that run.
- `python3 scripts/check-gui-goldens.py --scene '*prompt*' --scene 'session-list*' --scene '*dialog*'` matched at
  95e01075 (a02c43b4-721d-451e-835f-c5d67082330f). No existing scene draws the bulk dialog itself, so the final wording
  cannot affect those images. The GUI tests exercise the layout directly. No catalog update was needed.
- GUI Clippy on all targets with warnings denied passed at 2c760bc5. Reused because the Rust edits since then only
  changed comments and string contents. Rustfmt, dprint, changelog format and the test delay check passed. The
  instruction and spec checks passed with 11 and 379 existing warnings respectively. Skipped unrelated suites because
  the change is confined to desktop confirmations.

## Review gate

Opus high reviewed each PR. I clarified the dialog documentation and last-session warning, restored the ordinary Enter
example and strengthened the test for a session shown as waiting despite unknown status.

Both PRs had spec reviews followed by local corrections to clarify Escape, the single-row menu and comments. The
whole-stack review found two modules missing a reference to the rule about wording that also fits shell sessions. An
independent review verified the correction. The final Antigravity review (Gemini 4 Neon high) flagged “Full deletion”
and a repeated opening sentence. I rewrote the whole-resource warning to name what will be deleted and verified the
wording and its test locally against the reviewed requirements.

### Landing

#### What else landed

Three plans landed together in this round, this one last. The others are `claude-settings-flag-clash` (a user's own
Claude settings in a custom command, #6761 and #6764); `question-box-scroll-cursor` (keeping the typing line in view,
#6765).

Since this plan was started, main had gained the rest of round 605 (#6721 to #6723, #6729 to #6733 and #6742), all of
round 606 (#6745 to #6750), the product council's opinions (#6755) and a change to its principles (#6760), and changes
to TODOs, plans, rules' texts and the planning tools (#6751, #6756, #6757 and #6759). One plan of round 606,
`failed-agent-delete-replace-words` (#6746), changed what Delete and Replace say about a failed agent when you act on
one session. The bulk warnings agree with it: a failed agent that may still be running is counted as such, and for the
others the warning claims nothing. The only conflicts were in TODO.md, where each plan removes its own entry, and in the
list of your decisions (`spec-lore/HISTORY.md`), where I kept both sides.

#### The landing's review

Two reviewers checked this plan against the written rules and read its code and tests for bugs. One more read all three
plans against each other and against what main gained. They found nothing wrong and nothing that needs a decision from
you.

I corrected one comment in a test, about when the warning on a failed agent goes away. #6746 had made it slightly wrong.
It changes no code, so nobody reviewed it again. One optional suggestion is left out: no test checks the exact sentence
for deleting a whole sandbox. The same sentence for a container is checked, and both come from the same few lines of
code.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The commits it names have new ids.
- The PRs are no longer drafts.

#### Leftovers

None.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit a4fae664. Merging gives
the commits new ids. The slow runs are from 9a298550, which differs from it in two texts only: a comment in a test and a
note for the docs refresh. So I did not repeat them. While they ran, main also gained a change to how the script for the
CentOS install tests builds its binary (#6768). None of these plans touches that script or its description, so I ran
nothing again.

On the test worker (Linux on arm64), on 9a298550:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6344 passed, 19 are ignored by
  design (run 08e8de48-8c23-493e-9f8f-5a797db51742).
- The workspace's lints, `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`; passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 198e6f4c-ae89-43f8-bd19-e57e23b8101d). Every
  step of the second passed (run d31ee01c-3d74-4df3-99e3-9fdc1a318aef).

On two rented cloud machines (Linux on x86_64), on 9a298550:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7692 passed, 180 are
  ignored by design (run 14d933b2-dcdc-413a-9e3d-4ab2fa3a4b7a). One of those that passed checked nothing, because it
  needs zsh and the machine had none.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  1792a81b-015b-429b-9717-35eff33bcd85). None of them shows the bulk question or the new hint about Claude's settings.
  The unit tests check those.

On the development machine:

- On 9a298550: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run 3c214b86-ab33-4899-95d4-8a4dc0c06331). `python3 -B scripts/check-gui-lints.py` and
  `python3 scripts/check-crate-layering.py` passed.
- On a4fae664, these passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's five commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter, and
  `dprint check` (Markdown formatting) on the changed files.

Reused: the check with a real Claude, from the planning of `claude-settings-flag-clash`, that it uses only the last
`--settings` in either order. Nothing here changes what Claude does.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
