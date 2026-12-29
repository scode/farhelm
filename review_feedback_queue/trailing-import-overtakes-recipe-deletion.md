# An import can pass a queued Delete and lose the replacement recipe of the same name

Reviewed commit: 557cd1b8d882ac070960c700fe8222281efde7d6

## TLDR

A delayed Delete can erase a different recipe of the same name just imported into Settings.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `settings-1/l1` at `crates/farhelm-helm/src/environment/recipes.rs:1354`.

Correction during synthesis: feedback.rs:154-157,216-217 keeps its dialog open during a send, so feedback is not a
suitable predecessor. A concrete possible predecessor is the Recipes account read (settings/recipes.rs:18-24,496-504,
settings/tensorlake_key.rs:180-185, settings/choices.rs:659-668, operations.rs:874-880). The pushed row opens Edit
without awaiting that read (settings/recipes.rs:664-684), and Delete does not require the account. Inspection goes
separately at settings/transfer.rs:570. This requires delay, not any particular predecessor. In
crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:251-297 the confirmation sends only a name on the ordered
command channel (operations.rs:287). crates/farhelm-helm/src/ui_channel.rs:1034-1044,1072 queues this behind prior
ordered work and starts it on a later loop iteration. The editor can close during deletion (leaving.rs:105-121). A
pending recipe Delete does not block import (settings/editing.rs:1157-1179, settings/transfer.rs:648-671,834-859,
R-818J3). Inspection and replacement use HTTP independently (crates/farhelm-helm-client/src/transfers.rs:290-301,
operations.rs:1457-1476 bypasses lane dispatch despite the ImportConfig lane declaration). Until Delete gets to
admission, an otherwise idle unbuilt recipe has no work visible to inspection or commit
(crates/farhelm-helm/src/config_routes.rs:219-231,392-433). If import finishes before a delayed command starts its
worker, the worker reads the new count. Even after route entry, environment/recipes.rs:1325-1329 passes an unpolled
future to sessions.rs:4012 and first samples at recipes.rs:1354. No mismatch prevents deletion by name at
recipes.rs:1392. R-DRTZS specifically promises refusal. Trace the count from confirmation through dispatch.
environment/recipes_tests.rs:1050-1080 with environment/build.rs:980-1001 tests interleaving only after polling begins.
Bind the command to the generation shown or serialize import against outstanding recipe Deletes, updating R-818J3
accordingly. Capturing before spawn alone misses queued requests. Similar spawn boundaries for Add and launch are
narrower because the UI blocks import during those operations.

Suggested bucket: highest for deleting user configuration beyond the confirmation. The original bundle may allow
recovery.

Confidence: confirmed by source, scheduling dependent. No execution.

Possible cover: R-818J3 relies on helm inspection, which cannot see unregistered work.

Proposed drop: none

### Related checks

config-1/c2 (crates/gui/farhelm-gui/src/settings/transfer.rs:729). Same defect as settings-1/l1, no duplicate finding.
With the Open panel up, a confirmed Delete at settings/recipes/editor/leaving.rs:251-297 names only the recipe. Once the
question is answered, come_back checks the top layer and leftover deletes only. settings/editing.rs:1154-1179 excludes
recipe Delete. settings/transfer.rs:570,648-671,834-859 permits independent inspection and replacement.
crates/farhelm-helm/src/environment/recipes.rs:1325-1354 records generation only inside the worker and deletes by name
at 1392. This is an additional ordering of the same highest-impact case and same fix, unrelated to config-1/l1. R-818J3
expects inspection to report the work, not permission to erase the replacement.

## Further evidence through 6551db14

An import warning can omit a recipe edit that replacement then discards.

