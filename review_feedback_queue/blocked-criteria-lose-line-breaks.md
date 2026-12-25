# A list typed into "What counts as blocked" is saved as one run-on line

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user writes their own rules for when an agent counts as blocked, one per line, in a box several rows tall. They
press Save, and the box now holds all the rules as one paragraph. Rules without end punctuation run into each other,
both for the user and in the text that agents get. New line breaks would be lost again. The box also does not mention
its limit of 1000 characters, which the user meets only as a refusal after Save.

## Details

The field is a growing multi-line input (`TextInputState::new_growing(4, ..)`,
`crates/gui/farhelm-gui/src/settings/ntfy.rs:606`). The helm normalizes every save with `split_whitespace().join(" ")`
in `normalize_blocked_criteria` (`crates/farhelm-proto/src/ntfy.rs`, about 231) and refuses more than
`BLOCKED_CRITERIA_CAP` characters. The reply's text then replaces the box's. `CRITERIA_HELP` (`settings/ntfy.rs:404`)
mentions neither. The test `custom_criteria_are_normalized_and_bounded` pins the collapsing.

Fix: keep line breaks in the stored text, and join the lines with a visible separator such as a semicolon only when
building the one-line instruction (`blocked_instructions` in the same file). Or say under the box that the text is saved
as one paragraph of at most 1000 characters.

Confidence: confirmed from source, not run. Suggested bucket: `other`: the words survive and only their layout is lost.

Possible cover: R-ANJE2 describes a one-line instruction and does not mention the user's line breaks. R-ZVSZZ says that
the wording is what the user wrote in Settings.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
