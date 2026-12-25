# Holding Enter to save a template sends a refused save again until the key is released

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user types a template's name in Save as template and holds Enter to save it. When the helm refuses, the same save goes
out again on each repeat until the key is released.

## Details

Bucket: `other`. At most repeated refused writes; nothing is saved wrongly.

NOTE: This item also covered Enter held on the Save as template button, whose repeats tried to save before a name was
typed. That part is fixed: a held key no longer acts where focus moved while it was down (R-TJPYT). What is left is an
Enter first pressed in the name field itself.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-5/l9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `text_input.rs`'s module docs accept repeats for an editor that is refused while its save
is in flight, naming Rename; that does not cover repeats after a refusal. `R-9K1CK` does not name this panel.

Location: `crates/gui/farhelm-gui/src/templates/save_panel.rs:104`

SavePanel::new matches 'TextInputEvent::Submitted { .. }' and calls save() whatever 'held' says (save_panel.rs:103-107).
save() blocks only while 'saving' is set, and settled() clears it on a refusal, so the next repeat sends the PUT again.
text_input.rs, 'A held Enter', leaves the choice to each editor; the launcher's own fields, the model field, the sign-in
form and Settings search all skip held repeats.

Verify: read the subscription. No test in save_tests.rs holds Enter in the name field across a refusal.

Fix: match Submitted { held: false } only.

Confidence: likely. The event path is confirmed from source; the whole sequence in the launcher was not run.

Possible cover: text_input.rs's module docs accept repeats for an editor that is refused while its save is in flight,
naming Rename; that does not cover repeats after a refusal. R-9K1CK covers new questions and confirmations, not this
panel by name.
