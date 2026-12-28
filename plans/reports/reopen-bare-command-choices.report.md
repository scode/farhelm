# Reopen model and effort choices after Escape

## What this was about

In a directly integrated chat, pressing Escape after typing `/model` or `/effort` could leave Enter adding a space or
doing nothing. Now Enter opens the choices again, even with trailing spaces. Focus stays in the editor. Opening the list
sends nothing. Enter on a visible highlighted choice still selects it.

## Things you should know

If a blocking question is waiting, the agent doesn't offer the setting or any choices, or the window is too short,
Farhelm explains why and keeps the draft and attachments. Once the obstacle is gone, press Enter again. A resize or a
late list alone won't reopen a dismissed menu.

Escape still dismisses suggestions for unfinished names and values. Browsing history doesn't open a choice list. A
recalled message or an agent command you explicitly picked keeps its meaning even when it reads `/model`.

## Open questions and possible follow-ups

None.

## PRs

- [#7087](https://github.com/scode/farhelm/pull/7087/changes) Reopen model and effort choices on Enter after Escape.

## Checks run, reused and skipped

- On x86_64 Linux, `cargo test --locked -p farhelm-gui --lib --no-run` checked the initial build. The recorder ran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::) & (test(slash) | test(draft) | test(command) | test(choice) | test(setting) | test(model) | test(effort))'`
  with four slots and no retries at `23f4d1477e01`. All 221 selected tests passed, with no runtime skips
  (`cbe86fb7-b4b0-4ba4-9982-9d4fb45fa90c`). They covered keyboard selection, draft identity, retries and a resize
  between drawing a menu and showing it. After the resize fix, I repeated the same selection at `a18cfabf44e7` with the
  new regression test. All 222 passed with no runtime skips (`c230a0ba-82db-45bc-92d5-738769630314`).
- `rustfmt --check`, `dprint check`, `git diff --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format` and `python -B scripts/check-test-sleeps.py` passed.
  `python3 -B scripts/spec-for check` reported no errors and 370 warnings. The six warnings on touched paths concern
  wording about current conditions and unrelated file references. The spec review found no rule or ownership changes
  needed for those warnings.
- After changing only the window-height advice, I reran the affected test through the recorder at `e48c761975a1`.
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(=direct_agent::tests::slash_menu::a_request_for_choices_waits_for_room)'`
  passed (`89c2b5b0-2c89-4956-9367-74a6596cca32`). I repeated the Rust formatting, whitespace and spec checks. The other
  221 tests and remaining source checks from `a18cfabf44e7` still apply because their inputs are unchanged.
- I skipped the workspace suite and screenshot comparisons because this changes how the editor handles input and uses
  the existing refusal line. Drawing, host behavior and storage are unchanged.

## Review outcome

Opus caught misleading advice during history browsing and for typed values, a lingering room warning and a test that
checked too late. I narrowed the refusals, cleared the room warning on draft changes and added coverage. The whole-stack
spec review found that an old list could come back after a resize if a blocking question or missing setting prevented it
from opening. That could make a retry choose the old default. I closed the hidden list before refusing the request. A
fresh delta review verified the fix at `a18cfabf44e7`. The user-facing text review suggested naming the window in the
resize advice. I made that wording correction and verified it locally. It changed no behavior or spec requirements.
