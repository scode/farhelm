# Screen readers do not get a text field's help

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader adds a credential in Settings, gives it a quick name and saves. The help of the name
field says that the name "Can't be changed after saving". Everyone else sees it when the field gets focus. This person
hears only the field's name, and learns the rule when they try to rename the credential. The ID of a custom agent and
the Host field of a tunnel have the same problem. Buttons do give their help to screen readers.

## Details

Suggested bucket: `other`. Likely. The unverified premise is that a screen reader does not read out the help card when
it appears as the field gets focus.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

A note in the shared text field says that the toolkit's input takes an accessible name but no description, so that its
help reaches assistive technology only as the tooltip, and calls this a gap that is "recorded rather than worked around"
(`components/text_input.rs:1033-1034`). Buttons do expose their help as a description.

Fields whose help states something that is nowhere else on screen: a credential's name
(`settings/credentials/editor.rs:469`), a custom agent's ID (`settings/custom_agents.rs:1027`, "The ID stays fixed after
saving"), and a tunnel's Host, which is a machine as seen from the other side (`components/tunnel.rs:207-216`).

Possible cover: the note is a comment and not a rule. R-R6TZG (`CONTRACT/keyboard-focus.md`) requires consent, warning
and status text to be exposed and does not name field help. `settings-token-clear-warning-silent.md` in this queue
mentions this limit in passing and is about two lines of visible text.

Verify with a screen reader on the credential name field, or by reading the field's description in the accessibility
tree. Fix: let the shared field expose its help as a description, which needs a small addition to the toolkit's input.
Until then, show the rules that matter as visible, labelled text beside these fields.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
