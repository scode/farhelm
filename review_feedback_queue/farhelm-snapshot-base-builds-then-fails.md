# A recipe based on a Farhelm sandbox's snapshot builds successfully and then never works

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user sets up a Farhelm sandbox as they like it, takes a snapshot in Tensorlake and enters its ID as a recipe's base.
The editor lists what a base needs, and this one has all of it. The billed build succeeds and the row says 'Snapshot
built'. The first session then fails: the image already contains Farhelm. Every further launch fails in the same way,
while the row promises that the next one tries again. Nothing says how to clean the sandbox for a new snapshot.

## Details

`readiness_script` in `crates/farhelm-helm/src/tensorlake/build_script.rs` checks init, sudo, the system, apt and three
tools, but not Farhelm's own data. The editor's list (`REQUIREMENTS` in
`crates/gui/farhelm-gui/src/settings/recipes/editor.rs`) and the docs
(`website/src/content/docs/docs/using/tensorlake-sandboxes.md:85-90`) leave it out too. The refusal comes only in the
preparation (`crates/farhelm-helm/src/provisioning/snapshot_preparer.rs:92`, with the words in
`provisioning/tensorlake_backend.rs:202`).

To verify, compare the first check with the later one. A fix looks for Farhelm's data in the build's first step, so that
it stops within a minute, and adds the requirement to the editor and the docs, with how to remove the data.

Confidence: confirmed from source. That such a snapshot carries the data follows from the purpose of the later refusal.

Suggested bucket: `other`. It affects custom bases only, but it wastes a whole billed build on an ordinary idea and then
loops.

Possible cover: R-DMMTA specifies the refusal during preparation and does not say why the build may finish first.
R-XSY62 says that the editor lists the full set of requirements, which this one is missing from.
`recipe-accepts-farhelm-software-image-base.md` is about container images.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
