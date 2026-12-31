# Keep session warnings through Rename

## What this was about

A Rename reply could have the right title and an old Idle reading. If Farhelm had since lost track of the session, that
reply could make Delete or Replace skip the extra question before stopping it. An old permission reading could also turn
the shield green. The maintainer adopted both fixes after the review of
[#7274](https://github.com/scode/farhelm/pull/7274/changes).

Rename now applies the title and keeps the warnings, whether you rename in the app or through an agent. The helm
immediately requests a fresh session list without making Save wait. Several renames can share a check. While connected,
the helm retries failed or superseded checks after three seconds unless another refresh runs sooner. A warning may
linger until a check succeeds. Rename never changes the agent’s permissions.

## Things you should know

The original plan stopped at the helm. Execution exposed a race with Restart with. A delayed Rename could offer an old
YOLO command again after a switch to Guarded. Always trusting the cached command could hide a switch in the opposite
direction. The
[product council](https://github.com/scode/farhelm/blob/d40900af1f5e158f20f89ffd2d5719c49689b320/product-council/decisions/2026-12-30-rename-and-terminal-permissions.md)
was confident that the shield and reusable settings should follow the same launch. The landing monitor adopted that
answer on the maintainer’s behalf.

Update each host’s supervisor to reconnect. Terminal sessions now identify the launch, as directly integrated agents
already could. The newest known launch supplies the settings. Warnings seen during that launch still count. If records
disagree and Farhelm cannot tell which launch came last, the shield shows an amber question mark. Clone, Replace with
and Restart with wait for confirmed settings. That can delay reuse while a host is offline. An open form keeps your
choices.

## Open questions and possible follow-ups

None.

## PRs

- [#7503](https://github.com/scode/farhelm/pull/7503/changes) keeps status and permission warnings through Rename.

## Checks run, reused and skipped

The targeted tests exercise both caches, both orders of the race, launch changes, warning displays, Delete and Replace
confirmation and retries after failed or overtaken checks. On Ubuntu 24.04 x86_64, run
`a3ebb57a-2b9d-4c0e-84a8-e2429f630545` ran out of memory compiling with two jobs. No tests ran. With one compiler job,
200 tests passed at `38dcabd2` (`36b39b5c-e993-4c23-99b6-d90b2a55afc5`). That selection omitted the last summary filter
below.

At `653765f3`, all 219 selected tests passed with no runtime skips (`6920c70f-9230-418e-8d18-c098818c5d6f`). This rerun
includes both caches receiving status loss from an older launch and the disputed launch summaries. After the wording
changes the same 219 passed again with no runtime skips at `5bad1e6e`, identical in content to `b5014721` on the draft
(`014f776b-f58b-4775-977c-be7421d5cdf5`). Both runs used this command.

```sh
CARGO_BUILD_JOBS=1 \
  python3 scripts/record-test-run.py --kind development --runner nextest --selection 'session rename and launch ordering across both caches, supervisor, GUI, wire' --concurrency '4 nextest slots no retries' -- \
  cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm-gui --lib -E 'test(rename) |
    test(session_cache::tests::) |
    test(disputed_launch) |
    test(session_list::row_marks_tests) |
    test(an_approving_answer_sends_nothing_once_the_source_changed) |
    test(guarded_answer_replaces_with_the_saved_choices_and_delete_guard) |
    test(a_listing_during_a_restart_keeps_the_session_as_last_listed) |
    test(claude_checkout_checks_the_allocated_folder_before_preparation) |
    test(a_direct_launch_names_its_generation_before_the_first_reading) |
    test(a_late_permission_reply) |
    test(session_restarted_json_shape) |
    test(screen_yolo_is_additive) |
    test(protocol_version_is_pinned_at) |
    test(session_info_) |
    test(lost_status) |
    test(a_provisional_unknown_keeps_replace) |
    test(an_identity_less_refresh_owns_the_cache_until_publication) |
    test(hint_refresh) |
    test(hint_pending) |
    test(discarded_refresh) |
    test(rename_keeps_launch_warnings_separate_from_observations) |
    test(the_command_help_names_a_direct_agents_launch_requests) |
    test(a_retried_create_never_waits_for_the_sessions_lifecycle_claim) |
    test(session_list::summary_tests)'
```

Formatting, the TODO and changelog checks, the test delay check and spec validation passed. The spec checker reported
370 warnings, unchanged across the final repairs.

Strict all-target Clippy stopped on the existing size difference between variants of `DirectAgentOutput`. I ran
`cargo clippy --locked -p farhelm-helm -p farhelm-gui -p farhelm-supervisor -p farhelm-proto -p farhelm --all-targets --no-deps`
at `ca57766a` so I could inspect the rest. It completed with warnings about unchanged enum layouts, test code and
manifests. I left those outside this fix. That check predates the final wording and matching test edits.

I skipped the full workspace suite because the focused tests exercise the affected paths directly. I checked the
existing warning icon and interaction paths in code. No golden scene sets up conflicting launch records, so rendering
those scenes would not exercise the new state.

## Review gate

The independent Opus High review led to fixes for resolving conflicting settings after a later launch, how the app
describes a disputed command and the written rules. A returned draft stays saved while reopening it waits for
confirmation. The full spec review caught a restored host reporting lost status under an older launch number and a
missing agent name in warning text. Reviewed, then verified via delta review. I corrected the remaining rule summaries,
detail and test comment locally.

Gemini 4 Neon High reviewed the in-app wording across the stack. I applied both fixes. The shield and command help warn
that permission checks may be off. Disabled actions explain why they need confirmation from the host.

### Landing

The independent full review found that a list request during Restart could undo a Rename or drop a permission warning.
Farhelm keeps the latest title and checks the run number before reusing the last status. A follow-up review caught a
warning that could arrive even later, while Restart was replacing the terminal. Listings now keep checking that run for
the warning until the replacement appears.

The cross-plan review also found that the recent changes to marked actions checked for a newer run only in agent
conversations. I extended the check to terminal sessions. A click, confirmation or queued Restart can no longer follow a
different known run just because it ended with the same status. I verified the review references for these rules and
clarified which status survives Restart. Protocol 132 was still available.

#### Checks across the five plans

I reviewed launcher validation, Antigravity history, transcript selection, session warnings after Rename and literal
prompts after cancelled composition together. Independent readers checked interactions across the plans. The final
combined tree was `450c6b36` (working copy `366f984f`). I compared each rebased stack with its tested version outside
the plan records.

I used the test recorder on Linux x86-64 with four nextest slots and retries off. The first run,
`e56f39e6-a5a5-4c62-a216-d02314bca291`, tested `94b0b0ec` on `21a1dd22` before the last fixes. Nextest counted 6,819
passes out of 6,820 selected. One counted pass skipped its login shell check because zsh was missing. The custom agent
test failed on an outdated catalog expectation. I kept the unaffected launcher field and path results because the later
fixes left their validation unchanged.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(/^(direct_agent|launcher|host_text|selection|components::tests::text_input|session_list|session_cache|direct_agents|session_lifecycle|launch|agent_kind|launches|service::core::tests::direct_agents)::/) | test(rename) | test(disputed_launch) | test(permission_reply) | test(restart) | test(launch) | test(model_id) | binary(spawn_cli)'`

After all fixes, the corrected catalog test passed alone in `053ef656-65eb-4775-a757-19a06199c2dc`.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(a_custom_named_start_uses_the_catalog_and_restarts_after_removal)'`

Run `0dff166d-8623-449c-a3c7-3ec596e24a0e` passed 4,611 of 4,612 selected tests with no runtime skips. This included the
login shell check with an isolated copy of zsh and the corrected catalog test.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(/^(direct_agent|direct_agents|session_list|components::tests::text_input|service::core::tests::direct_agents)::/) | test(rename) | test(restart) | test(launch_order) | test(held_row) | test(a_listing_during_a_restart_keeps_the_session_as_last_listed) | test(unreadable_tab) | test(restarting) | test(a_custom_named_start_uses_the_catalog_and_restarts_after_removal) | test(permission_summary) | test(disputed_launch)'`

The remaining test had passed in the first run. After aborting the first supervisor, the fixture reported that a
supervisor was already running when it tried to start the second. It failed before reaching the changed listing
behavior. All ten isolated repetitions passed without skips on the same tree in batch
`01f3503a-91e1-49dc-ac45-3fc258cf72f7`. I couldn't reproduce the failure or establish its cause.

`python3 scripts/hunt-rust-tests.py --repeat 10 --timeout 100 --execute -- cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone)'`

The following checks passed with 371 spec warnings and no errors. I left unrelated suites out because these changes were
covered by the selected tests.

`git diff --check origin/main HEAD && python3 -B scripts/spec-for check && python -B scripts/check-test-sleeps.py && cargo fmt --all -- --check && python3 scripts/check-agents-md.py && python3 -B scripts/todo-picker.py check && python3 releasing/check-changelog.py format && git diff --name-only --diff-filter=AM origin/main HEAD -- '*.md' | xargs dprint check`
