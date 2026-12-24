# A Codex test asserts that Resume survived a refusal before the refusal has happened

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

one test step claims to show that Resume survives a refused report, but does not wait for the refusal. The same test has
already shown it properly, so nothing is left unchecked.

## Details

Bucket: `other`. A redundant, badly timed test assertion; nothing is left unchecked.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The reviewer proposed dropping this as redundant: the gated step of the same test asserts
the property at `codex_identity.rs:1387-1391`. No spec rule, filter, plan or queue item covers it, so it is not a drop
under the recording rules. Triage may want to discard it.

Location: `crates/farhelm/tests/e2e/codex_identity.rs:1469`.

`codex_identity.rs:1447-1473` rewrites B's record, sends compact, waits only for the fixture's CODEX-COMPACT marker and
asserts the offer. The hook only saves a file; the supervisor judges it on a watch event or its two-second ticker, so
the assertion can run first. The Restart that follows is refused for the changed record either way. The gated step at
1337-1391 uses `assert_hook_reply_since` for the refusal 'Codex record changed its persistent thread identity' and then
asserts Resume. That gated step changes the record before it is read, too: `codex_report_gate` runs before the capture
claim and before locator.verify() (`crates/farhelm-supervisor/src/service/core/vendor/codex.rs:110-123`, 214-221).
Verify by reading.

Fix: take a hook-log offset and call `assert_hook_reply_since` here too, or delete the assertion.

Reviewer's suggested bucket: other.

Confidence: confirmed from source; not executed.

Possible cover: the gated step of the same test.
