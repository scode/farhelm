# Delete says nothing when the checkout folder was already gone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user renamed a managed checkout's folder some weeks ago to keep it. Now they delete its session. The question says
that the folder "moves to the trash; no files are deleted". Delete succeeds and says nothing. The folder is not in the
trash, and the user may believe that Farhelm lost it.

## Details

Bucket: `other`. Nothing is lost, and the user moved the folder themselves. The harm is a promise that was not kept and
a search in the wrong place.

In `archive_last_reference` (`crates/farhelm-supervisor/src/service/teardown.rs`), `IdentityStatus::Missing` (line 1265)
writes a log warning and returns success. `ReconcileOutcome::SourceMissing` (1249) and `ArchiveOutcome::SourceMissing`
(1289) do the same. The reply therefore carries no notice. The question's sentence is `MANAGED_CHECKOUT`
(`crates/gui/farhelm-gui/src/session_list/delete.rs:209`).

Fix: return a notice such as "The checkout folder PATH was no longer there, so nothing moved to the trash." This is
different from `removed-checkout-root-said-to-stay.md`, where the parent folder is missing too.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
