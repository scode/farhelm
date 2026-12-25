# Container-only users are told their first session will prepare a Tensorlake snapshot

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user without a Tensorlake account opens Settings, Recipes. Above the lines for their own container hosts, Managed
Ubuntu says "No snapshot yet" with a greyed-out Build snapshot, and "Not prepared yet. The first new host or session
will prepare it (takes about a minute)." They start a container session and the line still says so. The page leaves them
thinking that a setup step is missing or stuck.

## Details

Bucket: `other`. Confusing on a page that such users visit, with no effect on their sessions.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`place_lines` (`crates/gui/farhelm-gui/src/settings/recipes/places.rs:189-244`) always adds `snapshot_lines` for the
Tensorlake account. The promise is at `settings/recipes/prepared.rs:123`. It does not look at whether a Tensorlake key
is set or which kind of session would do the preparing.

Fix: without a key, replace those lines with one that says a Tensorlake account is needed for sandboxes. With a key, say
'The first new Tensorlake host or session'.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-7Y32C and R-M56KF require the account's row to be there even without a key. They do not accept the
false promise, so the row can stay with truthful words.
