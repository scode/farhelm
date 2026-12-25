# Enter in a one-line Settings field does nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Type a default checkout folder in Settings, or paste a new token, and press Enter. Nothing happens. Host settings saves
the same kind of field on Enter and says so, and Add host submits on Enter. A token shows as dots either way, so the
user may believe it was saved. Closing Settings asks about the change, but pressing Back in the token's editor drops it
without a question. A keyboard user has to tab to the Save button in the footer.

## Details

These fields are given an empty submit handler: `crates/gui/farhelm-gui/src/settings/checkout_field.rs:328-329`,
`crates/gui/farhelm-gui/src/settings/credentials/editor.rs:105-110` and
`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:356-364`. The custom agent fields
(`crates/gui/farhelm-gui/src/settings/custom_agents.rs:344`, `356` and `366`) and the credential's name
(`crates/gui/farhelm-gui/src/settings/credentials/editor.rs:77`) react to edits only. The reason given in the comments
is that the old app's fields sat in no form. For the shared checkout folder field,
`crates/gui/farhelm-gui/src/settings/checkout_field.rs:255-256` adds that saving the folder and submitting a surrounding
form were separate acts, which matters in the launcher and not in Settings. Host settings saves on Enter
(`crates/gui/farhelm-gui/src/hosts/settings.rs:925-944`). Back and Cancel in the credential editor drop the text without
a question (`crates/gui/farhelm-gui/src/settings/credentials.rs:21-23`).

A fix lets Enter in a one-line Settings field do what the footer's Save does whenever Save is offered. The multi-line
post-clone command keeps Enter as a line break.

The file types field in Settings, Terminal, needs a decision of its own: its test `enter_never_saves`
(`crates/gui/farhelm-gui/src/settings/file_types_tests.rs:242-245`) says that the list is saved only by Save, "where the
warnings above it have been read".

Confidence: confirmed from source.

Suggested bucket: `other`. Save is visible, and closing Settings asks.

Possible cover: no rule found. `R-BTDV3` asks for "an explicit, acknowledged save" of the file types field.

This came from the whole-product user-experience review. It was read in source, not run.
