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
