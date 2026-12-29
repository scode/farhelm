# A later rebuild can delete a snapshot already saved as another recipe’s base

Reviewed commit: 95f7b4e62682460afab6b6f4314f4dc7f69a8d4d

## TLDR

A user can save a snapshot as a recipe’s base while another recipe’s build is finishing. Rebuilding that other recipe
later can permanently delete the saved base.

## Details

Review environment-3/f1 at 95f7b4e62682460afab6b6f4314f4dc7f69a8d4d

The change leaves a pre-existing gap. The user can enter a snapshot ID in
crates/gui/farhelm-gui/src/settings/recipes/editor.rs:1166-1171. Before publication, an unrecorded, unclaimed ID passes
crates/farhelm-helm/src/environment/recipes.rs:973-989. Trace publication and subsequent replacement in
crates/farhelm-helm/src/tensorlake/build.rs:894-908. The sandbox sweep at :1542-1552 checks saved bases, but direct
retirement at :1617-1619 deletes the old snapshot without that check. Recheck base references at publication or
retirement and preserve the snapshot while a saved recipe depends on it. Static source analysis only. This revises my
prior drop recommendation. I agree with the independent verdict that CONTRACT/environments-recipes.md:749-754 describes
the trigger and loss, but “One gap remains” does not explicitly accept deleting a saved base. The reason given explains
ordinary retirement and does not explain why this exception is acceptable.

Suggested bucket: highest, because the saved base itself can be permanently deleted. Whether this generated layer
contains irreplaceable user-owned work remains uncertain. Confidence: confirmed by source for a user who obtains the ID
before publication. The availability of that ID to a particular user during the interval was not observed.

Possible coverage: CONTRACT/environments-recipes.md:749-754 R-9ANMT describes the gap without explicitly accepting it.
