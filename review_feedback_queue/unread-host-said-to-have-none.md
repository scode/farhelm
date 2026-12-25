# Choosing a host Farhelm has never read says it has no sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user sets up a new Mac and imports their settings. Their machines arrive, but each still belongs to the old Mac and
needs Take over. They click one on the host rail, where six agents are running, and read "No sessions on devbox." It
sounds as if the move lost them. The same sentence appears for a host whose first connection is still being made, or
that waits for a sign-in or a required update, when Farhelm has never read its sessions.

## Details

`filters::empty` (`crates/gui/farhelm-gui/src/session_list/filters.rs:668-683`) decides from the listing's availability,
its counts and whether it was cut. The helm builds the listing from stored rows and from lists in memory
(`crates/farhelm-helm/src/aggregate.rs`, `session_list_staged`) and does not say which hosts it has never read, so such
a host adds no rows to a list that looks complete. `empty_state` (`filters.rs:694` onward) then names the host. It has
that host's record at hand, whose state tells that it is not connected, and does not use it.

The rail's status mark and the attention list do show the host's problem, which softens this. They do not contradict the
sentence. `empty_fleet` (`crates/gui/farhelm-gui/src/session_list.rs`) states the intent that "an unread, failed or cut
listing with no rows claims nothing", but it applies that to the whole listing only.

Verify by choosing a host that has never connected.

A fix says that the host's sessions cannot be seen yet when the chosen host is not connected and has no stored rows,
gives the reason in the words the host list uses, and links to its entry in Hosts.

Confidence: confirmed from source for the sentence. The unverified premise is that hosts brought by an import have no
stored sessions. TODO.md says that the exported copy's session cache is empty, but the import was not traced. Suggested
bucket: `other`; it misleads at a worrying moment and nothing is lost.

Possible cover: R-S7722 (`CONTRACT/session-list.md`) gives the sentence, and R-W4RZH the one without filters. Neither
mentions a host that was never read. `unread-host-list-claims-zero-hosts.md` concerns an unread list of hosts.

This comes from the whole-product user-experience review.
