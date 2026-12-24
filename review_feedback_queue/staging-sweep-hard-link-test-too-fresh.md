# The staged-release sweep test keeps its hard link for being new, not for being shared

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm cleans up old leftovers from staged release files, it is meant to leave alone any file that also exists
under another name, since it may be the user's. The test for that would still pass if the rule were removed.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today. A wrongly swept hard link would lose
one name, not the file's contents.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-6/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:16489`

`directory_payloads_sweeps_only_idle_farhelm_staging_files` (`provisioning.rs:16441`) gives only the `stale` file an old
modification time. The matching hard link (16489), symlink (16483) and directory (16477) are created during the test, so
they are seconds old. `prune_stale_staging` (`crates/farhelm-helm/src/provisioning/payloads.rs:392`) skips anything
younger than one hour (`payloads.rs:52`) as its last check, after the file-type check and the link-count check
(`payloads.rs:413`). With the link-count check deleted, the hard link is still kept by its age, and the assertion at
`provisioning.rs:16532` ('a matching hard link is not removed as if it were exclusively owned') still passes. The same
holds for the file-type check and the symlink (16528). The directory would survive in any case, because `remove_file`
cannot remove one. No other test calls this sweep with such entries: the only caller is `begin_materialization`, and the
staging prefix appears in no other test.

How to verify by reading: remove `payloads.rs:413`'s check and follow each entry through the age check.

Fix: give the hard link and the symlink an old modification time as well (for the symlink, its own, not its target's),
keeping `young` as the only fresh entry.

Confidence: confirmed from source.
