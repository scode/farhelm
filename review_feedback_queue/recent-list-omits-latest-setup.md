# The launcher's 'Recent' list shows the most used setups, so the latest one can be missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has three habitual setups for a project. Today they work out a new one, with another model, effort and wrapper,
and launch it. An hour later they open New to start it again. The list headed "Recent" shows the three old setups and
not the one they just used. They think it was not saved and build it again by hand.

## Details

`ranked` sorts setups by how many of the remembered launches used them, then by newest
(crates/gui/farhelm-gui/src/launcher/recents.rs:198-200), and `strip` keeps three (`STRIP_ROWS`, line 44, and 204-211).
The helm remembers up to 100 launches per host (`MAX_LAUNCH_HISTORY`, crates/farhelm-helm/src/store.rs:93), so an old
habit can hold a place for a long time. The heading is the bare word "Recent"
(crates/gui/farhelm-gui/src/launcher/view/search/start.rs:287). `recent:` in the command box lists all setups in the
same order, and the launcher does not mention it.

The test `frequency_then_recency_and_three_at_most` (recents_tests.rs) pins a setup used once falling out of the list,
with the reason that "the setups the user keeps coming back to belong at the top".

A fix would always give the newest setup one of the three rows, or order by newest, or head the list "Most used".

Confidence: confirmed from source and the existing test. Bucket: `other`; it is common, but the cost is re-entering a
setup or finding the search. R-Z9J65 (crates/gui/farhelm-gui/src/launcher/recents/INTERNALS.md) specifies the order,
gives no reason and does not accept the newest being cut. That the list also leaves out setups from other folders is a
separate finding. This finding came from the whole-product user-experience review and was read from source, not run.
