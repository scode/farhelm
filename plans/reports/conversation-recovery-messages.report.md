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

### Landing

When Farhelm can't reopen a chat, it now says why in plain words, whether an update would help, and what Delete would
remove.

This landed together with four other plans. #7129 rewords other messages about Delete, and they fit together. Since this
work was built, main had gained the five plans of the previous round (#7114, #7119, #7120, #7123 and #7127), the ten
plans of the round before that (#7098, #7100, #7101, #7104, #7105, #7106, #7108, #7109, #7111 and #7113), the v0.48.2
release notes, changes to how plans are reviewed, planning text and product council records. #7098 adds information
about session tracking to the same code, which these messages don't use. An independent reviewer compared the five plans
with each other and with what main had when this round started. Its one finding was that some tests in #7130 used an
outdated format number, which I fixed. I checked my own later fixes against the other plans myself. The conflicts were
in the TODO list, where I removed only this plan's entry and kept the others, and in a test that #7128 had also changed.
That test now uses the next format number, as described below.

I made three small fixes:

- #7128 adds a new version of the saved chat format. This plan's tests used that number as the example of a chat saved
  by a newer Farhelm, so they no longer tested that case. They now use the next number.
- The messages you see leave out what the agent's helper process says when it refuses a connection, as planned. The plan
  had also dropped that text from the supervisor's log, where it helps find the cause. I put it back in the log only. It
  is one of a few fixed phrases and never quotes the conversation. The report's list of tests names
  `host_refusals_keep_the_code_without_the_peers_message`, which is now `only_logs_get_a_hosts_refusal_code_and_text`.
- One function was used only by tests, which the Rust linter refused. I marked it as test code and corrected the
  comments around it.

The executor had already had the whole change reviewed against the rules. Because of the changed tests, three
independent reviewers together read all of it again here. They found the test numbers and the missing log text. Two
fresh reviewers then checked my fixes. Both found one sentence in a code comment that contradicted the next paragraph. I
corrected that, clarified two more comments and added a check that the new example number still counts as newer. I
checked those locally.

The report says that the test delay checker has only 109 bytes left and recommends raising its limit. That is no longer
true. Main has already raised that limit to 128 MiB. The checker also refuses any single file above 2 MiB, and the
supervisor's largest source file, `service/core.rs`, is now about 900 bytes below that. A plan that adds more than that
has to move something out first. I left that because it is unrelated to these messages. It has no TODO entry, so it
needs one if you want it done ahead of time. I also left three older style warnings, described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor and the protocol with all five plans in place. All 13,910 that ran passed
(`8d30fc68-ef05-4be2-9724-05f33faab7b5`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start. Two of them need a real Mac.

After that I made the fixes in #7122, #7125, #7128 and #7130 and corrected comments in #7131. I then ran every
supervisor unit test on an x86_64 Linux test machine, and all 3,042 passed (`42abf66e-e6bf-4f08-9dfd-4f2ea651548f`). The
desktop interface and terminal grid tests also ran again on the worker with the final code, and all 7,483 passed
(`d2d703f4-5c5a-4b80-a758-dfdebb60bb0f`). The helm and protocol code didn't change after the first run.

I ran the tests for my fixes and their neighbours on an x86_64 test machine, and all 679 passed
(`4840f2d4-1c5e-4145-80c7-637bd4cc08d0`). With each part of the fixes in #7122, #7125 and #7128 taken out in turn, the
test meant to catch it failed, as it should (`85a69c59-a00a-49fa-aa12-fd456f9dc42e`). One of these tests never finished
and was stopped at its time limit, probably because the app kept redrawing. I didn't try this with the fixes in #7130.

Earlier runs of these tests had failures. In the first (`b2c3f148-286f-4980-8814-0a412139bcc0`), one of my new tests had
a mistake in its setup, and the other found the ignored click described in the notes on the link menu (#7125). In the
second (`52633728-8b63-40b6-ae7f-6fa866e851e4`), a check in one of my tests was too strict. A full run on the worker
(`0ea5e6a2-97f9-4b2f-8245-35ed5491ab25`) had started before I corrected the test of the context meter, and only that
test failed. It passes in the later runs.

All 282 command line and end-to-end tests that I selected passed (`cc8621f9-d4da-45ef-a6a7-63964769cb33`). They ran
before my fixes.

The reference screenshots all match on the final code (`b360a6a3-5cf0-44e4-b71e-34fdd492d2ff`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed.

I skipped the remaining end-to-end tests and the installer tests because the unit tests cover the changed parts with
stand-ins for the hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. While I was testing, main gained only planning text and TODO entries. After the last test
runs I changed one code comment in #7122.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
