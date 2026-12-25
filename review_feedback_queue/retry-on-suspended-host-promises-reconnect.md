# Retry on a suspended host says "Reconnect to this host now" but can never reconnect it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A sandbox was suspended by the user or by its idle timer. The user opens its menu to get back to work. The first item is
Retry, "Try the connection again", with the help "Reconnect to this host now". They choose it, the menu closes, and the
host still reads "Suspended". Nothing says that Retry cannot wake it or that Resume is the action needed. A stopped
container whose automatic start failed behaves the same way.

## Details

Suggested bucket: `other`. Resume is the next item in the same menu and nothing is lost.

Retry is offered in every phase except a deletion (`crates/gui/farhelm-gui/src/hosts/offers.rs:563-627`) and has the
same words in all of them (`crates/gui/farhelm-gui/src/hosts/menu.rs:318-345`). In the helm it asks the provider for the
status, and a suspended answer settles without a connection attempt. A stopped container is not started a second time by
Retry (`crates/farhelm-helm/src/manager.rs:5369-5450`). Its one use here is to notice at once a sandbox that was resumed
outside Farhelm.

Fix: in these phases call it "Check again" with help that says it does not resume the host, and place Resume first.

Confidence: confirmed from source.

Possible cover: R-EGQGR (`CONTRACT/tensorlake-hosts.md`) says that suspended sandboxes are not dialed. It does not
address these words.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
