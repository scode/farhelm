# Spec ambiguity over whether a secondary login counts as reaching a different account

Reviewed commit: 99390b724219f431ee05c0b40378578c128228eb

## TLDR

A check can reach two accounts and deliberately retain an earlier logout warning, despite wording that appears to
promise it will disappear.

## Details

Review environment-2/l3 at 99390b724219f431ee05c0b40378578c128228eb

Revised after reading the second half of a_lingering_read_from_another_login_cannot_authorize_a_warning in
crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs:405–427. It explicitly expects retention on this
sequence. crates/farhelm-helm/src/environment/podman_probe.rs:2735–2758 discards the optional reading for B, uses
mandatory A and retains A's previous command as unverified at :1264–1280 and :2192.
CONTRACT/environments-containers.md:295–297 R-8A4M7 says “no check since then found it on or reached another machine or
account.” Clarify that only the required identity check counts if the tested behavior is intended. No change to the
button target.

Suggested bucket: other, spec ambiguity only. Confidence: confirmed source and test expectation, literal wording broader
than test.

Possible coverage: R-1PB86 preserves unreadable checks.
