# A later image failure suppresses container names already known to block recipe deletion

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When two images on one machine have different cleanup problems, Delete can omit the containers the user needs to remove
before retrying.

## Details

Review report recipes-1/l4 on 3b5a660dd1e638fcba2fc8b38f8888eed7997ccd

In crates/farhelm-helm/src/environment/podman/build.rs:1191-1195 both current and prepared images can enter the
retirement list. Trace the first with users at 1101-1113, then a failed lookup or changed ownership on the second at
1067-1073. The early error discards the first image's collected names. The caller's ? bypasses 1196-1205, so 1216-1237
reports only the later error, contrary to R-GR406. Keep a bounded per-place list available to the caller on error and
include it alongside the original reason, preserving capture confirmation handling. Review the two-image case in
podman/failure_tests.rs:2356 onward with a second lookup failure instead of two successful listings.

Suggested bucket: other, incomplete diagnostics with ownership retained. Confidence: confirmed by source.

Possible cover: R-GR406 requires the list, no mixed-failure exception.

Proposed drop: none.
