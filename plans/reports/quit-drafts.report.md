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

### Landing

Only this plan landed in the round. Main gained the delivery report and queue update since the work began. An
independent interaction review and my comparison found no overlapping product changes.

Four reviewers covered the full spec review deferred at delivery. I fixed three cases they found.

- Codex can still refuse a queued message after the host saves it. Until the agent acknowledges it, Quit and Replace now
  warn that the local copy may be lost.
- After Restart, the session list can still show the previous run as ended. Quit protects a new partial answer even
  then. The conversation's own exit or withdrawal clears the form. If the desktop hasn't heard that a background form
  ended, you may see an extra warning.
- If Restart to update can't start after you confirm, the question stays open with an explanation. Cancel returns you to
  your work.

I also corrected which modules the spec checker includes when reviewing these rules and clarified that a new risk of
losing recovery text stops a pending replacement.

Two fresh reviewers checked the corrections and found no remaining violations. I applied Gemini 4 Neon High's wording
suggestion and checked it locally. A failed restart or a withdrawn update now points to the version at the top of the
sidebar for details.

The executor left Quit from the Mac Dock and app switcher outside this change. The warning covers Farhelm's own Quit
command and window close. A system request to terminate the app uses a separate path that also handles unattended
shutdown.

- I ran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/desktop::|direct_agent::|drafts::|session_list::|session_pane::|launcher::|environment_ui::|update_readout::|settings::|quit|replace|restart/)'`
  on Linux. All 4,381 selected tests passed at `3a118820` (run `b49d1a19-13b8-4e34-a1e5-2329063b619e`) and after the
  message and form corrections at `7b989d9e` (run `06caca58-c59d-44b3-8f40-752aba7aad13`).
- With the restart failure test included, all 4,382 selected tests passed at `a3c56017` (run
  `e8cf08be-5bcf-478c-a280-7e456643f394`).
- After the wording change at `1c0c3210`, all 63 selected tests passed with
  `cargo nextest run --locked -p farhelm-gui --lib -E "test(/desktop::tests::|desktop::updates::|update_readout::/)"`
  (run `79cebdfa-7472-474e-be82-6b09740325d5`).
- `python3 -B scripts/spec-for check` found no errors and 370 warnings after fixing the missing dependency.
  `check-agents-md.py`, `check-changelog.py format`, `check-test-sleeps.py`, `rustfmt --check` on changed Rust files,
  `git diff --check` and `dprint check` on eligible changed Markdown outside the archive passed.
- I reused the executor's Linux screenshot update at `3eb960fb` (run `7ac500db-0125-41df-90ba-8675c34880d0`). Landing
  didn't change the Settings screens. I skipped the rest of the workspace and live agents because the tests simulate the
  conversations and update callbacks. The worker runs Linux, so I couldn't verify native Mac behavior.
