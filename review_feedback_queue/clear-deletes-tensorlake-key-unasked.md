# Clear beside the Tensorlake API key deletes the saved key at one press

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user pastes something wrong into the API key field and presses Clear to empty it, or reaches for Test and hits Clear
beside it. The saved key is gone at once. Farhelm never shows the key again, so without a copy they must make a new one
in Tensorlake's dashboard. Until then Farhelm cannot suspend, resume or delete their sandboxes, idle sandboxes keep
billing, and the same page still says that Farhelm suspends idle ones.

## Details

`clear` in `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:501-541` sends the removal at once and also empties
the typed text. The button (about `:646`) stands beside Test in the same neutral style, and only its hover help says
'Remove the saved API key from this helm'. The form itself says 'Once saved, Farhelm won't show the key again'
(`:290-292`). The page's note about idle suspension is fixed text
(`crates/gui/farhelm-gui/src/settings/tensorlake.rs:77-80`). Without a key the idle timer's suspend is refused, and that
is only logged (`crates/farhelm-helm/src/environment/auto_suspend.rs:184-215`).

To verify, read `clear` and the button; `the_tensorlake_key_saves_tests_and_clears_with_write_only_metadata` in
`settings/credential_tests.rs` pins the single press. A fix names the button 'Remove saved key', asks first with focus
on Cancel, and says how many sandboxes here depend on the key.

Confidence: confirmed from source. That users mistake the button for one that empties the field is likely, not observed.

Suggested bucket: `highest`. A stored credential is lost at one press with no undo, as in
`credential-delete-asks-nothing.md`, which was recorded as `highest`. It is uncertain whether it belongs there: the key
can normally be replaced and no work is lost, so `high` is defensible.

Possible cover: R-QAZZH says 'Clear removes it' and accepts nothing more. For a saved credential, the maintainer decided
that Delete asks (`credential-delete-asks-nothing.md`, built by the plan `always-ask-before-hidden-loss`), but that plan
does not name this button. The plan `replaced-key-keeps-sandboxes` says 'Clear does not ask. Without a key, nothing is
read as deleted, so nothing can be lost.' That is the planner's choice about losing track of sandboxes. It does not
consider the loss of the key itself.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
