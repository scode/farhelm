# A recipe without a snapshot says the first session will prepare it, but that session is refused

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user saves a new Tensorlake recipe. Its row says 'No snapshot yet' and, one line below, 'Not prepared yet. The first
new host or session will prepare it (takes about a minute).' They take this to mean that nothing is left to do, open the
launcher, and find the recipe disabled because it has no snapshot. Adding a sandbox as a host does start the build, but
that is a nine-step billed build, not a minute.

## Details

`prepared_status` in `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs:123-128` returns this sentence whenever
preparation is idle, nothing is prepared and the base can run on Tensorlake. It never looks at whether the recipe has a
built snapshot. The launcher refuses such a recipe through `artifact_refusal`
(`crates/gui/farhelm-gui/src/environment_ui.rs:976-990`), and R-8N38Y says that a session launch never starts a missing
build. The same sentence stays after a first build that failed.

To verify, read the last match arm beside `artifact_refusal`. `settings/recipe_place_tests.rs:67-79` pins the sentence
for a recipe with no snapshot. A fix leaves the preparation line out while there is no built snapshot, or says to build
the snapshot first. The code already withdraws the promise for an unsupported base and for a disk that is too small.

Confidence: confirmed from source.

Suggested bucket: `other`. The sentence is wrong on every new Tensorlake recipe, but 'No snapshot yet' and the Build
snapshot button stand beside it, and the launcher offers the build too. One reviewer suggested `high`.

Possible cover: R-P2A7C lists the states of the preparation line and does not mention a missing built snapshot. R-VSMGA
removes the promise only for a base that cannot run.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
