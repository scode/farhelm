# An Add sandbox answer given across a configuration import builds the old recipe

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

The app loses its connection while a configuration import is running, reconnects without knowing about it, and the user
adds a sandbox. If the import finishes between Continue and Create sandbox, the sandbox is built from the old recipe,
and its saved image is recorded on the imported recipe of the same name. The recipe's row warns that they differ, and a
rebuild repairs it.

## Details

Bucket: `other`. The reviewer withdrew the general claim (`helm-config-and-hosts/f1`), because the app allows no import
while the offer is open. The independent drop check agreed for the ordinary flow only (`DR2`) and asked for this
remainder to be recorded: `R-DRTZS` states the exception but gives no reason for saving the old build under the imported
recipe.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `helm-config-and-hosts/c7` (findings log line 17); location:
`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1057`. Source and contract analysis only.

Revision: answers the cross-group question; f1 stays withdrawn. Settled by source: the helm does not refuse on the
import itself. probe_tensorlake never looks at import admission, so it can make a plan while an import is running.
start_tensorlake_add (tensorlake_add.rs:1033-1108) checks consent, a saved API key, the SSH key, that a recipe of that
name exists and is not being deleted, and that any snapshot fits. It never calls ensure_not_imported, and an import does
not clear tensorlake_plans. So the answer is refused only incidentally: when the import left no recipe of that name or
no API key. Imported recipe state starts empty, so the snapshot check passes. Sequence that remains: the app loses its
UI session while the helm is still working on an import, reconnects with no knowledge of it, the user presses Continue
before the commit and Create sandbox after it. That needs both presses to straddle the commit of an import already under
way. A lost connection after the commit is harmless, since Continue then freezes the imported recipe. Effect: the user
gets the definition their question described, but a built snapshot can be recorded on the imported recipe of the same
name; the row warns when definitions differ (R-WEF8J). Still set aside: R-DRTZS (farhelm-helm/INTERNALS.md) names the
exception and its basis, 'The check for an import that has already committed does not cover a recipe Delete, or an Add
host offer, which keeps the definition it froze (R-E9DEE).' It does not discuss the snapshot record. A cheap hardening
is to drop saved new-host plans when an import commits, or compare the generation noted at the probe. Not highest: no
existing work, credential or process is lost.
