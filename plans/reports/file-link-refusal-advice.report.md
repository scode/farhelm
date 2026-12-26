## What this was about

After Escape closed a file preview in a terminal or conversation, clicking the path suggested enlarging the window. The
preview had fit. The message now says to move the pointer away and hover again. In a terminal, a second click used to
clear the explanation. It now repeats the reason, even on a double-click or if you switch to Copy.

## Things you should know

Enlarging the window is still the advice for a preview that didn't fit or was too tall beside the pointer. A panel
covering the preview gets its own explanation. A replacement path under the pointer gets a fresh check.

As decided during planning, Open uses the download message because opening a file starts with downloading it. Copy uses
the copy message. Clicks on files over 100 MB stay silent. So do clicks while a preview is only waiting to reach the
screen. If a cover restarts that wait, closing the preview before a clear frame reaches the screen leaves the wait in
effect.

## Open questions and possible follow-ups

None.

## PRs

- [#6747](https://github.com/scode/farhelm/pull/6747/changes) explains how to retry refused file clicks in terminals and
  conversations.

## Checks run, reused and skipped

- Ran the GUI library tests for terminal files, disclosures and attached terminals, and conversation files and links
  through the nextest recorder on Linux. All 402 selected tests passed in both runs. No runtime skips. Run
  `586523be-2052-4000-a186-3ef22a6a1f8c` covered the initial change. Run `3886ec57-2464-4ab3-b98f-67cf38da4af2` included
  the added repeat click after a covering panel disappears.

  ```sh
  python3 scripts/record-test-run.py --runner nextest --kind development --selection 'file and link refusals' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/terminal::files::|terminal::disclosure::|terminal::attached::|direct_agent::.*file|direct_agent::.*link/)'
  ```

- Ran Clippy on all GUI crate targets with warnings denied and checked the GUI lint rules (120 demonstrations). Both
  passed. Cargo reported unrelated manifest warnings.
- Ran Rust formatting, the test delay checker (337 delays, all explained), Markdown formatting, spec and instruction
  checks and changelog format. The delay checker timed out once under load and passed on retry. The spec and instruction
  checks reported warnings and no errors.
- No earlier test results reused. Skipped the full workspace suite and desktop smoke tests because the focused tests
  exercise the changed gestures and preview placement directly. No transfer or host protocol changed.

## Review outcome

Opus High found two stale comments, a gap in repeat-click coverage and a case where the spec needed to distinguish a
closed preview from one still waiting for a clear frame. All three were addressed.

The spec review confirmed the seven rule changes and found a missing record of the wording decision. A separate delta
review verified the added history entry. Gemini 4 Neon High found no user-facing wording issues.
