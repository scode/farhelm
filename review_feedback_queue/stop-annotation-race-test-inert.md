# The test that listing during a Stop cannot erase "stopped by user" no longer creates that race

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a user stops a session, Farhelm should keep saying the user stopped it, even if something notices the exit midway.
The end-to-end test written for that race can no longer create it, because listing sessions no longer records exits.
Other tests do cover the behavior, so a regression would probably be noticed, but not by the test that claims to guard
it.

## Details

Bucket: `other`. A misleading test; other tests cover the behavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/boot_id_durable_outcome.rs:594`.

`a_list_polling_through_a_stop_never_erases_the_annotation` (`boot_id_durable_outcome.rs:594-656`) runs 200 listings
beside a Stop. `list_all` never commits outcomes (`crates/farhelm-supervisor/src/service/listing.rs` docs; R-FGV3A). The
recorder is the ticker, started only by serve (`service/core.rs:8948`), and it wakes as soon as a host reports its
program's exit (`service/ticker.rs:894` onward, `reap_pass`, `observe_entries`). This harness starts no ticker and the
poller never calls `reconcile_for_test`. Coverage found by searching every Rust function that issues a Stop: (1)
`the_shipped_agent_lifecycle_commands_act_through_the_real_helm`
(`crates/farhelm/tests/e2e/agent_listing_real_stack.rs:1943`) runs `farhelm supervisor run`, whose ticker is live, stops
a running session and asserts STOP_ANNOTATION. It does not force or prove the interleaving, and does not check the
stored row. (2) The store's transition table test (`crates/farhelm-supervisor/src/store.rs`, about 8309-8318) asserts
that an exit observed under a pending Stop becomes the annotated exit. (3)
`two_real_hosts_serve_one_merged_list_and_both_are_operable` (`merged_hosts.rs:141`) also stops under live tickers but
asserts only that the request succeeded. No test found forces an observation between Stop's intent and its completion
through the real handler.

How to verify: read those paths.

Fix: have the concurrent task call `reconcile_for_test` in its loop, and correct the docs, which name listing as the
observer. Source conclusion only; nothing was executed.

Reviewer's suggested bucket: other, at the low end.

Confidence: confirmed by source reading.

Possible cover: none. R-V9P78 (`crates/farhelm-supervisor/src/launch/CONTRACT.md`) cites this test as enforcement.
