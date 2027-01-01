# Combined recipe cleanup errors can leave the second machine’s output under the first machine’s name

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When deleting a recipe fails on two container hosts, the second host's explanation can appear under the first host's
name with no indication that a second machine failed.

## Details

Review report recipes-1/l7 on 3b5a660dd1e638fcba2fc8b38f8888eed7997ccd

In crates/farhelm-helm/src/environment/podman/build.rs:1184-1227 each failure gets its display name, but 1230-1237
excerpts the joined text again. environment/podman_probe.rs:2426-2428,2450-2460 keeps only the first 256 and last 2000
characters. For two failed image lookups with over 256 characters in the first report and 2000 characters of stderr in
the second (environment/podman.rs:370-390, environment/podman_probe.rs:2464-2471, tensorlake/shell.rs:27,195-213),
neither the second label nor the separator survives. environment/mod.rs:1113-1128 adds provider names only. R-GR406's
new display-name promise therefore fails even with two machines. The combined bound predates this patch. Budget excerpts
per host with labels intact, counting omitted hosts if necessary. Check a multi-place refusal with distinct aliases and
long independent reasons.

Suggested bucket: other, misleading diagnostics, no changed deletion authority. Confidence: confirmed by source.

Possible cover: R-GR406, no multi-host exception.

Proposed drop: none.
