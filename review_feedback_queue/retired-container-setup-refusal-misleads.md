# Choosing an old container setup is refused with words about sessions that 'support Delete only'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who ran containers before Farhelm changed its container support still sees those setups among the recent ones.
They look available. Choosing one answers "Containerized sessions are retired and support Delete only. Create a new
container session from a recipe." The user was choosing a saved setup, which has no Delete, and may read it as a threat
to their old work. The useful second sentence does not say where to go, which is New container in the Host picker.

## Details

The sentence is `RETIRED_CONTAINER_REASON` (crates/farhelm-proto/src/launch.rs:1069), written for an existing session.
The launcher reuses it for a stored setup in both routes: typed search
(crates/gui/farhelm-gui/src/launcher/view/search.rs:487) and the side list
(crates/gui/farhelm-gui/src/launcher/view/search/start.rs:163). `row_disabled`
(crates/gui/farhelm-gui/src/launcher/view/search.rs:523) covers only fields the launcher holds fixed, so the row is not
greyed and its hover help gives no reason. Only the missing return symbol on a highlighted row hints at it.

To verify, choose a recent setup that carries the old container choice. `search_view_tests.rs:2057` and
`recents_view_tests.rs:859` pin the words "Delete only" for this refusal.

A fix would give the launcher its own sentence, for example "This setup used the old container support. Choose New
container under Host instead.", and draw the row disabled with it.

Confidence: confirmed from source. Bucket: `other`; only users with launches from the old container support see it.
R-TWC9W requires a refusal with an explanation, and R-6BR2C's "Delete only" is about sessions. That the side list's
refusal is not shown at all on the Command tab is already queued as
`retired-container-refusal-hidden-on-command-tab.md`. This finding came from the whole-product user-experience review
and was read from source, not run.
