# The session limit notice calls older sessions inaccessible and does not say how to get them back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who never deletes finished sessions passes 500 on a machine after some months. The notice says that only the
newest 500 are shown and that older ones aren't accessible in Farhelm, and its only button sends feedback. They conclude
that the older sessions are lost. Deleting sessions they no longer need would bring them back, but the notice does not
say so. It also does not warn that a session that is still running may be among the hidden ones.

## Details

`session_limit_entry` (`crates/gui/farhelm-gui/src/rail_notices.rs:862-903`) words both notices, the one for a host and
the one for all hosts together. Neither names a remedy, although the condition ends when the list fits again (R-C3EGT).

Two more facts are missing. A host's list is cut by creation time alone
(`crates/farhelm-supervisor/src/service/listing.rs:40-59`), so an old session that is still running is dropped while
newer finished ones stay. For the limit across all hosts there is an easy way around: the helm filters before it cuts
(`crates/farhelm-helm/src/aggregate.rs`, `assemble`), so choosing one host or status brings back sessions that the full
list leaves out.

Verify by reading the two texts.

A fix adds a sentence such as "Delete sessions you no longer need to see older ones." to the host's notice, and for all
hosts that choosing a host or status shows more.

Confidence: confirmed from source for the wording, the cut and the condition. Suggested bucket: `other`.

Possible cover: R-B3WX3 (`CONTRACT/notifications-notices.md`) says that the notice explains the limit and offers Send
feedback. The TODO entry "Make the session list scale past its 500-session ceiling" is about removing the limit some day
and not about this text.

This comes from the whole-product user-experience review.
