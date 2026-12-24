# Holding Enter on Save as template opens the panel already complaining that it needs a name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A keyboard user holds Enter on Save as template a moment too long. The panel opens, and the same key press then tries to
save, so it shows `A template needs a name` before anything was typed. Holding Enter on Save when the helm refuses sends
the same save again and again until the key is released.

## Details

Bucket: `other`. A premature message and at most repeated refused writes; nothing is saved wrongly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-5/l9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `text_input.rs`'s module docs accept repeats for an editor that is refused while its save
is in flight, naming Rename; that covers neither the empty-name message nor repeats after a refusal. `R-9K1CK` does not
name this panel.

Location: `crates/gui/farhelm-gui/src/templates/save_panel.rs:104`

SavePanel::new matches 'TextInputEvent::Submitted { .. }' and calls save() whatever 'held' says (save_panel.rs:103-107).
The button acts on key-down (components/mod.rs activate_on_enter_or_space), open_save_panel moves focus to the name
field (launcher/view/save.rs:88), and components/tests/text_input.rs
a_held_enter_first_pressed_elsewhere_is_held_in_the_field shows that the repeats then arrive there as Submitted { held:
true }. save() with an empty name reaches check_template_shape's 'a template needs a name'. For the second case, save()
blocks only while 'saving' is set, and settled() clears it on a refusal, so the next repeat sends the PUT again.
text_input.rs, 'A held Enter', leaves the choice to each editor; the launcher's own fields, the model field, the sign-in
form and Settings search all skip held repeats.

Verify: read the subscription and the test named above. No test in save_tests.rs sends a held key to the panel.

Fix: match Submitted { held: false } only.

Confidence: likely. The event path is confirmed from source and an existing test; the whole sequence in the launcher was
not run.

Possible cover: text_input.rs's module docs accept repeats for an editor that is refused while its save is in flight,
naming Rename; that covers neither the empty-name message nor repeats after a refusal. R-9K1CK covers new questions and
confirmations, not this panel by name.
