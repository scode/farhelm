# Recent setups for a deleted recipe or removed container host look usable in the launcher

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user often started containers on a machine they have since removed, or from a recipe they deleted. The Recent list
keeps offering those setups, near the top if they were used most. A missing host is labelled unavailable, but a missing
recipe looks usable. Choosing either replaces the agent and destination in the form, and only then does the launcher say
"The container host is unavailable" or 'Recipe "web" is unavailable'.

## Details

Launches into new environments are kept for the whole helm (crates/farhelm-helm/src/store/environment_history.rs:94).
`ranked` in crates/gui/farhelm-gui/src/launcher/recents.rs:178 admits each of them whatever folder the form holds, so
they also take up the three places.

`recent_refusal` (crates/gui/farhelm-gui/src/launcher/view/recents.rs:73) checks for a retired container choice, a setup
no longer in the history, and fields the launcher holds. `row_disabled`
(crates/gui/farhelm-gui/src/launcher/view/search.rs:523) checks held fields only. The recipe and host are first checked
by `environment_refusal` (crates/gui/farhelm-gui/src/launcher/request.rs:908) after the form is filled.

To verify, take the history of a container launch, remove its recipe or host, and draw the Recent list.

A fix would disable such a row, show the reason and rank it below usable ones.

Confidence: confirmed from source. Bucket: `other`; nothing launches wrongly and a reason is shown in the end. R-9E7MH
says "A missing recipe or container host stays unavailable until the user changes that choice", which settles the
refusal but leaves the row's treatment open. This finding came from the whole-product user-experience review and was
read from source, not run.
