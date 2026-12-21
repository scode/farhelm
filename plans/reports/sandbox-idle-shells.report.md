# Idle suspension and extra shell tabs

## What this was about

A loop left running in an extra shell tab could keep a connected Tensorlake sandbox billing indefinitely. So could a
supervisor that couldn't tell whether the tab had a job. As agreed, Farhelm now ignores both cases for idle suspension
on standalone and session-owned sandboxes. It no longer needs Linux child lists for this check.

## Things you should know

Even a foreground command that prints output can freeze until you resume the sandbox yourself. Settings → Hosts warns
about this and about snapshot storage charges. Typing in that tab still resets the timer. If a command needs to run
unattended, you can turn off connected auto-suspend. Tensorlake's own disconnected timeouts still apply.

The default is still 30 minutes. Farhelm checks the whole host again with a fresh, complete listing. Running and Unknown
still keep it awake, including for a main shell session. Waiting agents and zero sessions allow suspension. Recording,
uploads, pending approvals on the asking host and host operations still hold off suspension. The full interval starts
over when activity ends. Manual Suspend prompts and Podman behavior are unchanged.

The helm and supervisor need matching versions. Protocol 111 drops the job flag and rejects mismatched peers at
connection time. Old cached tab lists still load in order.

## Open questions and possible follow-ups

The Tensorlake guide already says Farhelm never suspends automatically. Correct that in the next docs refresh, including
the risk to running shell commands. The code plan excludes guide edits.

Keep going with Wave 2. This change worked independently of recipe readiness at each place, creation consent and the
launcher's handling of unbuilt recipes. It gives no evidence about which agents are installed on a custom image or who
should authorize installation and credential access. Wait for the remaining Wave 2 results, then plan Wave 3 alone,
separating launcher layout and setup links from template and CLI placement. Defer the broader Settings redesign until
the launcher's setup and agent choices are settled.

## PRs

- [#5879](https://github.com/scode/farhelm/pull/5879/changes) lets idle sandboxes suspend with commands running in extra
  shell tabs.

## Checks run, reused and skipped

Recorded Linux runs used four nextest slots and no retries. No runtime skips appeared.

- At `5d6e5f8b`, `cargo nextest run -p farhelm-gui --lib -E 'test(idle_auto_suspend)'` passed all three Settings tests,
  including search and accessible help (`fb902958-3276-492c-8e85-654f162f7d28`).
  `python3 scripts/check-gui-goldens.py --update` passed at `4fa25dd4` (`6d74d115-3043-402a-8804-60aa06d1f5fb`). Only
  the two inspected Hosts images changed. Publishing those references was the only subsequent change.
- Reused the implementation checks from before the final comment, spec links and Settings copy edits.
  `cargo nextest run -p farhelm-helm -p farhelm-supervisor --lib` with focused filters passed 27 tests
  (`9f1c72ef-bc51-496b-888f-1a1d6a3f2888`) covering live checks, mixed statuses, resets, voice, cached tabs, HTTP and
  refresh hints. The working tree on `d48b7b0e` had the implementation that went into `d80816f5`. Only a comment changed
  subsequently in those paths.
- At `a8a341f5`, the filtered `cargo nextest run -p farhelm --test e2e` rejected an older peer
  (`1542456c-9896-451a-99c5-0f7bc31c1acd`). The selected proto, supervisor and GUI library run
  (`dde48d84-dd32-4981-91ec-08b02084bb0f`) passed 566 tests, including a real job with no row change or hint. Three
  deletion tests involving unreadable or stalled hosts left four fixtures for cleanup retry. The harness couldn't
  confirm shutdown. Reused the unaffected coverage because only the manager comment and Settings text, assertions and
  images changed since then. Rechecked the changed text above.
- The recorder summary covered all 11 attempts. Five interrupted builds or waits ended with status 143 and provided no
  pass evidence. These were the initial render (`25deefc4-1696-44b1-bd7f-bb014a65b24f`), two library runs
  (`7c13faee-fb9d-4fd2-b54e-84f2ce4d873a`, `eea82d68-c262-41f4-8be8-f7250ab7ce26`) and two mismatch runs
  (`54acf8ab-f302-4c4a-8d7a-d3ad2f9b009b`, `af75a7d2-ce43-4fdf-b64a-97a6c9820e82`). An earlier successful render
  (`dd782681-51e9-4dae-b20d-efaaf93dca5d`) predates the wording fix.
- At the tip, `cargo fmt --all -- --check`, `python -B scripts/check-test-sleeps.py`,
  `python3 -B scripts/spec-for check`, `dprint check` on changed Markdown, `python3 scripts/check-agents-md.py`,
  `python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format` passed. No spec warnings
  named the final corrections. Reused `cargo clippy --all-targets -- -D warnings` from integration because the remaining
  Rust edits only changed help, matching text assertions and a comment. The instruction check warned about an archived
  citation. Skipped the full workspace and macOS runs because the selected Linux checks exercise the changed boundaries.
  No live provider spend or install work.

The three earlier nextest selections under the recorder were

```sh
cargo nextest run -p farhelm-helm -p farhelm-supervisor --lib -E 'test(auto_suspend) | test(term_ws_with_tab_and_lease) | test(raw_unknown_breaks_idle) | test(cached_tabs_survive) | test(only_counted_input) | test(get_session_passes_a_non_empty_tabs) | test(session_list_body_serializes) | test(tab_opened_reply) | test(open_tab_happy) | test(voice_recording_blocks_idle) | test(a_periodic_refresh_replaces) | test(a_hint_refreshes_at_once) | test(http_contract_tests) | test(service::hints::) | test(restart_window)'
cargo nextest run -p farhelm --test e2e -E 'test(a_peer_one_protocol_version_behind_is_refused_before_it_can_attach)'
cargo nextest run -p farhelm-proto -p farhelm-supervisor -p farhelm-gui --lib -E 'package(farhelm-proto) | test(host_terminals::) | test(host_tabs::) | test(service::listing::) | test(procs::) | test(idle_auto_suspend) | test(an_ended_direct_agents_error_row_takes_the_ended_agent_consents) | test(session_list_hint)'
```

## Review gate

Opus 5.5 High found no correctness issues. Added the suggested links from the rule to the shell job and typing tests.
All four spec reviewers covered the single PR and whole stack at `a8a341f5`. Reviewed, then corrected locally. The helm
comment now describes receipt of a hint because delivery can be delayed. Gemini 4 Neon High flagged one wording issue.
The warning covers all extra-tab commands and uses “resume” without assuming the button label. Verified both corrections
locally. No new rules were routed.
