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

### Landing

#### What else landed

This plan was the only one in its round. Since it branched, main gained the dictation cancel hint (voice-cancel-hint),
which changes which keys the desktop app consumes while you hold the dictation key. The landing monitor and a separate
reviewer each read the two changes against each other and found no interaction. An open voice recording still holds off
idle suspension. The cancel hint consumes a key only while a dictation recording is held, and dictation never records
into an extra shell tab, so typing in a shell tab still resets the timer. Neither change bumped a database schema, and
only this plan bumped the protocol, so nothing needed renumbering. The rebase's one conflict was in the record of your
confirmed decisions, where both plans added an entry at the top; the landing kept both. Otherwise the change landed as
the executor delivered it.

#### The landing's spec review

It ran, because main had gained code since the plan branched, and was split across four reviewers. Three found nothing
that needed fixing; their optional suggestions are listed under the fixes below. The fourth found that the warning you
asked for in Settings → Hosts (that a command in an extra shell tab can pause until you resume the sandbox) was not yet
required by the rules, even though the app shows it and a test checks it. Two follow-up reviewers then checked the
landing's fixes, and both found that the record of your decision left the warning out.

#### Fixes the landing made

- The rule on status and suspension (R-0AT2H) now requires that Settings → Hosts warns that a command in an extra shell
  tab can pause until Resume, and the record of your decision now mentions the warning. Without them, a later edit could
  drop the warning without anyone seeing it was your decision. The rule change was verified by the two follow-up
  reviewers. The one-sentence record change, which both of them proposed, was applied without a further review.
- Reviewers' optional suggestions folded in: the automatic suspension rule now names "extra shell tabs" instead of
  "those tabs", two code comments cite the rules they explain, and the rule on reading old cached session rows lists the
  plan's new test that they still load. Verified by the same follow-up reviewers.

#### Left for later

- One reviewer suggested that the Settings help sentence "Even a quiet foreground command pauses until you resume the
  sandbox" say "there", because read alone it could seem to cover a main shell session too. The landing left it, because
  changing on-screen text at landing needs a new wording review and new screenshots, and the sentence follows one about
  extra shell tabs.
- Carried forward from the executor: the Tensorlake guide still says Farhelm never suspends a sandbox automatically, and
  says nothing about the risk to commands running in extra shell tabs. Code plans may not edit docs pages, so this waits
  for the next docs refresh. Only this report records it; no docs note was added.

#### Checks

Checks run now, on the plan rebased onto the latest main. Three revisions appear below: 9307cbf2 is the rebased plan,
290fb70b adds the landing's first fixes (rule text, two code comments and one test link), and 1d1179f0, which landed,
adds the one-sentence decision record. Between 9307cbf2 and 1d1179f0 the Rust code changed only in two doc comments, so
every run below still covers what landed.

- On an arm64 Linux test machine, at 9307cbf2: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed,
  which also compiles every end-to-end and integration target against the narrower tab type. The end-to-end tab
  selection from the validation inventory plus the older-peer refusal,
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e` filtered to the terminal tab tests and
  `a_peer_one_protocol_version_behind_is_refused_before_it_can_attach`, passed 26 tests (run
  f980522a-6895-4341-8188-7f4e7e21b2a2).
- On the same machine, the whole protocol, supervisor, helm and desktop app library suites,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-supervisor -p farhelm-helm -p farhelm-gui --lib`, were run
  because the executor had run filtered selections. The first attempt (run 0dc2b99b-09a3-4a3f-8eba-df1c3fb00d8d, at
  9307cbf2) failed in the helm's real SSH provisioning test: it installs the previously built `farhelm` binary, which a
  library-only run does not rebuild, and that binary still spoke protocol 110, so the hello was refused. The run stopped
  there. That failure came from the stale binary, not from the product; the run is kept. After
  `cargo build --locked -p farhelm --bin farhelm`, the rerun at 290fb70b passed 9540 of 9541 tests (run
  016ae463-f037-4915-8ba5-50f48ff1fbd5), the provisioning test included. 19 tests were skipped, all ignored by design:
  the screenshot comparisons, fixture and image writers and cost measurements, which run only on request, four helper
  processes other launch tests start, and two macOS-only provisioning cases.
- The one failure was a supervisor checkout teardown test,
  `service::teardown::tests::existing_create_before_last_reference_delete_preserves_the_checkout`, which hit its
  10-second limit during that heavily loaded run. This plan does not touch checkout teardown. Run alone at 1d1179f0, it
  passed in all ten recorded runs, in about 0.15 seconds each (the first e8db96ac-2ee5-4917-bb70-329b39da5ce9, the last
  01fd608c-7198-422f-8f77-9a5edb68054b). One failure under load is not enough to record it as a flake, so the failed run
  is kept and the landing went ahead.
- On the landing machine, at 9307cbf2: `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter (319 delays, none without a reason), `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/spec-for check` (no errors) and `dprint check` on every
  changed Markdown file passed. After the landing's fixes: `cargo fmt --all --check`, `dprint check` on the edited files
  and `python3 -B scripts/spec-for check` (no errors, no new warnings) passed again.

Reused from the executor: the screenshot evidence for the two changed Settings → Hosts pictures (render run
6d74d115-3043-402a-8804-60aa06d1f5fb, at the executor's 4fa25dd4). Main's only code change since then, the dictation
cancel hint, changed only the voice screenshots, and the landing changed no on-screen text.

Skipped: the whole workspace and end-to-end battery beyond the tab and protocol selections, because the clippy build,
the four library suites and those selections cover every changed module and the wire change; a macOS run, because the
change has no macOS-only code; and the full screenshot comparison, because the two plans changed different screenshots.
On-demand CI was not run; landing does not require it.
