## What this was about

When a tunnel warning disappears, Enter can discard a recording or delete a session with an unsent draft. Triage called
for preserving the existing confirmation rules. Three fixes keep keyboard focus off those actions when the warning
closes.

## Things you should know

- If a tunnel request expired while Quit was open, cancelling Quit could put focus back on Discard for a kept recording.
  Enter would then erase it. Cancelling Quit now moves focus away from Discard.
- If a request expires before its warning appears over a Delete question, focus returns to Cancel. This also works when
  the Delete question is also waiting for its first draw. Moving focus elsewhere before expiry still wins.
- With Skip session confirmations on, a marked session with an open tab makes Delete ask first. If that session
  disappears as the warning closes, Delete no longer needs confirmation for a remaining stopped session with an unsent
  draft. Farhelm now moves focus off Delete when the bar redraws, so Enter leaves the session and draft intact.

## Open questions and possible follow-ups

I verified the related Stop case with a temporary test using a real marked-session bar and a stand-in for the inline
question. Before the fix, Stop could keep focus after losing the session that required confirmation. Pressing Enter
could then withdraw another session’s unsent answer. The same check now protects Stop. The permanent regression uses
Delete to stay within the triage size limit. A follow-up could exercise Stop with a real inline question.

## PRs

- Quit after a warning expires [#7265](https://github.com/scode/farhelm/pull/7265/changes)
- Withdrawal before the warning appears [#7266](https://github.com/scode/farhelm/pull/7266/changes)
- Recheck the action when the question or marked bar redraws [#7267](https://github.com/scode/farhelm/pull/7267/changes)

## Checks

- On a Linux worker, `python3 scripts/record-test-run.py` wrapped
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/layers_tests::|focus_tests::|approvals::region_tests::|session_pane::tests::|session_list::bulk_tests::|a_save_started_under_the_question/)'`.
  All 589 selected tests passed, including the three new regressions. Run `c96df655-039f-4ae1-a539-629b3626c48d` covered
  the final tree. The same recorder and nextest command with `-E 'test(/probe_stop_redraw/)'` reproduced the Stop
  failure in run `a8aa4703-52c0-49ca-9f14-41decbb40926`. With
  `-E 'test(/probe_stop_redraw|tunnel_expiry_before_paint_respects_new_focus/)'` both passed after the correction in run
  `5ff09628-97cc-4cb9-be5f-c1005389d7f2`. I reused no earlier checks for the final tree. The Linux tests simulate the
  Mac tunnel offer because the configured worker runs Linux. I skipped the full suite because the change is confined to
  GUI focus.
- `cargo clippy --locked -p farhelm-gui --all-targets` passed with warnings outside the changed files. An extra run with
  `-- -D warnings` stopped in the unchanged protocol crate at the size difference between variants of
  `DirectAgentOutput`.
- `rustfmt --edition 2024 --check <changed Rust files>`, `git diff --check <base> HEAD`,
  `python -B scripts/check-test-sleeps.py`, `python3 scripts/todo-picker.py check` and
  `python3 releasing/check-changelog.py format` passed.
- `python3 -B scripts/spec-for check` reported 366 warnings and no errors. The warnings on related paths concern
  existing rule references. `python3 scripts/check-agents-md.py` found two unrelated heading warnings.
- `dprint check <changed Markdown>` passed with the additions to the archive checked separately using
  `dprint check --config dprint.json <appended-entries.md>` because older entries have formatting differences.

## Review gate

Separate Opus high reviews led to stronger assertions and clearer documentation. The whole-stack spec review found that
the question itself might still be waiting for its first draw. The regression reproduced focus landing on the question’s
container, where it can confirm. I fixed that case, clarified when automatic recovery preserves a pending focus move and
verified the corrections through delta review. No in-app wording changed, so I skipped the user-facing text review.
