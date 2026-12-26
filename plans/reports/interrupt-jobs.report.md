## What this was about

If Antigravity (Farhelm) started a development server in one turn, pressing Esc to cancel a later turn could stop the
server too. The chat said only “Turn cancelled.” You asked for a warning in the existing help and cancellation message,
with no extra confirmation or change to which commands stop.

## Things you should know

The Stop turn button's hover and spoken help now explain that stopping a turn, including with Esc, can end commands from
earlier turns. The cancellation message says those commands may have stopped. Farhelm cannot tell which ones did.

The button appears while the agent is waiting on a form. If you press Esc without seeing that help, the cancellation
message may be your first warning. The short keyboard hint stays as it was because a longer hint could cut off the
warning and hide the context meter in a narrow pane.

## Open questions and possible follow-ups

None for this change. A warning before every Esc would need a change to the controls beyond the wording you requested.

## PRs

- [#6895](https://github.com/scode/farhelm/pull/6895/changes) explains how cancellation can affect earlier commands.

## Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui --lib` through the test recorder selected questions, stopping,
  keyboard hints and transcript tests. All 172 passed in run `0d9f405b-8b50-4938-b744-0062fb402eea`, including the Stop
  tooltip and cancellation with and without a duration. This covers `cbcee55e`. Only the archive link changed after
  that, so the same results apply to `012c3be4`.
- `cargo fmt -p farhelm-gui -- --check`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check` (385 warnings, no errors), `releasing/check-changelog.py format`, `dprint check` on the
  active Markdown files and `git diff --check` passed. The archive received only the new entry.
- Skipped live agent tests and the full suite because the change only explains existing behavior. The tests check what
  Farhelm says, not whether a real server exits.

## Review gate

Opus High found gaps in test coverage and a risk of clipping the longer keyboard hint. Both were addressed. Gemini 4
Neon High found no wording issues. Spec review deferred to landing (#6855).
