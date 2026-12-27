# Mac Quit test expects the wrong failure after staging cleanup

Reviewed commit: 9b4974773b40de3535e9f7964984376befedcd18

## TLDR

The test for closing the app during a download will fail on macOS even when no unfinished file survives.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/l3` at `crates/farhelm-helm/src/downloads.rs:635-636`.

crates/farhelm-helm/src/downloads.rs:620-625 joins cleanup, which deletes both registered staging directories (36-42,
330-332) including the late save. At 635-636 the test requires “quitting”, but publish calls mark by pathname at 386
before checking for Quit at 399-406. On macOS setxattr (472-481) fails for the removed path. Trace this order to verify.
Use an injected no-op mark for the late lock check or assert refusal and absence without requiring a specific first
error.

Suggested bucket: other, test only.

Confidence: confirmed by source, not executed.

Possible cover: none

Proposed drop: none
