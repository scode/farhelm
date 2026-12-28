### What this was about

When Farhelm couldn't reopen a chat, users could see technical details about saved data or a process without knowing
whether an update would help. Some errors suggested Delete without saying what would be lost. You chose to distinguish
an agent that belongs to another session from one Farhelm can't identify, and to include the shared Delete advice even
when another kind of session uses it.

### Things you should know

Opening a chat or a terminal, stopping an agent and restarting a session now explain the failure for that action. A
missing save here says nothing about copies elsewhere. Farhelm distinguishes it from an unreadable save and from a save
or process identity that requires an update. The supervisor keeps version numbers and diagnostic details in its log
without quoting the conversation.

If a failed start leaves a process behind, a second attempt to reach it can fail for a different reason. Farhelm keeps
an earlier ownership refusal so that a later connection failure can't suggest Delete for somebody else's process. This
changes the explanation only. The same checks still decide what Farhelm may stop or delete.

Deleting one session removes its Farhelm history. Removing the whole sandbox or container from Hosts also removes the
other sessions, their history and every file in that environment. Farhelm now explains the loss before recommending
either action. It makes no promise that the agent has a separate copy.

### Open questions and possible follow-ups

The test delay checker reads up to 64 MiB of Rust source. At this revision only 109 bytes remain. I recommend raising
that limit or changing how the checker reads files in a separate tooling change. Changing the check itself was outside
this wording plan.

### PRs

- [#7130](https://github.com/scode/farhelm/pull/7130/changes) explains chat recovery failures and what Delete removes.

### Checks run, reused and skipped

- Ran Linux nextest through the test recorder. The initial runtime selection passed 308 tests at `dbb16244`
  (`0c716e4e-08b8-44dc-9c7b-c7e78b4d47b8`). At `1d3c0048` the combined selection passed 662 of 663
  (`5d81d090-cde8-4f22-9597-5cd6f81b052c`). One failed-start test still expected a process ID in the message. It now
  checks the plain explanation. The ID stays in diagnostics. The isolated test passed at `e9dcfb11`
  (`19583505-14d0-4cfa-ab46-5041312d2b26`).
- The corrected combined run passed all 664 selected tests at `1e5ca988` (`6d4191c3-465f-4782-855e-72ae6b3e9ea7`). Used
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm --lib --test e2e` with filters for chat
  recovery, saved conversations, failed starts, host terminals, environment deletion and five end-to-end cases. No
  runtime skips.
- Ran the supervisor's Codex, checkpoint and runtime tests at `47946f8c`, the tree of `73f49fb4`. All 445 passed
  (`ff40a50a-0ece-4664-96de-cfd11de8a4c9`). After adding a check that the original save loads, reran the privacy test at
  `a07462af`, the tree of `34188d3c`. It passed (`e05b5d76-72c0-41db-8e3f-cdf15090a124`).
- Reran the combined selection after the wording review at `11c3e4f7`. All 664 passed
  (`5099ce65-22e3-4a34-9b41-7ae98609c8ce`). After a punctuation fix and stronger checks for unwanted advice, reran the
  199 affected supervisor tests at `8a816a4b`. All passed (`2bc45624-f98b-4fef-a2de-b76701a6f0e9`). Reused those results
  for the final change, which extends only the protocol error test. That test passed at `3b76b33b`
  (`53ddb247-19d1-4122-806f-0e3499d8c2e8`).
- Formatting, diff, changelog, instruction, test delay and spec checks passed. The spec check reported 370 existing
  warnings. Skipped live agents and desktop tests because the supervisor and helm assemble the messages and the app
  controls are unchanged.

<details>
<summary>Recorded nextest selections</summary>

```sh
: 'Initial'
cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm --lib -E 'test(direct_agent::runtime::) | test(direct_agent::checkpoint::) | test(a_restore_refuses_unbounded_counters_and_identifiers) | test(environment_delete_points_to_hosts_instead_of_offering_force)'

: 'Rollback'
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(a_rollback_ends_an_agent_host_whose_child_it_cannot_read)'

: 'Combined'
cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm --lib --test e2e -E 'test(direct_agent::runtime::) | test(direct_agent::checkpoint::) | test(a_restore_refuses_unbounded_counters_and_identifiers) | test(environment_delete_points_to_hosts_instead_of_offering_force) | test(core::tests::direct_agents::) | test(core::tests::failed_creates::) | test(core::tests::host_terminals::) | test(service::session_hosts::) | test(core::direct_agents::) | test(stop_refuses_an_unconfirmed_start_and_leaves_it_for_delete) | test(a_stopped_recorded_host_is_guarded_and_then_signalled) | test(a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered) | test(a_tab_with_a_damaged_record_names_it_and_explains_how_to_delete) | test(a_tab_runtime_that_becomes_unreadable_is_untold_and_deleted)'

: 'Codex'
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(direct_agent::checkpoint::) | test(direct_agent::codex::) | test(direct_agent::runtime::)'

: 'Privacy'
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(checkpoint_diagnostics_keep_positions_without_quoting_input)'

: 'Failed starts and recovery'
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(core::tests::failed_creates::) | test(stop_names_the_ways_out_for_a_host_the_runtime_stopped_retrying) | test(a_reload_leaves_a_direct_agent_unavailable_while_its_socket_directory_is_refused) | test(core::tests::direct_agents::)'

: 'Protocol'
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(host_refusals_keep_the_code_without_the_peers_message)'
```

</details>

### Review gate

Independent code review caught the stale process ID assertion and missing advice for New terminal and failed starts. The
reviewer verified the corrections.

The whole-plan spec review found that the Codex decoder dropped the error category. It now logs the category without
private text. The review also identified two test comments that needed references. Three fresh reviewers verified the
corrections. I checked the additional test assertion and a more precise reference locally.

The wording review identified 11 issues in the assembled messages. I addressed all 11, including repeated warnings,
unclear references to the agent's own copy and protocol codes that could reach users. A second independent delta review
verified the revised messages and diagnostics. I checked the last two protocol examples locally.
