### What this was about

Editing a test could leave the reviewer unaware of a rule it protects. For example, the tests that check when Farhelm
removes trust from an archived checkout live outside the module that describes that promise.

### Things you should know

`scripts/spec-for` now follows declared test paths. It lists the matching rules as individual summary lines unless the
reviewer already needs a wider read. A passing mention in a comment adds nothing. In a diff, the tool checks both
revisions so it can still find the obligations of a renamed or deleted test. This changes review instructions only.

### Open questions and possible follow-ups

None.

### PRs

- [#6982](https://github.com/scode/farhelm/pull/6982/changes) Include rules enforced by tests in changed files.

### Checks run, reused and skipped

The first run (`729f7c29-31e4-477d-8c94-47d04ecbace5`) found two errors in new fixtures. One used an invalid rule ID and
the other gave each reviewer too little room for the required root files. Both corrected tests passed
(`08a5f629-ac20-487a-8a44-2dda3538256a`), followed by all 237 tests (`b920b273-04ce-4912-b7e7-e96f2ebeab37`). After
review fixes, all 239 passed at `50988c0f` (`d23ec884-d07a-4eaa-9b9d-c568619b2a75`).

```sh
python3 scripts/record-test-run.py --kind development --selection 'spec-for routing' --concurrency 'one unittest process' -- python3 -B scripts/test-spec-for.py
python3 scripts/record-test-run.py --kind development --selection 'spec-for routing' --concurrency 'one unittest process' -- python3 -B scripts/test-spec-for.py PinnedRulesAndScopedBlastRadiusTest.test_enforcing_tests_supplement_manifest_pins_without_following_mentions PinnedRulesAndScopedBlastRadiusTest.test_module_relative_test_in_a_child_routes_only_its_rule
```

The two supervisor files brought in all three expected rules about trust and session recovery, without the comment-only
reference. A terminal snapshot test brought in its one rule without adding the full legacy spec. The TODO, instruction,
test-delay and formatting checks passed after reflowing the validation entry. The spec checker reported 378 warnings and
no errors. No results reused. Skipped application tests because only developer tooling changed.

### Review gate

Opus High caught an unnecessary full-spec read and repeated scans. The tool now indexes tests once per revision and
tells reviewers when a follow-up changes another enforcing test, even if they already read its rules. No in-app or
end-user command wording changed, so the wording review did not apply. Full spec review was clean at `50988c0f`.

### Landing

The full independent spec review and cross-plan review checked the lookup against real tests, including the file checks
in chat and the Checkout Trash prompts in this round. The new routes supplement the existing lists. They leave the quick
switcher, container recovery and terminal reconnect behavior alone.

The first lookup self-test ran directly. I repeated all 239 tests through the recorder on main at `abfac29a` with
`python3 -B scripts/test-spec-for.py`. All passed in run `eff3d2c9-8968-4fbd-9fea-e6f3e7725fb1`.

The aarch64 test worker passed all 3,986 selected tests on the combined tree at `4db08880` with no runtime skips.
Recorder run `c1a27656-b6c0-40b1-8f04-2aa1350c9da5` ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib -E 'test(/direct_agent|file_link|quick_switcher|session_list|trash::|templates::|podman|container|launcher::/)'`.
The fixtures cover the shared selection, cancellation and cleanup paths. I skipped live agents and the full workspace
because the changes stay within those paths and the rule lookup tool.

`python3 -B scripts/spec-for check` passed on each rebased plan (382 warnings on the first four, 376 on the last). The
combined tree passed all 239 tests in `python3 -B scripts/test-spec-for.py`, `git diff --check`, `dprint check` on
changed Markdown, `cargo fmt --all -- --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
`python -B scripts/check-test-sleeps.py`. I reused these results where only plan bookkeeping changed.

The full desktop screenshot comparison passed on the x86_64 boat at `4db08880`
(`python3 scripts/check-gui-goldens.py --jobs 16`, recorder `a3d04ad1-b57c-4593-9ebe-37007b572daa`). I reused that
comparison after the switcher test edit because neither rendering nor the reference pictures changed. I reran the
formatting, test delay and spec checks on the corrected tree.
