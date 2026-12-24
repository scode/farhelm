# No test covers the check that an approved agent request's own connection is still live

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that an approval is not used once the host that asked for it has been disconnected or replaced. The
last check that enforces this for create, clone, rename, stop, restart, delete, template changes and host edits could be
removed and no test would fail.

## Details

Bucket: `other`. Missing coverage of a consent check; the shipped check is present.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-2/f3`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/farhelm-helm/src/agent_requests.rs:7261`

R-XC261 (`crates/farhelm-helm/src/approvals/CONTRACT.md:178`) says that after an Ok from the approval wait the caller
still rechecks that the origin is live before acting. It is enforced by two tests, with no `review`. The recheck is
`agent_requests.rs:3199-3204` in approved(), shared by those verbs. Neither cited test reaches it:
`a_superseded_connection_is_refused` (`agent_requests.rs:7182`) sends a Hosts request with a wrong connection id and is
refused by the entry check at `agent_requests.rs:483`; `a_withdrawn_connection_never_delivers_its_parked_answer`
(`agent_requests.rs:7261`) replaces the production handler with a stub answering Hosts, so approved() never runs.
Related tests cover other checks: `approvals.rs:2436` takes the origin down before answering and is refused by the
answer route (`approvals.rs:890`, Always allow only) and by the wait loop (`approvals.rs:575`);
`host_add_origin_loss_before_receipt_refuses_both_sides` (`agent_requests.rs:18430`) covers host add's separate check at
`agent_requests.rs:3757`; `agent_create_keeps_the_approved_connection_through_dispatch` (`agent_requests.rs:12397`)
replaces the target and asserts that the origin stayed live. The review searched `agent_requests.rs`, `approvals.rs`,
`sessions_tests.rs` and `ntfy_tests.rs` for tests that drop a connection and found none that loses the origin after
Allow on an approved() verb.

The recheck is not redundant: a plain Allow is accepted without a liveness check (`approvals.rs:793-801`), and the wait
loop breaks on an answer before its own origin check (`approvals.rs:568-578`), so an answer that arrives together with
the connection loss reaches the caller as Ok. The product code is correct today; this is a test gap.

Verify: remove `agent_requests.rs:3199-3204` in thought and trace each cited test.

Fix: gate an approved cross-host verb between the Allow and the recheck, as the host-add test does, drop the origin, and
assert the origin-gone refusal with nothing sent to the target; then cite it from R-XC261 and R-YB868.

Confidence: confirmed from source; no test was run or mutated.

The missing test for an agent's Stop whose target reconnects while the card waits is a gap of the same kind.
