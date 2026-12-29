# The late Rename test cannot detect accepting a stale matching title because it also edits the draft

Reviewed commit: 921dafaf5322a482e1b9afc969d0e3c0d5065d58

## TLDR

The test would miss a regression that closes Rename on a disconnected host’s cached title.

## Details

Review messages-12/f1 at 921dafaf5322a482e1b9afc969d0e3c0d5065d58

Under crates/gui/farhelm-gui/src/session_list/, rename/tests.rs:1098-1111 changes the draft before sending the stale
matching row. Even without the !row.stale check at rename.rs:466, the revision mismatch at rename.rs:580 prevents
closing and the wait clears, satisfying every assertion. R-XRY0V requires stale rows alone to prevent closure. Keep the
submitted draft untouched for the stale case and check the wait disappears while the editor stays open. The retyped
draft case at rename/tests.rs:1146 already isolates revision changes. Verified by source analysis only.

Suggested bucket: other, missing regression detection, current implementation has the guard. Confidence: confirmed.

Possible coverage: none
