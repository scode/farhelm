# No test covers an agent's Stop whose target host reconnects while the card waits

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a machine reconnects while the user is deciding on an agent's request to stop a session there, Farhelm must not use
the old approval. The test named as proof is refused earlier, for another reason, so it would still pass if the agent
request path stopped enforcing this.

## Details

Bucket: `other`. Test gap only; the shipped check is present.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-2/f2`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-YART0 lists `review` beside the test, which admits partial test coverage but does not
accept the gap.

Location: `crates/farhelm-helm/src/agent_requests.rs:11166`

R-YART0 (`crates/farhelm-helm/src/approvals/CONTRACT.md:95` and :322) says an agent-requested Stop is refused if its
target connection changed between describing the session and dispatch, and lists
`a_waiting_stop_never_reaches_a_removed_entries_replacement` plus review. That test (`agent_requests.rs:11166-11250`)
removes the registry entry and adds a new one. The old key then fails in `route_active_session`, at the top of
`do_stop_session` (`sessions.rs:3212-3226`), before the connection comparison, and the test asserts NotFound. The
comparison itself refuses with Conflict. So passing None instead of Some(`client.connection_id()`) at
`agent_requests.rs:654-666` leaves this test green. `sessions_tests.rs:2300-2326` checks the comparison inside
`do_stop_session` with a made-up connection ID, but not that the agent handler supplies the described connection. The
review looked at the Stop requests in `agent_requests.rs` and at every `kill_connection`/take_down call there: none
reconnects a Stop's target while its card waits. Delete has such a test
(`agent_delete_refuses_a_target_reconnected_while_approval_waited`, 8734). Production code is correct today.

Fix: add the Stop twin of the Delete test, asserting Conflict with 'Nothing was stopped', and cite it from R-YART0.

Confidence: confirmed from source, not by a mutation run.

Possible cover: R-YART0 also lists 'review' in `enforced_by`, which concedes partial test coverage.
