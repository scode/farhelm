# Adding a Mac can incorrectly say its open desktop app is closed

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the supervisor goes down while Farhelm is open on a Mac, adding that host tells the user the app isn't running.
Opening an already open app doesn't give the advised recovery.

## Details

Review report cleanup-1/l1 on 9b66d496eda4284ad913e2fe2eb0a98ec3bb8788

Source only. Trace crates/farhelm-helm/src/provisioning/service.rs:1619–1640 and 5454–5458. Probe absence establishes no
answering supervisor. crates/farhelm-helm/src/provisioning/backend.rs:5138–5143 only checks app paths. The running
desktop explicitly handles a missing local supervisor (CONTRACT/hosts-connection.md:327–336,
crates/gui/farhelm-gui/src/hosts/CONTRACT.md R-PJQMQ). State that no supervisor answered and suggest opening or quitting
and reopening Farhelm on the Mac. Check both initial planning and revalidation at service.rs:4259.

Suggested bucket: other, misleading recovery advice with no change to admission. Confidence: confirmed from source.

Possible cover: R-5SQ6A requires refusing remote setup, without implying app liveness.

Proposed drop: none
