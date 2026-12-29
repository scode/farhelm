# An imported recipe can show a previous recipe’s deletion warning after cleanup finishes

Reviewed commit: 4f0df7b5a531df4295bfd7bdafb8029bcad16cee

## TLDR

After a slow deletion finishes and you import a different recipe under the old name, Settings can still say that
deletion is underway and suggest deleting again.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review settings/l1 at `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:49`.

Change 4f0df7b5a531df4295bfd7bdafb8029bcad16cee (pre-existing import interaction. Reviewed
8c88f67aff80cdc616d0462aa3ead76aadf99ef7 documents it.)

Revising the candidate because the brief asks for surviving defects too. Source inspection at
crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:388-397 leaves a 504 on the name key.
settings/transfer.rs:990-994 checks only in-flight work, correctly allowing inspection after the reply. Once cleanup
finishes the helm can accept the import. settings/transfer.rs:914-915 and settings.rs:2195-2230 reset the page but
retain the failure. settings/recipes/build.rs:460-473,515-530 reads by name and clears on a new build, not import.
settings/recipes.rs:680-684 renders the error. Additional affected caller confirmed at
crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:425,458-462. Its build row renders the same stale refusal.
operations.rs:1451-1489 removes the active request but retains a refused outcome. History confirms #5582 introduced
import with the name-keyed 504 already present from #3786. At range end
crates/farhelm-helm/src/environment/recipes.rs:1586-1595 supplies the retry instruction,
crates/gui/farhelm-gui/src/operations.rs:1831-1849 only settles session/tab lines. settings/transfer_tests.rs:2354-2365
stops at the question. Trace that test through a completed import with the same name. Clear settled recipe outcomes when
configuration is replaced and assert a fresh row has no old message.

Reviewer priority — other, stale status. Acting on it would require another confirmation. Confidence: confirmed by
source only.

Possible overlap — settings/recipes/editor/leaving.rs:49-52 describes this without accepting it. R-YBFYG concerns
resetting failure lines.
