# The test that a refused archive keeps Claude's trust reads the config before the worker could remove it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. If a later change made Delete remove Claude's trust for a checkout that Delete left in
place, this test could still pass, depending on timing.

## Details

Bucket: `other`. A timing-dependent test, with no product defect.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-teardown-1/f2`. Source and contract analysis only, unless the text says
otherwise.

claude_trust_survives_a_refused_archive replaces the checkout root so the archive is refused, runs teardown_session, and
then at once reads .claude.json and asserts that hasTrustDialogAccepted is still true (teardown.rs:2444-2469). In
production a trust removal never happens before teardown returns: ids in trust_cleanup whose record holds claude_trust
are pushed to `deferred`, and the vendor edit runs in a detached spawn_blocking worker that owns directory_admission
(teardown.rs, the `if !deferred.is_empty()` block, about 1072-1095). The regression the test names (the Err(skipped) arm
also inserting into trust_cleanup, or an unfiltered retained map) would therefore edit the file after the Delete has
returned, concurrently with the test's read. The only delay before that read is a hook-log unlink and a
reports-directory removal, against a lock directory, a durable config write and an fsync in the worker. The sibling test
claude_trust_cleanup_is_off_reply_path_and_fences_reuse (2385) shows the right wait: it takes
sup.working_copy_operations before reading the config, because the worker holds that guard until it finishes. The
preparation record, which the worker clears, is not checked here either. The late_released path has the same gap:
a_missing_checkout_that_reappears_before_commit_is_released_not_fatal (2637) calls the store directly, so nothing checks
that teardown's trust_cleanup.retain keeps the trust of a folder that reappeared.

How to verify: read the two tests side by side.

Fix: take sup.working_copy_operations.lock() after teardown_session and before reading the config, and also assert that
the preparation record still holds its trust entry.

Confidence: confirmed from source that the read is unsynchronized with the worker; how often the regression would slip
through was not measured.

Possible cover: none. R-TG45F (CONTRACT/harness-claude.md: "An archive refusal leaves the directory and the trust in
place") names this test as one of its two enforcing tests, and the other one covers removal, not the refusal. Its
accepted gap ("removal is best effort") is about removing trust, not keeping it.
