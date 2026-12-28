# The new macOS socket test times out when the resolved temporary directory contains consecutive spaces

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A developer using a temporary folder with two consecutive spaces in its path gets a failing cleanup test even when the
host is present.

## Details

### Source from `maintenance/l5`

Change under review: 12db0365177f1df9ed56ae3e675e0487c82f5fc7

Location: `crates/farhelm-teststate/src/hosts.rs:716`

The new fixture at crates/farhelm-teststate/src/hosts.rs:716-734 uses the system temporary directory and passes its
canonical path verbatim to the shell. At 357-373 the macOS reader keeps those spaces in the expected suffix but splits
and rejoins the entire command with single spaces. No reconstructed command can contain that suffix, so the direct-path
premise at 735-746 times out before the symlink assertion. This resolves the lead for the new test specifically. Normal
run directories use the short root in crates/farhelm-teststate/src/lib.rs:64,669-671. Use
tempfile::tempdir_in(crate::TMP_ROOT) for this socket fixture or preserve the command tail when parsing the two numeric
fields.

Suggested bucket: other, test-only failure under an unusual temporary directory choice. Confidence: confirmed by source
for that path condition, no runtime observation.

Possible cover: none

Proposed drop: none
