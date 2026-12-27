### What this was about

Restart could stop an agent and reopen an older conversation while Farhelm was still trying to read the latest
conversation. It could also reject a supported Grok version because a login script printed something. Delete could leave
a terminal open when closing it might have ended a program started through `sudo`, or lose a warning about a container
that might still be running.

### Things you should know

- Restart now leaves the agent running during the one-minute retry window. You can still choose a specific conversation
  in Restart with…. Waiting for a report for other reasons doesn't block Restart.
- Grok's version check ignores login shell output, including output from programs left running. The time limits, version
  format and size limit stay the same.
- As agreed in planning, Linux Delete can close the terminal when systemd confirms the failing scopes are still loaded
  and the only processes the sweep couldn't stop belong to another user. If the checks are inconclusive, Delete leaves
  the terminal alone. After closing it, Delete still has to confirm the processes and scopes are gone. A failed Delete
  can therefore leave a session with a closed terminal.
- The maintainer superseded the earlier decision to let failed Deletes lose Podman warnings. The failure now includes
  container details and cleanup instructions. A kept session also gets a notification unless the request destroys its
  environment.
- Refusals use the launcher's field names. An agent's create without `--agent` still says “conversation ID or session
  file path” because a template can supply the agent. The helm checks a custom agent's name before applying the shorter
  ID limit, so a typo still gets the list of choices.

### Open questions and possible follow-ups

Both hosted Mac runs timed out in two existing tests outside the new process checks. One checks that a host pauses
accepting connections when it runs out of file descriptors. The other checks a tab's identity on reconnect before
reading from it or shutting it down. Investigate these separately. This plan changes neither path and the timeouts alone
don't establish whether either product operation fails.

### PRs

