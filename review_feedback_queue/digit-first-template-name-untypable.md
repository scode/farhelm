# A template whose name starts with a digit cannot be typed in a sequence, and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user names a template "3d-viewer" or "2-reviewers", presses the sequence shortcut and types the name. The first digit
is taken as a number key at once: the template on key 3 is queued, or "Unbound key 3" appears, and the rest of the name
becomes another word. Backspace does not remove the queued entry, and Enter usually refuses the sequence. On a French
keyboard layout, whose number row types é, è, ç and à, a name such as "évaluation" fails the same way. The template
editor accepts these names without a warning.

## Details

`Sequence::input` (`crates/gui/farhelm-gui/src/templates/sequence.rs:137-151`) queues `Entry::Number` for a digit key
whenever the word is empty. `classify` (`crates/gui/farhelm-gui/src/templates/armed.rs:110`) reports every unshifted
number-row key as a digit whatever character it prints; the test
`a_bare_digit_extends_a_word_with_its_printed_character` in `sequence_tests.rs` pins that a first key printing é queues
number 2. Words match a stored name exactly or by prefix, so the remaining letters find nothing.
`check_new_template_name` (`crates/farhelm-proto/src/launcher.rs:583`) refuses only whitespace, `/` and `\`, although
its stated purpose is to keep new names usable as one word in a sequence.

If the rest of the name matches another template, two wrong templates are applied and may be launched. That needs an
unlucky pair of names.

Fix, cheapest first: a short note under Name in the editor when the name starts with a digit; start a word when the key
prints a letter; or let the letters that follow a digit turn it back into a word when a stored name begins that way.
Verify with a template named `3d-viewer` and another on key 3.

Confidence: confirmed from source, not run. Suggested bucket: other; the names are uncommon and the template's own key,
the Cmd+J list and the `tl:` search still work. Possible cover: R-4SWP9 accepts only that names with spaces cannot be
typed. R-93XYS and R-1SFYJ specify the digit rule and the physical keys without mentioning such names.

Source: the whole-product user-experience review of the commit above; source analysis only.
