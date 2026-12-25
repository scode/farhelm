# Add host's Cancel says no host will be added, but the host can still appear

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user picks the wrong one of their machines, presses Add, notices and presses Cancel, whose help reads 'Close without
adding a host'. If that machine already runs Farhelm, it appears in the hosts list seconds later without any explanation
and has to be removed. If the user had just confirmed Take over and cancels, the takeover still goes through and the
other computer's Farhelm loses the host.

## Details

The help is `CANCEL_HELP` (`crates/gui/farhelm-gui/src/hosts/add.rs:133`), used for Cancel and for the header's close
control in every state. Closing cancels only a waiting SSH sign-in. The module docs say that closing 'drops only the
dialog's wait' and that an answering supervisor 'is still registered'. The check runs as the helm's own task, and so
does the confirmed takeover (`crates/farhelm-helm/src/provisioning/service.rs`, `probe` and `confirm_takeover`).

A machine that still needs setup is not added this way, since that waits for a confirmation. The dialog's message after
20 seconds does say that the check carries on (`crates/farhelm-helm/src/provisioning/http.rs:213-219`), but someone who
cancels never sees it.

Verify: read the close path and the two helm tasks. Fix: let Cancel withdraw the registration, or change its words while
a request is out, for example 'Close. The check goes on and may still add this host'.

Suggested bucket: `other`, because it needs a machine that already runs Farhelm and a change of mind, and Remove undoes
it.

Confidence: Confirmed from source.

Possible cover: R-RF83A says that closing Add before a question appears cancels its setup check; that covers the sign-in
attempt. R-S6GA7 keeps accepted work running and allows an explicit cancel. R-MBSGY covers a late host after the time
limit. None accepts what the button says.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
