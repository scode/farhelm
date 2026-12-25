# The marked bar offers Stop for sessions on an offline host and then fails every one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote host drops off the network. The user marks its six sessions and presses Stop, which is enabled as usual. Every
session then gets a red error saying that the host is unreachable and that nothing was queued, and the marks are
cleared.

For a single session Farhelm says this up front: its Stop is disabled with "Wait for this session to reconnect to its
host". From the marked bar, the user learns it only by failing six times. When the host is back they have to mark the
six sessions again.

## Details

A single Stop is refused when the session's row is stale
(`crates/gui/farhelm-gui/src/session_list/availability.rs:307-317`). The bulk action leaves out only what
`Target::stop_exclusion` finds (`crates/gui/farhelm-gui/src/session_list/bulk.rs`, about line 961): an environment being
deleted, one that needs Stop and suspend, or a host that can't be resolved. For an ordinary listed host,
`stop_disposition` (`crates/gui/farhelm-gui/src/session_list/environment.rs:125-143`) allows Stop whatever its
connection state. The helm then refuses each request (`crates/farhelm-helm/src/sessions.rs`, about line 955).

How to verify: mark two sessions of a disconnected host in a test. The bar's Stop is enabled, while each session's own
Stop is not.

Fix: leave stale sessions out of the bulk Stop with the single Stop's reason, as is done for unresolved hosts. They then
keep their marks, and the button is disabled when every marked session is offline.

Possible cover: R-RY01J and R-X4PSX list which sessions Stop leaves out, and neither mentions an offline host or says
why it should differ from the single Stop.

Suggested bucket: other. Nothing is lost and the failure is reported, but a dropped network is common. Confidence:
confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
