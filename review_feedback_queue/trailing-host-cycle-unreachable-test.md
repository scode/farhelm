# Host cycling test does not pin the unreachable-host premise

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test could keep passing after the shared host fixture stops exercising the promise that typing can find an
unreachable host.

## Details

Review report menus-1/f3 on a13308fc7a0988d0df44904a6786e03eeee5252b

crates/gui/farhelm-gui/src/launcher/view_tests.rs:37–58 loads hosts by positional index. At 6810–6827 the helper changes
names but never checks phases. At 6915–6923 the test checks selection by id.
crates/farhelm-helm/http-contract/host-list.json currently gives #2 connecting and #3 unreachable-reprobing. Changing #3
to connected leaves the asserted selections unchanged. Pin or assert the relevant phases before the opening key, as
required by the fixture premise checklist. This test is cited by R-VEBV5.

Suggested bucket: other, test evidence only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
