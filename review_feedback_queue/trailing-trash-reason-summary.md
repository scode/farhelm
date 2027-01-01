# The failure-reason summary omits relative paths and the shortening rule

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

An implementation following the summary could name only the last folder and leave users unable to distinguish multiple
nested mounts with that name.

## Details

Review report trash-1/f6 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8

CONTRACT/checkouts-trash.md:119-121 says “names the file or folder that failed when known.” At :472-475 the rule also
requires naming the entry relative to the checkout, including mount boundaries, and shortening from the front to
preserve the final name and advice. Reporting just “volume” for build/volume would satisfy the summary but fail
crates/farhelm-supervisor/src/checkout_trash.rs:2222-2260. Carry the relative location and shortening requirements in
the summary or explicitly direct readers to those cases in the detail.

Suggested bucket: other, spec routing and future compatibility. Confidence: confirmed by text.

Possible cover: none.

Proposed drop: none
