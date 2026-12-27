### What this was about

A missing conversation file can make Restart fail and withdraw Resume. Restoring the file alone doesn't bring the offer
back. Pressing Restart/Replace again on the marked session can then start a fresh session and discard the old session
and its output.

### Things you should know

You chose to apply the ordinary replacement question on every press. The earlier batch confirmation change already does
this. The new tests and rules make that explicit. Farhelm never retries automatically. On a new press, the question
names the session and explains the loss. Cancel keeps the mark. Skip session confirmations can still bypass the question
unless a replacement risks an open tab or draft, or the session's status is permanently lost.

### Open questions and possible follow-ups

None. Changing how Farhelm recovers a missing conversation was outside this decision.

### PRs

- [#6964](https://github.com/scode/farhelm/pull/6964/changes) Cover batch replacement after a refused Restart.

### Checks run, reused and skipped

All 61 selected tests passed at `2e064e75` in run `2947f94b-3a3f-4fe3-ba30-cfc4032a4191`. A native Codex fixture
exercised file loss and restoration. The GUI tests started from the corresponding Resume offers and checked the refusal,
cancellation, confirmation and Skip. The local collector stopped early. The worker completed with exit 0 and I recovered
the console log and summary directly.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'withdrawn Resume and batch retry' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm -p farhelm-gui --lib --test e2e -E 'test(/^(session_list::bulk_start_tests::|codex_identity::nested_native_codex_reports_cannot_replace_the_foreground_conversation$)/)'
```

Reused that run at `920a9387` after verifying the Rust files were identical. Changes since then were confined to the
rules, decision history and triage records. After an interrupted check, the full static rerun passed, including Rust and
Markdown formatting, GUI lints, test delays, instructions and changelog format. The spec check reported 384 warnings and
no errors. Checked the final archive link separately. Skipped screenshots, live agents and the wider suite because no
runtime code or drawing changed.

### Review gate

Opus High found no required fixes. Added the suggested link from the Restart rule to the file-restoration test. No
in-app wording changed, so the wording review did not apply. Spec review deferred to landing (#6855).

### Landing

This was the only plan in the round. Main gained changes to the instructions for reviewing previously merged work and
updates to the plan queue. Neither affects Restart or Replace. The independent cross-plan review and both parts of the
deferred spec review found no required fixes. The Session list and Stop, Restart and Resume guides still describe older
behavior. An open shell tab alone requires confirmation instead of excluding the session. The guides predate this change
and are maintained separately, so this is for the next docs refresh.

`python3 -B scripts/spec-for check` passed with 384 warnings and no errors. `python3 scripts/check-agents-md.py` and
`git diff --check` passed. I reused the 61 tests from run `2947f94b-3a3f-4fe3-ba30-cfc4032a4191` at `2e064e75`. The
executor verified the Rust files through delivery and the rebase left the patch unchanged. No runtime code changed, so I
skipped further runtime tests.
