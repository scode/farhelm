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

### Landing

When a tunnel warning goes away, the keyboard no longer lands on a button that discards a recording or deletes a session
with an unsent draft.

This landed in the same round as replace-readonly-prompt-box, rename-preserves-status-loss, trash-delete-all-snapshot,
cross-project-sandbox-name and reboot-during-chat-catch-up. None of them changes where the keyboard goes when a warning
closes. Since the work began, main had also gained clarified documentation, safer uninstall advice, a template editor
fix and last round's five plans. None of that affects this plan either.

Two independent reviewers checked the whole change again because it is about confirming actions that lose work. Another
reviewer compared it with the other plans and everything main had gained, and found no conflict. They found no bug that
had to be fixed. One asked for a correction to a code comment about where the keyboard goes when you press Save just as
a discard question opens. I made it, corrected the same statement in a test's description, and checked both myself.

They noted one case that still isn't ideal. Suppose another dialog opens, you click Tunnel and open, and the request
expires, all before the screen updates once. The keyboard then lands on the dialog itself and not on the control it
should start on. Nothing is discarded or deleted, and Tab moves on to the first control. I left it alone because it
needs three things to happen within a fraction of a second and does no harm.

The report suggests a test of Stop with a real question on screen as a possible follow-up. That still stands. I didn't
add one because the same check protects Stop and Delete, and Delete has a test.

**Run at landing.** I ran the tests and the lint on all six plans together, on Linux cloud machines because the test
worker couldn't be reached.

- All 7,768 unit tests of the desktop app passed (`ebb6f04d-38df-4a05-8251-e5531f6ab1d0`). Another 28 aren't part of a
  normal run and were left out. This ran before I fixed the Enter key in replace-readonly-prompt-box and made small
  comment, test and wording corrections in some of the other plans. After those changes I ran the 2,483 tests for chat,
  dictation, hosts and Trash again, and they passed (`470a9c10-bee9-4958-a3e5-0cf8d8b20685`).
- I added one test and extended another for replace-readonly-prompt-box. Both failed as they should when I took out the
  behavior they check (`cf3004fd-32f8-43d3-9290-b445908345cd`).
- The full screenshot comparison matched, also before the corrections, none of which changes what is drawn
  (`37deb710-26d3-4ced-8c09-e27e7fb789d3`).
- All 2,916 helm unit tests passed, with 2 left out of a normal run (`c48481b8-021a-4fd3-a8ec-001da5401b71`). The
  corrections changed only one sentence of documentation there.
- The 98 checks of the script that drives the app for testing passed on the final version
  (`02ee6ec3-e73e-41f3-82bb-f7b0c9440a15`).
- The lint passed for the desktop app and the helm on the final version. I allowed three kinds of warning that main
  already had, because fixing them means changing code these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed on the final version.
  The Markdown formatter complains only about older entries in the archive of triage outcomes, which must stay as they
  are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E '<chat, session, hosts and Trash tests>'
python3 scripts/check-gui-goldens.py
cargo nextest run --locked -p farhelm-helm --lib
python3 -B scripts/test-gui-agent.py
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I ran nothing on a Mac. The Linux tests imitate the Mac tunnel request, as the report says.
