# Delete and Replace after an agent fails

## What this was about

When Farhelm kept a failed Antigravity (Farhelm) session, the error could say cleanup was unconfirmed while Delete and
Replace said the agent “has ended”. The prompts now say the agent failed and explain what you lose. Delete discards the
session. Replace discards any conversation the session could resume.

## Things you should know

This includes bulk actions and Replace with… in the session launcher. Only the wording changed. When Farhelm still
considers the agent potentially running, it still warns that the action will kill it. Open tabs still get their own
warning. The same safeguards apply if the session changes while a question is open.

## Open questions and possible follow-ups

None.

## Pull requests

- [#6746](https://github.com/scode/farhelm/pull/6746/changes) Correct the failed-agent warnings.

## Checks run, reused and skipped

- On Linux, the recorder ran `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/session_list::/)'` to exercise
  the prompts and consent checks. All 884 selected tests passed, including the tabbed launcher and both bulk cases (run
  `afb72e93-b8cc-4641-a23e-fb21bba0970b`). Reused the result from `96537ac2b452` (empty working copy `ffe84daa0e68`)
  because only wrapping, a comment and the spec changed afterwards.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` and `python3 -B scripts/check-gui-lints.py` passed
  for the GUI and its lint rules. The test-delay check (`python -B scripts/check-test-sleeps.py`) timed out twice under
  load, then passed with the pinned parsers on Python 3.12. All 337 delays had a rationale.
- `cargo fmt --all --check`, `dprint check` on the spec and TODO, `python3 -B scripts/spec-for check` and
  `python3 releasing/check-changelog.py format` passed. The later comment edit also passed rustfmt.
- Skipped broader suites and screenshot comparisons because only confirmation text changed, with no layout or captured
  scene changes.

## Review gate

Opus at high effort found a stale comment and two formatting issues, all fixed. The combined PR and stack spec review
found the summary still allowed the old claim. Updated the summary alongside the planned detail and verified locally
that no warnings or review scope changed. Gemini 4 Neon at high effort found no wording issues.
