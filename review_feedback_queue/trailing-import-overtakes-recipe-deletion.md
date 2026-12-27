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