- [#6997](https://github.com/scode/farhelm/pull/6997/changes) isolates the Grok version check.
- [#7001](https://github.com/scode/farhelm/pull/7001/changes) guards Restart during a failed read.
- [#7004](https://github.com/scode/farhelm/pull/7004/changes) runs process and cleanup tests on macOS.
- [#7007](https://github.com/scode/farhelm/pull/7007/changes) preserves Podman warnings on failed Deletes.
- [#7009](https://github.com/scode/farhelm/pull/7009/changes) checks Linux processes and scopes again after terminal
  close.
- [#7014](https://github.com/scode/farhelm/pull/7014/changes) names each agent's identifier in errors.

### Checks run, reused and skipped

- Recorded Linux nextest runs with four slots. All 128 Grok, retry, sweep and teardown tests passed on the final tree
  (`e6326957`, identical to `c8f12512`, 05ceaa6c-5dd0-4562-80f8-733e2c6c22c7).
- Reused 17 Grok and command checks on `85c57e0e`, 42 report and restart checks on `899cc1eb`, 129 teardown, sweep,
  manager and Podman checks on `115e16f5`, and seven identifier checks from launcher through helm on `efe1fd50`. Later
  edits affected wording, comments, a spec reference and a Mac-only test. The final run covered the changed messages.
  The resume rebase brought in plan records, separate TODO additions and the records fetch workaround. All six patches
  compared equal before and after that rebase.
- An earlier tab-close test expected manual retry where Farhelm retries automatically. After correcting the test, all
  six affected cases passed on `2f19d0ea`, including four that previously skipped the systemd probe. The later 129-test
  run had no runtime skips. Interrupted builds and a rejected recorder command supplied no pass evidence.
- The [first Mac run](https://github.com/scode/farhelm/actions/runs/52075030580) passed 144 of 145 process checks. A
  hosted Mac returned a marker for a system program whose environment a different Mac hid. The test now requires a
  successful read after the program starts and checks for either an empty environment or the marker. Cleanup behavior
  didn't change. The [rerun](https://github.com/scode/farhelm/actions/runs/52090162638) on `2b9e962f` passed all 145
  with both test groups intact. Both workflows failed in the separate step described above. Reused the rerun because
  only two refusal messages changed afterward in that PR's stack.
- Rust and Markdown formatting, whitespace, test delay rationales, instruction checks, TODO assignments, changelog
  format, pinned release workflow generation and the spec checker passed. The spec checker reported 379 warnings.
- Tested Linux Delete with a fake manager and process outcomes, without live `sudo`, as agreed in planning. Podman tests
  used real systemd scopes and stand-ins for the engine and monitors. No release build or privileged multi-user setup
  was needed. Skipped unrelated suites and GUI screenshots because the field labels stayed the same.

#### Recorded commands

The Linux selections below ran through the recorder. The interrupted attempts before the first two successful selections
returned no recorder IDs.

- Grok and commands (639b9a04-052a-4a47-9715-87beaccfb4e4)
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(grok_version) | test(grok_restart) | test(bounded_command::)'`
- Reports and Restart (5e4c804b-4bb8-4547-8dac-a7174d16b1c0)
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^service::core::tests::report_retry::|^service::report_files::|^service::report_watch::|restart_with|resume_offer/)'`
- Tab assertion failure (e7be0243-d539-4c2f-87f2-206f0d55f68c)
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^service::teardown::|^service::sweep::|^service::core::tests::user_manager::|^scoped_podman::/)'`
- Corrected cases (ff4fa2c5-1d84-4003-9452-b67869c25e54)
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/failed_live_cleanup_keeps|failed_delete_preserves|^scoped_podman::failed/)'`
- Cleanup and Podman (d78bb7c6-9a57-4503-afb1-2e275b6cd145)
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^service::teardown::|^service::sweep::|^service::core::tests::user_manager::|^scoped_podman::|delete_keeps_a_session_when_scope_kill_fails_and_retries/)'`
- Interrupted GUI build (595bd798-b485-4d22-a8d2-873020515825)
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib -E 'test(/a_refused_selector_names_the_agents_field|validate_agent_verb_bounds_a_named_conversation|named_start_holds_ids_and_session_files_to_their_own_limits|restart_with_asks_for_what_the_agent_calls_its_conversation|a_hidden_character_in_a_conversation_is_visible_and_removable|named_conversation_ids_keep_the_custom_agent_contract/)'`
- Identifier checks (5ac2e344-77cd-4522-8059-a800f3cdc212)
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib -E 'test(/a_refused_selector_names_the_agents_field|validate_agent_verb_bounds_a_named_conversation|named_start_holds_ids_and_session_files_to_their_own_limits|restart_with_asks_for_what_the_agent_calls_its_conversation|a_hidden_character_in_a_conversation_is_visible_and_removable|named_conversation_ids_keep_the_custom_agent_contract|an_unknown_explicit_agent_is_refused_before_its_other_flags/)'`
- Final wording (05ceaa6c-5dd0-4562-80f8-733e2c6c22c7)
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/grok_version|grok_restart|^service::core::tests::report_retry::|^service::sweep::|^service::teardown::/)'`
- Mac process tests ran through `gh workflow run ci.yml --ref <PR-3-branch> -f suite=uninstall-macos`
  (2773e006-e89d-42c9-8550-3072fbb6ddef and d057cc3d-1bcf-4a71-9c83-bd0e9ab1a94e). The separate host failures were
  recorded in 05fdb9ab-fe16-4882-8acb-2ef2ea7c8aab and 8c92f126-fad0-4536-bbec-6583f7f8fe2d, then
  a6d56438-d095-4530-93cb-6da4b40b9947 and bf08e2b0-abe7-4c35-9d1b-5537db292d45.

### Review

Opus High reviewed each PR. Fixes included reading the retry state before taking the conversation snapshot and
preserving the last systemd answer when no time remains for another query. The whole-stack spec review found a missing
link to the CLI validation rule and a duplicated rule in a test comment. A fresh delta review verified both corrections.
Antigravity's Gemini 4 Neon High review led to six wording fixes, verified locally against the rules and with the final
Linux tests.
