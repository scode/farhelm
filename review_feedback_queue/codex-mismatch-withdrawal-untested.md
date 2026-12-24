# No Codex test checks that Restart withdraws its offer when the saved conversation is another one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Restart stopped withdrawing its offer for a Codex session whose saved file now belongs to another conversation, the
session list would keep offering a Restart that always refuses, and no test would notice. The product code does this
correctly today; this is a test gap only.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/codex_identity.rs:1494`.

`codex_identity.rs:1440-1508` rewrites B's saved record to the thread id 'replacement-thread' and calls Restart. It
asserts a Conflict refusal (1481-1491), unchanged notifications with the message 'a different persistent conversation
withdraws silently' (1496), and an unchanged generation. It never reads the restart offer or the stored locator after
the refusal. The test then restores the record, sends 'compact' and waits for the offer to be Resume (about 1518), which
an offer that was never withdrawn also satisfies.

R-816JY (`CONTRACT/sessions-restart.md:588`) and R-GPBTV
(`crates/farhelm-supervisor/src/service/core/vendor/INTERNALS.md:192`) require a different conversation to withdraw
Resume. The code does: a mismatch makes CodexLocator::verify return an error with resumable false
(`agent_kind/codex.rs:159-187`), and `verify_codex_resume` (`service/core/vendor/codex.rs:15-60`) stores that locator,
notifying only when the verdict is Ok. A change that returned the refusal for a mismatch before the store write, for
example by widening the early return for read errors, would leave the offer in place and still pass this test.

Other coverage searched: every caller of `verify_report_only_resume` in `service/core.rs` and every rewritten thread id
in the two crates' tests. The Codex cases in `core.rs` cover a valid record, a missing file and a read failure, not a
mismatch. The locator unit test (`agent_kind/codex.rs:912`) checks the error and the locator, not the stored offer. The
missing-file cases share the store write, so breaking the write itself would be caught there; only a mismatch-specific
regression is missed. Grok Build has the equivalent check in `hook_identity.rs`,
`grok_build_rechecks_the_saved_records_before_stopping`.

How to verify: read `codex_identity.rs:1481-1525` and note that nothing between the refusal and the restoring compact
reads the offer.

Fix: after the refusal, assert that `session_snapshot`'s `restart_offer` is NotCaptured. That also makes the later wait
for Resume prove that a new report restores the offer.

Reviewer's suggested bucket: other, because this is a narrow test gap with correct product code.

Confidence: confirmed from source; nothing was run.

Possible cover: none known.
