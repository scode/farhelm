# Clicking beside a field in the Templates or Rename dialog stops typing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is filling in a template, clicks a blank part of the dialog, and types on. There is no caret and no letters
appear. They have to notice and click the field again. On a Mac, clicking a button or checkbox in the dialog does the
same.

The dialogs for a new session and for a host keep the caret where it was. In Rename the same click loses the caret,
though Enter still saves the name.

## Details

Confidence: confirmed from source.

The Templates dialog opens with `keeps_focus_on_empty_click: false`
(`crates/gui/farhelm-gui/src/templates/dialog.rs:341`), so the dialog itself takes focus and does nothing with the keys.
Rename is set up the same way in `crates/gui/farhelm-gui/src/session_list/rename.rs`, with a comment that it "does not
have the keep-focus-on-empty-click rule yet". `a_click_into_a_dialogs_text_field_leaves_the_field_focused` in
`crates/gui/farhelm-gui/src/focus_tests.rs` pins that a dialog without the rule takes focus.

Fix: set the rule for both dialogs, or make it the behavior of every dialog that has a text field and drop the setting.

Bucket: `other`. A few letters are lost and typed again.

Coverage: the detail of `R-K8WN2` in `CONTRACT/keyboard-focus.md` lists Rename as a "Known gap" that does "not have this
rule yet", with no reason, so it does not accept it. It does not mention the Templates dialog at all.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
