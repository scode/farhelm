# A recipe whose snapshot was deleted in Tensorlake still reads as built or ready

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

To save money, the user deletes snapshots that they do not recognize in Tensorlake's dashboard. Later every launch from
a recipe fails with 'Tensorlake has no such sandbox or snapshot (HTTP 404)'. The recipe still says 'Snapshot built', and
it promises that the next new host or session tries again. Rebuild snapshot would fix it, and no message says so.

## Details

Whether a snapshot exists is read only from Farhelm's own record (`ensure_snapshot`,
`crates/farhelm-helm/src/tensorlake/build.rs:573-582`), and freshness compares age, version and source
(`fresh_prepared_snapshot`, `crates/farhelm-helm/src/environment/build.rs:419`). A 404 on the create is passed on as it
is (`create_preparer`, about `build.rs:1985-2015`, and `crates/farhelm-helm/src/tensorlake/hosts.rs:509-516`). Neither
marks the record. If only the prepared copy is gone, the failures last until it expires after 24 hours. If the built
snapshot is gone, they last until a rebuild.

To verify, make the create answer 404 in a test and read the recipe's state. A fix drops a missing prepared copy and
prepares again. For a missing built snapshot it says so on the row, with Rebuild snapshot as the remedy.

Confidence: confirmed from source for Farhelm's side. The 404 comes from the reviewer's reading of Tensorlake's
documentation and was not observed.

Suggested bucket: `other`. It takes an action outside Farhelm, but the state shown is wrong and the remedy is hidden.

Possible cover: R-R541Y limits what makes a prepared snapshot stale to age, version and source, without mentioning a
deleted one. The plan `replaced-key-keeps-sandboxes` is about snapshots that a new key cannot see, not about deleted
ones.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
