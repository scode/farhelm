# No test deletes a session whose terminal or tab launch record is unreadable

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

if the small file that says which terminal host belongs to a session is damaged or was written by a newer release,
Delete must refuse and keep the session, because the program may still be running. That works today, but nothing would
fail if it broke for ordinary terminals and shell tabs; a session could then be deleted while its program keeps running
with nothing pointing at it.

## Details

Bucket: `other`. A missing check on a path that guards against orphaned processes. The product follows the rule today,
and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-hosts-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-M9NRD` also lists `review` under enforced_by, which admits that its tests are not the
whole enforcement, but it does not accept the gap.

Location: `crates/farhelm-supervisor/src/service/session_hosts.rs:437`.

R-M9NRD (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) says a record Delete cannot read or decode makes
Delete refuse and keep the session. For terminal records, tabs included, that is the `?` on `read_launch_record` in
`Supervisor::session_hosts` (`session_hosts.rs:437-441`). The rule's `enforced_by` names three tests.
`the_launch_record_round_trips_and_refuses_anything_else` (`core/host_launch.rs:1307-1332`) checks only that decode
returns an error. The other two are for directly integrated agents, whose records take the separate branch at
`session_hosts.rs:430-436`; `delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down`
(`core/tests/direct_agents.rs:8330`) does drive a real Delete, but with the agent record header. The one test that
writes an undecodable terminal record, `an_unreadable_launch_record_leaves_its_session_unavailable`
(`core/tests/host_terminals.rs:2339-2385`), drives a reload and an observation pass and never deletes. Searched: writers
of .host files and uses of `tab_host_record_path` in crates/farhelm/tests,
crates/farhelm-supervisor/src/service/core/tests, `core.rs`, `session_hosts.rs` and `teardown.rs`; every other one
writes a valid record, reads one or removes one. `host_terminals.rs`'s and `host_tabs.rs`'s end-to-end Delete tests use
valid records too.

How to verify: change the terminal branch to skip a record that fails to decode; by reading, no test named here covers
that change (not run).

Fix: a Delete test with an undecodable agent record, and one with an undecodable tab record, each with a live host,
asserting the refusal, the kept row and record, and the untouched program.

Reviewer's suggested bucket: other. The product code follows the rule; this is a missing check on a path that guards
against orphaned processes, and no shipped misbehavior is shown.

Confidence: confirmed by source search; nothing was executed.

Possible cover: R-M9NRD's `enforced_by` also lists `review`, which admits the tests are not the whole enforcement.
