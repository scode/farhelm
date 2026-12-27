# The reset test checks only one of its two waiting replacements

Reviewed commit: 06452fca3f8465d7b8ee5b34f042f150164aaccd

## TLDR

A stale second form could survive reconnect without failing the regression test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/f2` at `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs:1715`.

Source only. launcher/replace_with_tests.rs:1715-1725 refuses a and e but reconnects with only a and inspects only a.
Clearing notices and dropping just the first form passes. Reconnect with both IDs, close the fresh a form and assert e
opens fresh with no saved edits or error too.

Suggested bucket: other, test coverage only.

Confidence: confirmed.

Possible cover: R-G2CDR.

Proposed drop: none.
