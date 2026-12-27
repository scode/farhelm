# Session switch regression tests keep the file links alive through download completion

Reviewed commit: 23e5bccaa9747eb5ded4f6ddfc5472e8408f6dc8

## TLDR

A regression that silently stops a download when the session and its file links disappear could pass the new tests.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/f3` at `crates/gui/farhelm-gui/src/terminal/files/tests.rs:2933`.

crates/gui/farhelm-gui/src/terminal/files/tests.rs:2927-2954 proves the terminal drops but deliberately retains its
links. Lines 2963-2974 retain the whole terminal. Neither catches attaching request lifetime to the links again or
losing the notice when the weak update fails at crates/gui/farhelm-gui/src/terminal/files/download.rs:150-157. Keep the
retained case and add a variant verifying both weak handles expire before answering and checking the notice. Current
implementation handles both by source inspection.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
