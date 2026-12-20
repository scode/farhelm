### What this was about

When a host went offline, the open session disabled Stop but the row menu still offered it. Both controls now explain
that the session needs to reconnect. As requested, this applies to Stop and Stop and suspend alike.

### Things you should know

The header, menus and recovery cards now use the same rules for the ten session and launch actions they share. If the
host changes between drawing a control and clicking it, Farhelm checks again before acting. It won't turn a click into a
different command. A confirmation already on screen can still explain why the operation can't proceed.

Suspend and Delete keep their separate ways to reach the provider. Going offline adds no restriction to Restart,
Replace, Rename or bulk Stop. Rename and the read status dot now respect pending work on that session. The dot stays
visible while busy and screen readers hear the status without an invitation to toggle it.

### Open questions and possible follow-ups

No decision needed. The Tensorlake sandbox guide still describes Stop and suspend as an option in a Stop confirmation.
Session sandboxes already offer Stop and suspend directly. Leave that older discrepancy for the docs refresh because
regular code plans exclude website docs. Grouped actions on disposable environments have their own plan.

### PRs

- [#5814](https://github.com/scode/farhelm/pull/5814/changes) keeps session actions consistent across controls.

### Checks run, reused and skipped

On f992f129, all 908 GUI session list and pane tests passed, including a disconnect before redraw
(6dffb4f3-f635-460e-9261-adc9b8a9da46). The full Linux GUI screenshot comparison passed against unchanged references
(c5ae8665-f419-46bf-a902-b0c9bbcb1780). Both checks cover the affected controls. An earlier test expected Stop to stay
clickable offline (e6e8caa3-99e4-4792-badb-2252855f86e6). The corrected case passed alone and in both suites. An earlier
screenshot run lost Resume in both themes (62775000-1e35-41a5-a30a-0ae6c27d3984). The scene now supplies the suspended
session and waits for an enabled Resume before capture. The focused comparison also passed.

Recorded Linux commands, with local paths omitted

- `cargo nextest run -p farhelm-gui --lib -E 'test(/^session_(list|pane)::/)'` for the session suites above. The first
  full pass after correcting the expectation was 0b9cec16-469a-4620-9c58-edd7e50e70f4. The isolated pass used
  `-E 'test(=session_pane::card_tests::the_cards_question_goes_when_its_host_drops_away)'`
  (241bfa9b-15c1-45f5-af23-fd600a1b564b).
- `python3 scripts/check-gui-goldens.py` for both full comparisons. Adding `--scene session-environment-unavailable`
  isolated the repaired scene before and after the readiness check (b80a1bc0-4fe9-4841-b388-7a5f1fc46b9d and
  4627207a-ffa0-4a1b-b466-02169dc5d5a7).

GUI Clippy with warnings denied, Rust formatting, diff whitespace, changelog format, agent instructions, test sleep and
spec checks passed. The spec checker reported existing warnings and the review size warning. No earlier passes were
needed for final coverage. Skipped unrelated workspace, provisioning and release suites because the changes are confined
to the GUI, its tests and written contracts.

### Review gate

Opus 5.5 high reviewed the change. The fixes include accessible busy status, full hover explanations and a test that
clicks the old Stop control after a disconnect. Both spec reviewers checked the whole plan. Fresh delta reviews verified
the clarified rules, screenshot fixture and capture readiness through f992f129. Gemini 4 Neon high reviewed the UI
wording. The offline message now asks the user to wait for reconnection, and Resume describes starting a stopped
environment without implying that startup has already begun.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained only queue bookkeeping: this plan's own queue
line and delivered report, and another executor's claim on the disposable-visibility-and-vocab plan. None of it changed
code, specs or tests, so nothing could interact with this plan, and the separate cross-plan review had nothing to
examine and did not run. The rebase applied cleanly and left the plan's changes exactly as delivered.

#### The landing's spec review

It was skipped, as the landing rules allow when all four of these hold: (1) the executor's spec review of the whole plan
was complete and its last delta review, at the delivered revision, was clean; (2) this was the only plan in the round;
(3) main gained only queue bookkeeping since the stack's base; (4) the rebase changed nothing in the plan's diff.

#### Fixes the landing made

- **Line wrapping in three spec files.** The formatter check found that summary lines the plan edited in the sandbox
  sessions, session status row and session list specs were wrapped at the wrong place. The landing rewrapped them in
  #5814. Because the fix only moved line breaks and changed no wording, the review rules let the landing accept it
  without another spec review; the spec checker still reported no errors afterwards.

#### Checks

Checks run now, on the stack rebased onto the latest main with the landing's wrapping fix. These passed:

- `python3 -B scripts/spec-for check` (0 errors)
- `cargo fmt --all -- --check`
- `dprint check` on the nine added or changed Markdown files (it failed on three spec files before the wrapping fix)
- `python3 releasing/check-changelog.py format`
- `python3 -B scripts/todo-picker.py check`
- `python3 scripts/check-agents-md.py` (no errors; its one warning is about an archived triage record this plan does not
  touch)
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `git diff --check` on the stack's changes

After the merge, the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: the executor's runs at `f992f129`, listed in the report above: all 908 session list and session pane tests
(`6dffb4f3-f635-460e-9261-adc9b8a9da46`), the full Linux GUI screenshot comparison
(`c5ae8665-f419-46bf-a902-b0c9bbcb1780`), and GUI `cargo clippy` with warnings denied (not run through the recorder).
They still apply: the rebase left the plan's changes exactly as delivered, the landing's fix only rewrapped lines in
spec files, and main gained no code since the stack's base.

Skipped: wider suites, since the change is confined to the desktop app's session controls and main gained no code; and
on-demand CI, which landing does not require.
