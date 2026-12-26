### What this was about

A frozen shell tab could keep an ended session or failed chat from being deleted or replaced, even after the user agreed
to close all tabs. Closing just the frozen tab could also fail, leaving the user to delete a session they wanted to
keep. The maintainer chose to let Farhelm end a frozen tab when it can verify which process belongs to it, including
after a supervisor restart.

### Things you should know

Close leaves the agent and other tabs running. Stop can close frozen tabs when the user agreed to stop the session with
tabs open. If the user saw no tabs, Stop refuses before stopping the agent when a shell may still run. Delete and
Replace apply the same tab checks to ended sessions and to the particular failed chat the user saw. A warning about
other tabs doesn't cover a shell that disappeared from the list and may still be running. Farhelm checks before it
starts teardown, even when that shell has started answering again.

Farhelm still refuses when it can't verify the target. A damaged record can still prevent deletion. On Linux a tab whose
process group is uncertain can also require a working systemd user manager. A failed first cleanup of a live shell
leaves the next Close to the user. Once Farhelm knows the shell exited, it hides the tab and retries cleanup. A new live
answer restores the tab and wakes the supervisor to reconnect. Pending retries last only until the supervisor restarts.

### Open questions and possible follow-ups

No decision needed. A way to force deletion despite damaged records and broader changes to tab numbering and recovery
advice have separate plans. Outside systemd scopes, a job that detaches from its shell, drops its identifying markers
and ignores hangup can survive. The plan keeps the existing process cleanup limits because Farhelm cannot safely
attribute such a job to the tab.

### The PRs

- [#6851](https://github.com/scode/farhelm/pull/6851/changes) lets a confirmed Delete or Replace end verified frozen
  tabs.
- [#6867](https://github.com/scode/farhelm/pull/6867/changes) lets Close and Stop end them and protects retries against
  a different terminal taking over.

### Checks run, reused and skipped

- All 185 selected Linux tests passed on the final tree c6518ef7 (13d031f3-2dc9-490c-ba39-29f5d3b43f8e), with no runtime
  skips. The supervisor and end-to-end tests covered real frozen hosts, restarts, failed chats, jobs that ignore hangup,
  scope checks, hidden shells, replacement terminals and automatic recovery. An early failed-chat test omitted the
  agent's launch record (a041061d-fa3c-42ea-8d48-a7a60255b01a). It passed in isolation after the fixture was corrected
  (f8b2d38f-ce52-4735-ad2d-d165cbb904c5) and in the final run. An earlier test build also caught a moved path in a new
  fixture (c5ae55a9-3b29-4e96-8c48-a471fffe6963), fixed before rerunning. The recorder ran
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E '<tab, host, reconnect and teardown selection>'`
  with four slots and no retries.
- Clippy on both affected packages, Rust and Markdown formatting, changelog, instructions, spec and test-delay checks
  passed. The manifest, instruction and spec checks still report warnings. No new undeclared product rule appeared.
- Reused the Markdown and instruction checks from 25049947 after the last wording edits because only Rust strings, their
  formatting and test assertions changed. Skipped unrelated suites and GUI snapshots because the changes concern
  supervisor behavior and refusal text. The worker ran Linux, so macOS process handling was not exercised directly.

### Review gate

Opus reviewed each PR at high effort. The fixes included checking the process before cleanup and restoring hidden live
tabs. Independent spec reviews of both PRs and the whole stack found consent and retry gaps. The fixes were verified by
fresh delta reviews through ef3c1e01. Gemini 4 Neon at high effort reviewed the stack's wording. All 12 findings were
addressed, including clearer verification failures and advice after a systemd timeout. The wording changes were verified
locally and in the final test run.
