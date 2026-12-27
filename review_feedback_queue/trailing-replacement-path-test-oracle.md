# Stopped-host test derives the expected replacement path from the very lookup it should check

Reviewed commit: 33df30317d3a2a8049fdba28b86fecfd8eb453c5

## TLDR

The test can pass if Update checks a different file from the one it will replace.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/f5` at `crates/farhelm-helm/src/provisioning.rs:5266–5286`.

Source only. The test takes the second asked_programs value, checks only that it is absolute and plants the newer
version at that observed path. The fixture at provisioning.rs:818–832 returns the newer version for exactly that path. A
consistent wrong absolute path during planning and confirmation therefore still refuses as expected. Assert that the
path equals planned.plan.farhelm_path and plant the newer version there independently. service.rs:2182–2188,3672–3678
currently supply the planned path.

Suggested bucket: other, test coverage.

Confidence: confirmed.

Possible cover: none.

Proposed drop: none.
