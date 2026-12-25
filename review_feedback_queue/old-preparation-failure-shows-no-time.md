# A recipe's 'Preparation failed' line does not say when it failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session launch fails because the Tensorlake key had expired. The user fixes the key and opens Settings a few days
later. The recipe still says in red that preparation failed. Nothing says that this was before the fix. The only way to
find out is to start another billed sandbox.

## Details

The failed state carries the time of the failure (`crates/farhelm-proto/src/recipes.rs:608-612`), and the helm sends it
(`crates/farhelm-helm/src/environment/build.rs:267-271`), but `prepared_status` drops it
(`crates/gui/farhelm-gui/src/settings/recipes/prepared.rs:104`). A running preparation shows its elapsed time and a
ready one its age. The line for a failed snapshot build drops its time in the same way
(`crates/gui/farhelm-gui/src/settings/recipes.rs:388`), though it has a Retry button.

To verify, read the two match arms. A fix adds how long ago it failed, as the ready line does.

Confidence: confirmed from source.

Suggested bucket: `other`. It misleads rather than blocks, and the line says what happens next.

Possible cover: R-P2A7C lists the failed phase and the promise of a retry, and does not mention the time.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
