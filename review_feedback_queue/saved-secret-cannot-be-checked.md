# A token typed or pasted in Settings cannot be shown before it is saved

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You paste a token into Settings, Credentials and see a row of dots. If the clipboard held something else, or part of the
token was missing, the dots look the same. You save, and find out later when an agent on some server cannot sign in.
After saving, Farhelm never shows the value again. The box that asks for an SSH password has a Show button; the fields
for tokens and keys in Settings do not.

## Details

The masked fields are made at `crates/gui/farhelm-gui/src/settings/credentials/editor.rs:98`,
`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:359` and `crates/gui/farhelm-gui/src/settings/ntfy.rs:605`.
`TextInputState::set_masked` (`crates/gui/farhelm-gui/src/components/text_input.rs:889`) already reveals a field in
place, and only the SSH sign-in form uses it (`crates/gui/farhelm-gui/src/sign_in_form.rs:170`). The Tensorlake and ntfy
forms can test their value; the credential editor cannot.

Fix: put the same Show and Hide button beside these fields while they hold unsaved text. A saved value stays
unavailable, as R-4G1V6 requires.

Confidence: confirmed from source. Suggested bucket: `other`. Possible cover: none; R-4G1V6 and the storage warning are
about the saved value, not the one being typed.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
