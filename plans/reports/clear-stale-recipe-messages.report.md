### What this was about

After a recipe deletion timed out, importing a configuration could restore a recipe with the same name. Settings and New
sandbox could then show the old warning and tell you to delete the restored recipe again. Both views now clear earlier
recipe messages when an import succeeds, even if Settings has closed.

### Things you should know

As agreed in the review of #7217, a lost reply or server error clears the messages too. The helm may already have
replaced the configuration. If nothing changed, retrying the recipe operation can show a useful error again.

Cancelling, failing to send the request or getting a definite refusal keeps the messages. An import leaves pending work,
later replies, build history and unrelated errors alone. A Delete still awaiting a reply continues to block import.

### Open questions and possible follow-ups

None. This resolves the outstanding review finding about restored recipes.

### PRs

- [#7497](https://github.com/scode/farhelm/pull/7497/changes) clears stale recipe messages after configuration import.

### Checks run, reused and skipped

On Ubuntu x86-64, the recorded regression test passed alone (`e62864dc-295b-4edb-aecc-e4780efd788e`). All 224 selected
tests then passed (`59ebc6a7-accd-46e4-b704-f3b61563760b`). Both used `b826d932`, identical in content to `3313a1cd`.
The selection covers transfers, recipes, launcher builds and the operation store with four test slots and no retries.

```sh
cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::transfer_tests::/) | test(/^settings::recipe/) | test(/^launcher::recipe_build_tests::/) | test(/^operations::/)'
```

Two earlier runs failed in the new fixture. Adding a host triggered an unexpected Podman probe
(`78540c11-b4a3-4d48-a7a6-80bcc93f61e6`). Adding it later left the New sandbox option undrawn for reasons I didn't
establish (`b8660cc9-3039-4ad9-b3f1-ca91c37557c0`). The test now opens the launcher directly in New sandbox and checks
that both views show the build button without the old warning.

Rust and Markdown formatting, diff checks, test sleep checks, GUI lints, TODO, changelog, agent instructions and spec
checks passed. The spec checker reported 369 warnings, none on the changed rules. I reused those results through
`85f446fd` because only comments, spec routing and changelog formatting changed. I rechecked the edited Rust files with
rustfmt, the fragment with `python3 releasing/check-changelog.py format`, and the touched paths with
`python3 -B scripts/spec-for check --warnings`. I skipped the full workspace and installer suites because the change
only clears transient GUI messages.

### Review

The independent PR review found no correctness issue. I updated the message lifetime comments, cited the closed Settings
test and recorded the tradeoff for uncertain imports. The two-part spec review found no behavior issues. I clarified
that the launcher reads the shared recipe message on each draw and that a server error can follow a committed import. I
also corrected the changelog layout. Two independent reviewers then checked the edits and the newly covered rules. They
found that reviewing the launcher alone would miss the import promise. I added the rule to the launcher’s list and
verified that the launcher alone now selects it. I also checked the client documentation against the server’s response
and cancellation rules and linked them in the comment. I verified these last corrections locally. No in-app wording
changed, so I skipped the user-facing text review.

### Landing

The launcher and Settings also changed in this round. The rebase kept the checks for a changed launch form alongside the
check that an import invalidates an old recipe message. Saving a credential still leaves its delivery warning alone. No
further fix was needed.

This round covered approval and dictation controls, recipe imports, Mac removal advice, launcher setup, marked actions,
CLI prompt paths and retries, and Settings feedback. I ran full independent spec reviews on each rebased plan and
checked how the changes work together, including the Claude work on main.

On Linux x86-64, `python3 scripts/record-test-run.py` recorded two runs of
`cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E '<selection>'` with four slots and no retries.
The first passed 3,164 tests at `bc1cf4b5` (run `77397d34-388d-4e55-9790-4f4e453e532e`). After the landing fixes I reran
the selection and added permission Copy, steering and chat questions. All 3,270 passed at `aed379d0`, the same tree as
`04224be1` (run `210e074d-c9fb-43fb-a439-078cff66e761`). No selected test skipped at runtime. The final selection was

`test(/^installation::/) | test(/^settings::/) | test(/^launcher::/) | test(/^operations::/) | test(/^session_list::bulk/) | test(/^session_list::marking_tests::/) | test(/^approvals::/) | test(/^session_pane::/) | test(/^voice::/) | test(/^focus/) | test(/^layers::/) | test(enter_on_a_recent_setup) | test(approval) | test(dictation) | test(credential_delivery) | test(recording) | test(return_focus) | test(permission_copy) | test(steering) | test(/^direct_agent::tests::questions::/)`

The final tree passed `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, the test
delay, instruction, TODO and changelog checks and `scripts/spec-for check` (370 warnings, no errors). I used no earlier
test results in place of these runs. I skipped unrelated suites and screenshots because the fixes concern input timing
and a warning outside the captured scenes. The Mac change is advice only, so I didn’t install or reboot. The CLI plan
changed only written rules.
