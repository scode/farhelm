# The post-rename test bypasses the failure reply it claims to check

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression returning the pre-move folder to the user would leave the new post-move assertion green.

## Details

Review report trash-1/f1 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8

crates/farhelm-supervisor/src/checkout_trash.rs:1745-1775 promises coverage of both reply and verifier. It calls
retire_archive directly and computes the location from current itself. The production choice between row and current at
:876 is outside that call. Inspect the dependencies of those assertions. Reading the original row at :876 would leave
both assertions unchanged. Exercise the batch error path with the same controlled substitution at the rename boundary
and assert the returned issue path, retaining the verifier checks.

Suggested bucket: other, missing diagnostic regression coverage. Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none
