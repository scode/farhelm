# A new-environment template with the home folder keeps a repository chosen earlier and clones it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user has a GitHub repository chosen in New, then applies a template for a new sandbox or container that starts in
the home folder. Farhelm accepts the template but keeps the repository, so Launch clones it into the new environment
instead of starting in the home folder. With a sequence of templates this can happen without the form being shown.

## Details

Bucket: `high`. A session starts on a different project than the template states, possibly without the form being shown
first. No loss of user work is established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/templates/apply.rs:689`

The shared fold accepts the template and records the folder: farhelm-proto/src/launcher.rs apply_template sets
next.destination = Folder("\~") from fields.destination and permits "\~" (or empty) with a target. The replay
(templates/apply.rs:689, last block of replay) then calls draft.edit_folder(folder). LaunchDraft::edit_folder
(launcher/draft.rs:1272) returns before doing anything when self.target.is_some(), so `self.checkout = None` never runs.
The replay placed the target just before, or the draft already had one, so the folder assignment is always dropped and
draft.checkout survives. The accepted fold state and the replayed draft therefore disagree. By hand the same edit works:
LaunchDraft::choose_destination(Folder) (launcher/draft.rs:1290) has no target check and clears the checkout, and the
recents path uses that method (launcher/view/recents.rs:118).

Rules: contradicts R-VBXRE and R-DSP39 (templates make the edits they contain as by hand), R-GGHZ4 (a later template
wins on overlap) and R-P14BV (the replay carries out what the fold accepted). R-43XN2 makes only a recipe with a
non-home Folder inapplicable, so a home folder applies. R-RQJD1 says the folder choice leaves checkout mode. A template
that sets only the environment and no destination correctly keeps the repository; this is about an explicit folder.

Route: New, choose a repository, then apply the template by tl:, number key or bolt; or a sequence of a repository
template followed by the environment template, which can launch unseen.

Tests: apply_tests.rs::a_template_folder_is_refused_in_a_new_environment notes that the replay's folder edit is ignored
under a target, but no test applies a home folder over a chosen checkout.

Verify by source: follow edit_folder with target Some and checkout Some.

Fix: when a template's folder applies while a target is set, call choose_destination(DestinationKind::Folder), and test
a repository draft followed by an environment-plus-\~ template.

Confidence: confirmed from source; not executed.

Possible cover: none known. Checked R-G5A4N, R-GMYWK, R-43XN2, R-RHA5A, R-JWW47, R-97RXT, R-K1GXQ, R-CPPQK, R-RQJD1;
none accepts it.
