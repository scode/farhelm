# Public upload API still opens local files with non-UTF-8 paths despite the widened refusal contract

Reviewed commit: 068ebd9d7d5668a89522b7c563cc94bdec163bc7

## TLDR

The desktop checks dropped files, but a caller of the client library can still attach a file from an unsupported folder
without a refusal.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l19` at `crates/farhelm-helm-client/src/transfers.rs:750`.

Commit `068ebd9d7d5668a89522b7c563cc94bdec163bc7` (new explicit scope of R-039HR, pre-existing client behavior)

CONTRACT/global.md:78-79,307-312 requires every surface to refuse this case.
crates/farhelm-helm-client/src/transfers.rs:240-258 accepts PathBuf separately from the proposed name. At :750-752 and
:1025-1032 it reaches metadata and open without utf8_path. The test at src/transfers/tests.rs:1079-1089 exercises
configuration transfers. Compare the GUI gate at crates/gui/farhelm-gui/src/terminal/attachments.rs:923-933. Apply
utf8_path before opening the upload source and include upload in the client refusal test.

Suggested bucket: other, API contract only. No bypass of the GUI gate demonstrated.

Confidence: confirmed by source.

Possible cover: R-039HR.

Proposed drop: none.
