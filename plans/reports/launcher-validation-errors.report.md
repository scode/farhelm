### What this was about

Pasting a model ID with a space at the end could leave a valid model unrecognized. Choosing an outside provider in
OpenCode could send you looking for a different agent. Restart with… hid the command mistake behind a generic refusal. A
relative folder could make it all the way to the host before you found out how to write it.

The launcher now ignores outer spaces when matching a typed model. If the ID itself is invalid, the text stays in Model
with an explanation. With OpenCode, choose Agent default to use the provider from your own configuration. Switching to
an agent that accepts the typed ID tries it again.

### Things you should know

As agreed, the check covers models from saved templates at launch. Saving a template still follows the existing rules.
Restart with… now gives the same specific reason as New for either command, including a missing placeholder in the
resume command. It checks when you try to restart, without warnings on each keystroke.

Folder flags an empty path, a relative path or a tilde followed by a username as you type, even offline. You can still
type part of a folder name to filter suggestions. Choose a result, use an absolute path or start from your own home with
`~`. A host’s warning that a folder is missing stays advisory because you might create it before launching. Managed
checkouts and new environments still supply their own folders.

### Open questions and possible follow-ups

The four reports are resolved. The helm and launcher could share the existing model rules, and the agent request path
already caught relative folders before approval. The command line still gives its own `--cwd` advice. I found no reason
to change every text field. In particular, trimming spaces from folders as we do for models could silently select a
different folder.

I recommend finishing the two queued launcher plans for search and lists, then form and confirmation wording, before
scheduling more. Search can still offer slash text or a pasted GitHub address as a folder. This plan catches a bad path
after selection and leaves how to interpret the search to that work. Keep the other reports open for separate decisions.
Trailing spaces can be real filename characters, custom agents can have different model naming rules, and the checkout
form can still suggest checking the folder if a custom agent disappears. That last issue needs a separate change to how
checkout errors are explained.

### PRs

