# The test against reading a host's state and connection separately cannot see a split read

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm must read 'is this host connected' and 'the connection to use' in one step. Otherwise an action could be refused
on a working host or sent down a dead connection. The code does this today, but the one test for it runs on a single
thread and would still pass if someone split the read or the write in two.

## Details

Bucket: `other`. Test coverage only; the shipped code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-manager-1/f2`, `helm-manager-4/f2`. Source and contract analysis only,
unless the text says otherwise.

Location: `crates/farhelm-helm/src/manager.rs:16720`

`the_status_pair_is_coherent_across_a_transition` (`manager.rs:16707-16812`) says the pair must hold 'at EVERY instant,
including the instants inside a transition', and names the regression: two separate borrows, with a caller sampling
across a transition. It is declared #[`farhelm_testtrace::test`(`start_paused` = true)] (`manager.rs:16719`). Tokio's
paused clock requires the current-thread runtime. The sampler calls `ConnectionManager::status`, a synchronous function
(`manager.rs:2689-2711`), and the actor publishes inside a synchronous `send_modify` (`publish_refresh`,
`manager.rs:7366-7483`). On one thread the actor runs only when the sampler reaches `yield_now()`.await, so it can never
run between two borrows inside status(). For the same reason, splitting `publish_refresh` into two consecutive watch
sends with no await between them would never be sampled halfway. What the test can catch is a pair left wrong across an
await. The production helm runs a multi-threaded runtime (`Runtime::new`, `crates/farhelm-helm/src/lib.rs:1495`), where
both regressions would be real. This is also the only test the contract names for the rule (R-VDBMV,
`crates/farhelm-helm/src/manager/CONTRACT.md`). The current code is correct: status() takes one borrow and
`publish_refresh` does one `send_modify`.

Verify by reading the attribute and those two functions.

Fix: sample from a second OS thread on a multi-thread runtime while connections are killed and restored, or narrow the
test's claim to pairs left inconsistent between awaits.

The test macro allows `start_paused` only on a current-thread runtime (`crates/farhelm-testtrace/src/lib.rs:1120`). If
the test is not changed, R-VDBMV should at least list `review` as an enforcement too.

Confidence: confirmed by source reading; the test was not run or mutated.
