# Open launcher can return another session’s form

Reviewed commit: 06452fca3f8465d7b8ee5b34f042f150164aaccd

## TLDR

If a second replacement fails before you click Open launcher, the button can bring back that newer form. An untitled
session can still leave it unclear which session will be deleted.

## Details

Later fix for the source labels on named forms and notices, R-9JKB8 and R-G2CDR. Still check unnamed forms and stale
notice clicks. open_behind still matches by kind only, newest first is specified but the text does not accept
misidentified deletion. See `CONTRACT/launcher-flow.md` (R-G2CDR), `CONTRACT/launcher-composer.md` (R-9JKB8),
`crates/gui/farhelm-gui/src/launcher/view/search.rs` (ReplaceWith guidance),
`crates/gui/farhelm-gui/src/launcher/launch.rs` (open_behind).

### Evidence at the reviewed revision

Later fix for the source labels on named forms and notices, R-9JKB8 and R-G2CDR. Still check unnamed forms and stale
notice clicks. open_behind still matches by kind only, newest first is specified but the text does not accept
misidentified deletion. See `CONTRACT/launcher-flow.md` (R-G2CDR), `CONTRACT/launcher-composer.md` (R-9JKB8),
`crates/gui/farhelm-gui/src/launcher/view/search.rs` (ReplaceWith guidance),
`crates/gui/farhelm-gui/src/launcher/launch.rs` (open_behind).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/l3` at `crates/gui/farhelm-gui/src/launcher/launch.rs:1342`.

Source only, paths under crates/gui/farhelm-gui/src. main_view.rs:624-635 captures only a notice kind.
notices.rs:118-121 names no source. launcher/launch.rs:1255-1264,1314-1316,1341-1348 add a second refusal and resolve
the live newest form on click. With A selected, A’s refusal showing, and B’s pending replacement refused after moving
on, the same button opens B. launcher/view/search.rs:836-838 says “delete the current one”.
launcher/view.rs:1480-1518,1652-1659,3346-3352 authorize the form’s saved source with a warning about consequences, not
its identity. Two ordinary sessions in the same folder can have identical editable replacement names. The user can
confirm deletion of B believing the stated current session A will be replaced. See
launcher/replace_with_tests.rs:1496-1505, which distinguishes forms by artificial refusal text and edited names. Show an
immutable source identity, bind the notice action to the presented form and reject a stale click.

Synthesis: notices.rs:353-361 allocates a fresh post sequence even on repetition, but main_view.rs:590-635 gives the
action only the kind. Even after fully drawing both refusals a single banner has no source, and the first form it opens
can be for an unselected session. The launch button checks that form's consent, so this is a target-identification
problem, not a swap after the final Replace press. The newest-first order itself matches R-G2CDR. Bind the rendered
notice to a particular waiting form, since opening one can also advance the queue without a fresh post.

Suggested bucket: highest, the destructive confirmation can describe the wrong session.

Confidence: confirmed from source.

Possible cover: R-G2CDR specifies newest first but does not accept an unidentified or incorrectly described deletion
target. R-CYFE7, R-DT3YT, R-MSEN9.

Proposed drop: none.