Review settings-5/l5 at 4f0df7b5a531df4295bfd7bdafb8029bcad16cee (#5582), pre-existing at
071c404dffc1761feb61c8402aeb8f42e9a8e8e7.

Static analysis under crates/gui/farhelm-gui/src/. settings/recipes/editor/leaving.rs:156 and
settings/recipes/editor.rs:530–531 count a deleting draft as clean. settings/editing.rs:789–792,1666–1676 omit it when
settings/transfer.rs:1153 builds the warning. Delete refusal restores dirty state at leaving.rs:414–424, but
transfer.rs:819–849 only rechecks busy conditions before sending, then settings.rs:2206 drops all recipes. Checking
environment-1/l11 resolved the missing premise. Helm environment/recipes.rs:1540–1547,1586–1596 continues cleanup
after 504. Reopen the still-listed recipe (settings/recipes.rs:684–701), edit it and let cleanup remove the recipe and
its resources. The editor survives catalog removal (:878–883,912–913) and offers Delete on the saved name
(recipes/editor.rs:815–836). With a tab close waiting on a host (terminal/set.rs:3541–3558, helm sessions.rs:6799–6809),
the new Delete queues behind it (leaving.rs:380, operations.rs:331,349, helm ui_channel.rs:1155–1159). Tab close does
not gate inspection (operations.rs:394,439). Independent HTTP inspection (transfer.rs:757, helm-client
transfers.rs:5–7,341) can therefore finish before Missing (helm environment/recipes.rs:1285–1286,1356,1623–1628) with no
remaining recipe blocker. Wait for Missing before confirming. The form is dirty again but absent from the frozen
warning. Include deleting drafts in import warnings or renew confirmation on change. Consolidate environment-1/l11 here.
Independent verdict: Retain this concern at its existing priority. The earlier proposed drop treated age as grounds for
exclusion. #5582 transfer.rs:808–809 establishes provenance only. The restored dirty draft at leaving.rs:414–424 and
unchanged confirmation at transfer.rs:819–849 establish a relevant consequence for the reviewed import flow.

Suggested bucket: other, unsaved form input already marked for deletion. Confidence: confirmed by source for this
ordering, no execution.

Possible coverage: environment-1 c2 concerns Settings closing. R-H6N07 in CONTRACT/environments-recipes.md says “If the
Delete fails after Settings has closed, the edits are gone. Accepted, because the user has just agreed to delete the
whole recipe”. That and R-NS0X3 do not explicitly accept omission during an import that keeps Settings open. R-D49ES
governs import.

### Related report from environment-1/l11

A recipe can disappear while a second draft is open. Trying to delete it again can fail with no machine or image
blocking import.

Review environment-1/l11 at 71660a04f79d5db3276e23743c0c1f687e6c760b clarifies close behavior only. The implementation
precedes this commit. This extends settings-5/l5, not a separate issue.

Source path resolving the blocker premise. In crates/farhelm-helm/src/environment/recipes.rs:1540-1547,1586-1596 cleanup
can continue past 504 and ultimately remove all resources and the recipe. Under crates/gui/farhelm-gui/src/settings/,
recipes/editor/leaving.rs:390-399 leaves the editor on 504. recipes.rs:684-701 allows editing the still-listed recipe
again. :878-883,912-913 keeps this new editor even when the row disappears. Its saved name still offers Delete
(recipes/editor.rs:815-836, editor/leaving.rs:259-274). After late success that second request gets Missing (helm
environment/recipes.rs:1285-1286,1356,1623-1628), with no remaining recipe or artifact to block inspection. While
awaiting that reply the draft is omitted per editing.rs:789-792,1651-1676 and editor/leaving.rs:156. Inspection uses a
separate file transfer (transfer.rs:757, crates/farhelm-helm-client/src/transfers.rs:341), while Delete is an ordered
Save (leaving.rs:380, operations.rs:331). A pending earlier ordered command can delay Delete. The import question
captures the omission at transfer.rs:1153. Revalidate the draft warning before replacement if it changes. Timing check:
terminal/set.rs:3541-3558 starts tab close under its own key. operations.rs:331,349,394,439 makes it ordered like Delete
but neither a launch nor a registry change. helm sessions.rs:6799-6809 waits for the host. UI channel
ui_channel.rs:1155-1159,1206-1214 queues the later Delete. Opening the recipe reads credentials but does not disable its
Delete for that read (editor.rs:816-835). The separate HTTP transfer at transfers.rs:5-7,341-342 can complete during
that wait. Transfer guards at transfer.rs:964-994 do not wait on tab close. Thus inspection can outpace the
ordinary 404. Waiting for that refusal before confirming leaves the captured warning unchanged. settings.rs:2206 drops
the editor. This supplies a source ordering, not an observed execution.

Suggested bucket: other, unsaved form. Confidence: confirmed by static control flow for the ordering described. This is
source analysis only.

Possible coverage: settings-5/l5. R-D49ES requires naming drafts. R-H6N07 accepts closing Settings during Delete only.
proposed_drop: No separate queue item. Consolidate evidence with settings-5/l5. CONTRACT/environments-recipes.md:523-524
says “If the Delete fails after Settings has closed, the edits are gone.” That close-only change did not introduce the
import interaction.
