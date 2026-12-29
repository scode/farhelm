# The attention test passes if the new warning never triggers its own arrival cue

Reviewed commit: bbf7aa772daef14a0b0147c505b7eefcf0246ab4

## TLDR

A regression that silently drops the flash when setup finishes with a warning can pass the test named for that cue.

## Details

Review hosts-7/l11 at bbf7aa772daef14a0b0147c505b7eefcf0246ab4

Static check. crates/gui/farhelm-gui/src/session_list/attention/tests.rs:413–445 starts with persisted already present,
where silence is mandatory. Only setup_or_update changes to true after the baseline. Dropping the persisted mapping at
attention.rs:195 leaves the initial empty result and subsequent failure cue unchanged (attention.rs:444–475). The final
assertion checks stored words, not a new cue. Keep the existing restoration check and separately use a quiet baseline,
add only the saved warning and require exactly one cue followed by silence. Also assert the actual edge predicate for
R-XJVWX, which cites this test at CONTRACT/hosts-ui.md:879–881.

Suggested bucket: other, regression coverage only. Confidence: confirmed by source.

Possible coverage: R-H9CKS explains why restoring is quiet, R-GE1TY requires new arrivals.
