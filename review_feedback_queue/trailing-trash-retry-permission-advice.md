# Retry still loses permission advice on a failed initial folder open, an inherited gap

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A failed Retry can replace the original ownership and permissions advice with a raw OS error.

## Details

Review report trash-1/l1 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8 partially fixes existing cause loss. Corrected
attribution because 714c95a service/core.rs:6648-6651 already stringified all issue causes.

Compare the denied archive open at crates/farhelm-supervisor/src/checkout_trash.rs:243-245,1112,1123 with startup
failure handling at service/trash_remover.rs:254-272. Retry exits before checkout_trash.rs:1131, so :899-909 omits the
typed cause. service/core.rs:6789-6794 wraps a string and cannot classify the permission error.
crates/farhelm-helm/src/notices.rs:533-540 saves the reduced reason. Keep typed causes also for retained pre-move Retry
failures. This differs from the tested rename refusal.

Suggested bucket: other, diagnostic inconsistency. Confidence: confirmed by source.

Possible cover: R-M3446 discusses retaining advice on shortening but does not explicitly require this advice on every
failure.

Proposed drop: none
