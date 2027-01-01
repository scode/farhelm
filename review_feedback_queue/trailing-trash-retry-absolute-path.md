# Failed bookkeeping after a Retry identity refusal leaves an absolute path in resolved or disconnected notices

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A saved cleanup failure can keep displaying an obsolete folder location after the host disconnects or cleanup resolves.

## Details

Review report trash-1/l8 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8 changes the reason and filtering but incompletely
handles inherited string formatting.

R-20W3N at CONTRACT/checkouts-trash.md:489-495 requires omission in both states. Follow a previously stuck journal whose
directory now fails verification at crates/farhelm-supervisor/src/checkout_trash.rs:256-257,1112. If
working_copies.rs:2342-2348 fails to write the record deletion, checkout_trash.rs:877-912 emits a bookkeeping issue
followed by a second issue with the absolute identity error (working_copies.rs:348). service/core.rs:6787-6796 records
both as strings, last wins at service/trash_remover.rs:330-338. A later successful read at service/core.rs:6743 supplies
the saved string to crates/farhelm-helm/src/notices.rs:533-540,557-577. Resolution only flips flags.
crates/gui/farhelm-gui/src/rail_notices.rs:882-897,1046-1052 passes through the prefixed “Folder left untouched —”
reason even though :703-708 hides the dedicated path. Preserve the typed verification cause for retained failures and
handle existing wrapped diagnostics in the bell. Check the stored reason separately from the one-time refusal.

Suggested bucket: other, rare stale guidance. Confidence: confirmed by source conditional on the failed database write
leaving the record readable. No runtime frequency inferred.

Possible cover: l1 shares the early string conversion, but concerns lost permission advice without a second failure. Its
proposed typed-cause fix may also handle new instances here.

Proposed drop: none
