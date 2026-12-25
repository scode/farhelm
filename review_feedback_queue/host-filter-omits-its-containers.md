# Choosing a machine on the rail hides the container sessions that run on it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user runs three container sessions on a machine called Build machine. Elsewhere the app calls each of them "dev
container on Build machine". They click Build machine on the host rail to see what runs there and read "No sessions on
Build machine." They may believe that the containers are lost. The rail has no entry for containers or sandboxes, so
nothing narrows the list to them.

## Details

Each container or sandbox session belongs to a host entry of its own. `avatar_hosts`
(`crates/gui/farhelm-gui/src/session_list/host_rail.rs:340-346`) leaves those entries out of the rail. The rail sends
one host id, and the helm compares it exactly (`crates/farhelm-helm/src/store.rs`, `SessionFilter::matches`), so a
container on the chosen machine does not match. The empty sentence
(`crates/gui/farhelm-gui/src/session_list/filters.rs:707-744`) is built from the chosen host alone. The app knows where
a container runs, since it prints it in the name.

Verify by running a container session on a machine and choosing that machine on the rail.

A fix includes containers placed on the chosen machine. A smaller one adds to the empty sentence how many container
sessions on this machine are shown under All. A rail entry for sandboxes and containers would help users who have many.

Confidence: confirmed from source. Suggested bucket: `other`; one click on All shows them.

Possible cover: R-PQK43 (`CONTRACT/session-list.md`) says that these hosts have no rail entry and that their sessions
appear under All. It gives no reason, and it does not accept the sentence that there are none.

This comes from the whole-product user-experience review.
