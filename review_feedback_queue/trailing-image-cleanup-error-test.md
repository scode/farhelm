# The image cleanup test accepts an unrelated failure as the later image’s error

Reviewed commit: 1fd1c0967a13aa29f3c938f89e1af5e9f0b54818

## TLDR

The test can pass even if cleanup hides why the second image was left on the host.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l29` at `crates/farhelm-helm/src/environment/podman/tests.rs:1143-1152`.

At crates/farhelm-helm/src/environment/podman/tests.rs:1126-1128 the test promises that the second image’s error wins.
It injects a different owner at 1143 but only excludes the typed missing-capture error at 1145-1149. Replacing the later
ownership error with a generic cleanup failure would preserve both retired entries and the absent tag, pass that
negative check, and leave the subsequent successful-removal case at 1154-1166 untouched. Compare
environment/podman/build.rs:974-979 with the assertions. Check the ownership-label diagnostic in the returned chain in
addition to the type check. The production path currently returns the right error. Source only.

Suggested bucket: other, a regression-test blind spot.

Confidence: confirmed.

Possible cover: none.

Proposed drop: none.
