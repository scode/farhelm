# One click deletes an older template for good, without a question or Undo

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a template they made in an older Farhelm. It still launches, but its command contains a character that
today's Farhelm refuses to save, such as an invisible space from a paste. In the editor, where other templates have
Delete with ten seconds of Undo, this one has "Delete permanently". One press removes its command, flags and first
message for good. Nothing asks first. A habitual or slipped press costs the template.

## Details

The button and its help are at `crates/gui/farhelm-gui/src/templates/editor.rs:1385-1410`. `delete_kind`
(`editor.rs:453-469`) chooses the permanent form when the stored template fails `check_template_shape`, because Undo
would have to save it back. The words and the red style are the only warning.
`a_template_failing_save_rules_is_deleted_permanently` (`templates/leave_tests.rs:767`) pins the behavior.

R-GAE06 (`CONTRACT/templates.md`) says that a template saved before the character rule still launches, so these are not
only broken templates.

To verify, press the button on a template with a zero-width space in its command and see that the delete is sent at
once. A fix asks in place, naming the template, with focus on Cancel. The queued plan `always-ask-before-hidden-loss`
does this for saved credentials after the maintainer agreed, and its pattern fits here. Allowing Undo to restore the
stored value unchecked would also do.

Confidence: confirmed from source. Suggested bucket: `highest`, with doubt. A saved template is the user's own work and
it is gone after one press. The label does say "permanently", and few templates are affected, so `other` can be argued.

Possible cover: R-NNAQK specifies the label and the missing undo and gives no reason for not asking. The filter
"Upgrades from older releases combined with another rare condition" may apply, since the template must come from an
older release, but whether an odd character counts as the second rare condition is unclear.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
