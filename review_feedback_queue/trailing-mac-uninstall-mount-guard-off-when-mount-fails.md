# Mac uninstall skips its nested-mount guard when the mount table cannot be read, and only the detail says so

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Uninstall on a Mac removes Farhelm's lib directory after checking that nothing is mounted inside it. If reading the
mount table fails, the check reports no mounts and removal goes ahead, so a filesystem mounted inside that directory
could have its contents deleted. The rule's summary (R-KKKEH) mentions only a different, narrower gap; the failed-read
case appears only as a description in its detail, with no acceptance or reason, right next to the Linux rule (R-2JS9V)
that refuses in the same situation.

## Details

Bucket: `highest`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### Mac uninstall mount-guard summary omits that an unreadable mount table disables the guard.

Reviewer record `m06/f1` (finding); location: crates/farhelm-helm/src/provisioning/CONTRACT.md:412.

Code confirms the fail-open: macos.rs:373 `if mount_table=$(LC_ALL=C mount 2>/dev/null); then :; else return 0; fi`,
with the test mount_guard_ignores_a_failed_mount_read (macos.rs:1051) asserting that even partial output from a failed
`mount` is discarded. Migration is faithful: the frozen spec-lore/frozen/SPEC_impl.md I0775.2 (lines 8739-8744) carries
the same sentence, and there too the 'therefore goes undetected' consequence names only the ambiguous case. The summary
is arguably entailed ('best effort', 'rejects only a mount read unambiguously'), but the charter asks that an exception
reversing a decision be named in the summary line, and the adjacent R-2JS9V summary makes the read-failure refusal the
salient Linux decision. A reader skimming summaries would conclude the Mac's only hole is odd mount names, not that any
failure of `mount` lets uninstall's removal of the lib directory proceed across a nested mount.

Reviewer's suggested bucket: other. The behavior is documented in the detail and code; the error is a summary that
understates a destructive-path gap. It is not highest because the route to data loss needs both a failing `mount` and a
mount nested inside the Farhelm-owned lib dir, and the ownership and canonical-path rules still apply.

Confidence: confirmed (summary and detail text, code at macos.rs:373).

proposed_drop: possibly, if the maintainer reads 'best effort ... rejects only a mount read unambiguously' as naming the
failed-read case.

possible_cover: none known.

### Triage notes

Bucket `highest`, uncertain. The reviewer suggested other (a summary that understates a destructive gap) and proposed a
possible drop if the maintainer reads "best effort" as covering the failed read. The independent drop check disagreed:
macos.rs:373 returns no mounts when `mount` fails, which is a data-loss path, and the detail only describes it. Recorded
as highest because the consequence is deletion of whatever is mounted inside the lib directory; the trigger (a failing
`mount` with a nested mount present) is rare, which is not a reason to lower it. Triage can lower it by accepting the
gap in the rule with its reason, or fix the code to refuse as Linux does.
