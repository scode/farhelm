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
