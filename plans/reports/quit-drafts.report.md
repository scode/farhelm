### What this was about

Restart to update promised that sessions keep running. That was true, but the app could discard a message you were
writing or answers to an agent's questions. Closing the main window and Quit did the same. You chose to keep this work
in memory and ask before losing it, including the last copy of a message that failed or might have gone through.

### Things you should know

Quit Farhelm (Cmd+Q), closing the main window and Restart to update ask once if you would lose unfinished input. Cancel
is selected and keeps your work available. Proceeding discards it and quits or restarts. You can see which sessions need
attention, including ones outside the current view. The warning leaves out what you typed. If Farhelm has a first
message but never learned which session it reached, it counts that separately. If a filtered or unavailable listing
hides a session, Farhelm errs on the side of warning when it still holds a first message or queue.

Restart waits for your answer before starting the update helper. Nothing is resent or saved to disk. A crash can still
lose this work. Replace warns about recovery text even with Skip session confirmations on. Open tabs and permanently
lost status still require confirmation independently.

### Open questions and possible follow-ups

On a Mac, use the app menu or Cmd+Q for this protection. Quit from the Dock or the app switcher can still skip it. Those
commands reach the operating system's termination path. Extending the warning there needs a separate way to distinguish
a user request from logout or shutdown, which this plan leaves alone.

### PRs

- [#7028](https://github.com/scode/farhelm/pull/7028/changes) Warn before losing unfinished messages.

### Checks run, reused and skipped

- On Linux, recorded `cargo nextest run --locked -p farhelm-gui --lib -E …` with four slots and no retries. Two baseline
  checks passed. The initial 225 checks passed. After review, 231 of 232 passed
  (`5212788b-0e80-4bf7-a52a-42f4419bfb18`). A test simulated a live question on a session listed as exited. It now
  supplies and verifies a running session. Both targeted checks passed, then all 233 focused tests passed
  (`5ad15552-f29d-47fe-ae0e-7fb14fa79833`), covering quit and restart, stale consent, partial answers, recovery,
  replacement and settings help.
- After the wording review, the first retry ended before test startup, with no recorder ID available. All 233 passed
  again at `9e2e82b5` (`17b36ac7-3fc2-4c80-95e4-dfdbfaa121c9`). Reused this result because only the archive link changed
  afterward.
- The GUI screenshot comparison flagged four intended Settings help changes (`5d7ad6a4-895b-4b19-986c-dbb411b8f6b4`).
  The full screenshot update at `3eb960fb` passed (`7ac500db-0125-41df-90ba-8675c34880d0`). I checked and published the
  four light and dark captures. Reused that render because only the reference list and archive link changed afterward.
- Rustfmt, dprint, diff checks, changelog format, instruction links, specification structure and the test delay checker
  passed. No full workspace run because these changes concern desktop state and consent. The simulated platform covers
  the quit and update callbacks. No native Mac run was available on the Linux worker.

### Review gate

Opus High found gaps around unconfirmed sends, take-backs and drafts left in history. Those now trigger a warning until
the user sends that text and the host accounts for it. The warning also handles ended forms and an empty list after a
message settles. Added coverage for Linux close and Quit from a second window. The Mac limitation above remains. Gemini
4 Neon High suggested eight wording changes. I clarified what users lose and where to copy first messages and removed
repeated warnings in batch replacements.

Spec review deferred to landing (#6855).
