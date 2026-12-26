### What this was about

Restart/Replace could discard an ended session and its output without asking. Even with no conversation to resume, the
output can still matter. The decision was to ask once before any replacement in the batch.

### Things you should know

The question names the sessions that will resume and the ones that will start fresh and lose the old session and its
output. No part of the batch starts before you confirm. Cancel keeps the marks. A batch of restarts alone still runs
immediately.

Skip session confirmations still bypasses the question unless a replacement would close open terminal tabs or Farhelm
has permanently lost that session’s status. With confirmations on, a session whose agent might still be running stays
out of the replacements. Use its own Replace action instead.

### Open questions and possible follow-ups

None. This keeps the existing checks when the selection changes and the separate question about YOLO.

### PRs

- [#6937](https://github.com/scode/farhelm/pull/6937/changes) asks before replacing marked sessions.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui -E 'test(/session_list::|session_pane::/)'` passed all 1,346
  selected tests with four slots and no retries (e010f003-42f0-49bf-8c11-23e4f9da8f5a). These cover mixed batches,
  cancellation, restarts alone, Skip and both exceptions.
- I reused that run from 2a3aa63c and `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` from a15b236a.
  Only comments and help text in the code and its tests changed in Rust. Spec structure, instructions, test delays,
  formatting and changelog passed with existing spec warnings.
- On the final revision, whitespace and Rust formatting passed. After the wording review I reran
  `cargo nextest run --locked -p farhelm-gui -E 'test(/session_list::(bulk_start_tests|context_menu_tests)::/)'` with
  four slots and no retries. All 86 passed (88119d64-84ca-484d-8041-59801d84e79a). I skipped screenshot comparison
  because no scene opens this question and the drawing code did not change.

### Review gate

Opus High found no blocking issues. I corrected its one finding, a test comment suggesting that the action seldom asks.
Gemini 4 Neon High suggested making clear in the shared help that Replace discards output. I made that change. Spec
review deferred to landing (#6855).
