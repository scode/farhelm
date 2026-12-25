# A slow host is reported as undelivered while delivery is still running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You replace a token that several servers use, one of them on a slow link. After 20 seconds Settings says "Saved, but
couldn't deliver to buildbox: the host did not answer within 20 seconds; delivery is still being carried out". The first
half says it failed, the second that it has not. A few seconds later it succeeds, but the line stays. With more than
four servers, one that was only waiting for its turn is also said not to have answered.

## Details

`still_delivering` (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:77-84`) produces the reason, and
`push_with_manager` returns it as a `DeliveryFailure` like any other (`:1408-1430`). At most four hosts are served at a
time (`PUSH_CONCURRENCY`, `:68`), and every unfinished host gets this reason, started or not. The app puts "Saved, but
couldn't deliver to" before each one (`crates/gui/farhelm-gui/src/settings/credentials.rs:658`). It assigns the list
only when an editor closes (`:467`), so nothing removes the line when the delivery succeeds.

Fix: carry "still delivering" as a state of its own, word it "Saved. Still sending to <host>; Hosts shows a warning if
it fails", and drop the line once that host's delivery settles.

Confidence: confirmed from source. Suggested bucket: `other`: the token arrives, and a real failure shows on the host.
Possible cover: R-GS2BM specifies that such a host "is reported as not delivered because it did not answer in time" and
that its outcome shows "only in the host's warning". It gives no reason and does not call the result accepted, so a fix
changes that rule. `undelivered-credential-wording-drift.md` is about the rule quoting older words.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
