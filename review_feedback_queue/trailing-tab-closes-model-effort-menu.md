# Tab closes the model or effort menu when choices arrive after opening

Reviewed commit: 52dfe9ad3074ea1c204f3b48a8b90af782efa9c6

## TLDR

If settings arrive while typing, Tab completes the command but closes the list, so the next arrow goes to prompt history
instead of the available choices.

## Details

Review composer-4/l4 at 52dfe9ad3074ea1c204f3b48a8b90af782efa9c6

All paths under crates/gui/farhelm-gui/src/direct_agent unless noted. Static analysis only. view.rs:6835-6848 writes
/model or /effort with a space and calls follow_slash(false). slash.rs:1280-1299 finds no choices in the frozen catalog
and closes without querying the available choices. Before this commit follow_slash checked live matches and kept an
already-open list through Tab. Compare tests/slash_menu.rs:883-914 (only Space and Enter) and slash.rs:1012-1016, which
expects completed settings to open choices. R-51AQN allows fresh rows on a permitted fill and does not explain losing
this behavior. Allow a fresh catalog for Tab completion of a setting in the open menu, respecting history constraints.
Include Tab in that late-choice test.

Suggested bucket: other, recoverable by pressing Enter or editing. Confidence: confirmed by source comparison.

Possible coverage: none