- [#7506](https://github.com/scode/farhelm/pull/7506/changes) Explain invalid models and how to use OpenCode’s
  configured provider.
- [#7509](https://github.com/scode/farhelm/pull/7509/changes) Identify the command mistake in Restart with…
- [#7511](https://github.com/scode/farhelm/pull/7511/changes) Flag invalid folder paths before contacting the host.

### Checks run, reused and skipped

I ran the following selections with `cargo nextest run --locked` through the test recorder. No selected test reported a
runtime skip.

- Model parsing, launch and field behavior at `ebd00e2f` passed 315 tests (`1d9bcbfa-a413-4758-ae2b-faa58787088e`). An
  initial build and a recorded attempt (`65c5cb1f-edd0-4e40-8d5e-d34e502a4bd3`) exited 143 during compilation. I retried
  with one build job.
- Command requests and Restart with… at `e2f35e3e` passed 108 tests (`696709e2-0894-4b71-9133-2db86976e0b2`).
- Folder checks, templates, browsing and two end-to-end launch refusals at `45bfe881` passed 174 tests
  (`ea1f42f2-98de-411f-974f-b613fa718794`). I reran the 63 affected GUI tests at `c12af09a` after aligning suggestions
  (`a7020b9d-77e2-4e9b-84d6-eb0aac6a04f0`). I reran the broader selection after review.

- Two new tests reproduced review findings before the fixes. Suggestions covered the warning
  (`2666a031-c2cc-4359-8e12-53661fc1c3b0`, then passed at `7b07e548` in `87379eaa-98c5-40ee-9a61-036ec31d2bff`).
  Clicking the gap above it left the list open (`8cc2f532-eee4-4766-908d-7947f7fa49b5`, then passed at `b0d11149` in
  `9be736f1-007a-491f-bc7d-dbf58f690009`).
- The combined check at `b0d11149` passed 451 of 452 tests (`2535a245-56c4-4b2c-b69c-a47ce66c75e7`). A test for a
  missing agent appended `x` to `~`, which now also triggers the named-home error. It now enters a valid absolute path
  and checks the exact missing-agent message. The isolated rerun passed at `2cac28d5`
  (`9582ee7c-15cf-4ae8-8817-7c02453d2539`).
- The final run at `2cac28d5` covered all launcher tests, agent launch composition, templates, browsing and the
  end-to-end refusals. All 1,419 passed (`8e42a949-8984-4b35-b502-a62c291b89f8`). This run includes the earlier
  selections, so no earlier run was needed as evidence for the final code.

- `-p farhelm-gui -p farhelm-helm -p farhelm-proto --lib -E '(package(farhelm-proto) & test(/^launch::/)) | (package(farhelm-helm) & test(/^launches::/)) | test(/^launcher::(model_tests|typed_model_tests|request_tests|view_tests)::/)'`
- `-p farhelm-gui --lib -E 'test(/^launcher::(request_tests|restart_with_tests)::/)'`
- `-p farhelm-gui -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e -E '(package(farhelm-proto) & test(/^launcher::/)) | test(/^launcher::(request_tests|folder_check_tests|folder_list_tests)::/) | test(/^templates::fields_tests::/) | (package(farhelm-supervisor) & (test(browse) | test(tilde_expansion_covers_every_form))) | test(create_with_relative_cwd_is_rejected) | test(create_with_tilde_user_cwd_is_rejected)'`
- `-p farhelm-gui --lib -E 'test(/^launcher::(request_tests|folder_check_tests|folder_list_tests)::/)'`
- `-p farhelm-gui -p farhelm-helm -p farhelm-proto --lib -E '(package(farhelm-proto) & test(/^launch::/)) | (package(farhelm-helm) & test(/^(launches|agent_launch)::/)) | test(/^launcher::(model_tests|typed_model_tests|request_tests|view_tests|restart_with_tests|folder_check_tests|folder_list_tests)::/)'`
- `-p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^launcher::/) | test(/^templates::fields_tests::/) | (package(farhelm-proto) & test(/^launch::/)) | (package(farhelm-helm) & test(/^(launches|agent_launch)::/)) | (package(farhelm-supervisor) & (test(browse) | test(tilde_expansion_covers_every_form))) | test(create_with_relative_cwd_is_rejected) | test(create_with_tilde_user_cwd_is_rejected)'`

Rust and Markdown formatting, diff, GUI lint, TODO, changelog, agent instructions and spec checks passed. The spec
checker reported 370 warnings. The sleep checker first refused an oversized source file. I shortened a repeated comment
and the unchanged checker passed. Strict Clippy stopped on an existing large enum. I ran `cargo clippy --locked` for the
affected packages with
`--all-targets --no-deps -- -D warnings --force-warn clippy::large_enum_variant --force-warn clippy::err_expect --force-warn clippy::cloned_ref_to_slice_refs`.
All warnings were on unchanged lines. I skipped the full workspace and installer suites because the changes concern
launcher validation and the corresponding host checks.

### Review

An independent Opus review at high effort for each PR found a stale reference, opportunities to strengthen the model
tests, a formatting error in a path example and a sideways jump in suggestions. I corrected those and added a check for
alignment.

The four-part spec review caught the hidden model error, a misleading comment about trimming and the missing CLI remedy.
A follow-up review caught the gap click. I kept the highlighted choice until the click applies it. Independent reviewers
verified the corrections and the revised missing-agent test in follow-up reviews through `2cac28d5`. No changes to a
running session or its saved launch are required.

The wording review led to three edits. A missing name after `opencode/` now gets its own explanation. The command-line
hint is shorter and the host gives the path examples together. I kept the specified launcher warnings and the shared
named-home wording, which also has to work for a command. The CLI hint offers `--model default` for all invalid built-in
IDs since omitting the flag can keep a template’s model.

### Landing

I kept the launcher checks alongside the new Claude launch and folder trust checks. The rebase kept both sets of tests
and both launcher rules. The independent full review found two descriptions to correct. A saved model gets checked
before launch too, and Restart with can use the start command when Claude has no completed turn and the transcript is
missing. I checked those corrections against the existing behavior. The relative folder example on the command line
already got an explanation from the helm.

The first combined run exposed an outdated list of agents in the custom launch test. I added Claude (Farhelm) to the
expected list and updated the position of Grok Build. A fresh review checked the test.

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
