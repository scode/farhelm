### What this was about

You could keep writing in a chat after confirming Replace, only to lose access to the new draft when the old session
disappeared. You chose to keep the prompt box visible and read-only from confirmation, including while Farhelm asks
about YOLO.

### Things you should know

- You can select and copy the draft. If you were browsing earlier prompts, Farhelm brings back the draft you set aside.
  You can work in other sessions. Switching back keeps the lock.
- You chose to keep editing off after a host timeout because Replace can still succeed. The note changes after 20
  seconds. The lock follows the pending result until it settles, another operation takes its place or the session
  resets.
- Cancel beside the prompt box closes the same YOLO question as Cancel on the session row, header or card. While the
  host saves a permanent answer, both buttons wait. If new recovery text appears during that write, Farhelm keeps the
  saved setting, skips Replace and tells you both things.
- Attachments stay visible and can't be removed while the prompt box is read-only. You can't type, paste, attach files
  or send. Up and Down skip history. Copy still works with Cmd+C on Mac or Ctrl+C on Linux. With no selection, Ctrl+C
  leaves draft text alone. In an empty box it can still stop the turn unless a blocking form is waiting. Escape on
  Cancel cancels the question unless the host is saving the answer.
- Replace stops dictation and keeps recorded speech locally. An upload already in progress can finish, but it won't send
  the message for you.

### Open questions and possible follow-ups

Making the editor read-only clears Undo, even if Replace fails or you cancel. The draft and prompt history survive. I
kept the editor's existing behavior because preserving Undo would require a separate change to how the shared editor
locks.

Escape can leave keyboard help visible on the original row or header answer while the host saves a setting. This
predates the new chat control. I left the original handler alone because it also serves unrelated questions inside
dialogs.

The next docs refresh should cover Cancel, the timeout, and the temporary changes to shortcuts, attachment removal and
voice submission. The plan excludes guide edits.

### PRs

- [#7253](https://github.com/scode/farhelm/pull/7253/changes) Protect the draft during plain, launcher and bulk Replace,
  including after timeout.
- [#7258](https://github.com/scode/farhelm/pull/7258/changes) Let you cancel from the chat and check for new recovery
  text before acting on a YOLO answer.

### Checks run, reused and skipped

All 4,129 selected tests passed after the wording changes on `ebb7bf1a`, the same tree as `b46b648e`
(`18bfec7f-457c-45ec-b496-c4518c369ec3`). Linux GUI tests covered the prompt, session actions, launcher, voice and
recovery. The preliminary selection passed 1,649 tests (`7131e7cb-3765-48af-83f3-22adb0ebc619`). The first PR passed
4,118 (`ff6ac73b-d5d7-4435-86d3-a7ad5b96b48a`) and all 64 focused tests after the paste correction
(`07c8a0bf-8851-4482-8d9c-b53f0e3df3b7`).

The stack passed 4,128 tests on `246d34ef` (`2128067c-be53-4741-a424-2116a874927e`). I reused that run outside the
changes to recovery, Cancel tests and voice help. All 511 related tests passed on `8a061bab`
(`58ffcef8-2313-4dbf-82f0-0e41be580204`). After moving Cancel into the shared question, all 4,128 passed again on
`158b2c69` (`686afe4b-bc29-43b2-b616-8a73013c0140`). I reused that run outside the subsequent changes to Escape on
Cancel. All 249 focused tests passed on `d62e273c` and again with the keyboard help check on `8d85e0b4`
(`994dc133-ff9f-4736-ba87-9528e785b815`, `7b8e0a01-9868-4e0b-95e4-00a8eb0f4cf1`).

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'direct_agent, voice, and session_list replace lock tests' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-gui --lib -E 'test(/yolo|^prompt|^session_list::lifecycle_tests::/)'`

The eight Linux screenshot jobs passed on `56192d74` (`288e56f7-8640-4349-8dda-cdea039db4a7`). I reused those results
because the scenes don't show the new chat-side Cancel and the original buttons keep their appearance.

`env FARHELM_GOLDENS_DIR=<references> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16`

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'direct_agent, voice, and session_list replace lock tests' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^voice::/) | test(/^session_list::/) | test(/^session_pane::/) | test(/^components::tests::text_input/) | test(/^session_list::bulk_start_tests::/) | test(/^launcher::/) | test(/^drafts::/) | test(/^prompt::/)'`

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'direct_agent, voice, and session_list replace lock tests' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-gui --lib -E 'test(/yolo|recovery|replace|unfinished|^voice::|^drafts::/)'`

Formatting, whitespace, instructions, test delays, TODO, changelog and spec checks passed. I checked only the appended
archive entries because older entries already differ from the formatter. Workspace Clippy with warnings denied stopped
on the existing size difference between variants of `DirectAgentOutput` in the protocol crate. GUI Clippy passed with
three warnings in unchanged files. I skipped installers, live agents and unrelated runtime suites because this work
changes the GUI only.

### Review gate

Independent Opus reviews caught a paste notice that disappeared on a quick failure and a message counted twice when it
moved between recovery sources. Both are fixed and tested. The full spec review and follow-up reviews caught differences
between the two Cancel controls and clarified the keyboard shortcuts and the check after a host save. A final focused
review verified the fixes. The wording review led to eight changes, including clarifying that Replace may still finish
after a host timeout and identifying the destination of a saved recording. I verified those edits locally and reran the
GUI selection.
