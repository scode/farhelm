# Holding Cmd+X to cut text in a launcher field also starts a template sequence

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, the user selects text in a New session field and holds Cmd+X slightly too long. The first press cuts the text,
then the repeat starts a template sequence, which takes whatever the user types next.

## Details

Bucket: `other`. The pill is visible and Escape recovers; the cost is some lost keystrokes.

NOTE: This item also covered route 2 below, on both platforms: a prefix held to cancel a sequence started a new, empty
one. That part is fixed: the key that ends a sequence does nothing more until it is pressed again (R-22S0V). What is
left is route 1, on a Mac.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-22S0V` ("Repeated held keys add nothing to a sequence and never launch again") is the
nearest rule and does not accept this.

Location: `crates/gui/farhelm-gui/src/components/text_input.rs:1334`

Launcher fields handle the prefix themselves (launcher/view.rs, launcher_input; TextInput::on_unselected_prefix). On a
Mac the wrapper catches Kit's Cut action whenever the selection is empty (text_input.rs:1334-1343); on Linux it catches
the chord's key-down (:1344-1356). Neither checks whether the key is held, and the handler dispatches BeginSequence,
whose main-view handler (main_view.rs:387) and armed::begin (templates/armed.rs) do not check either. The once-per-press
guard does not apply: actions::runs_once_per_press looks at the binding GPUI would try first, and in a text field that
is Kit's Cut (Mac) or the TEXT_FIELD_KEYS do-nothing row (Linux), not BeginSequence (R-QG05J: "where a deeper binding
takes the same chord (a text field's, say), its repeats keep coming").

Route 1 (Mac): selection present, fresh Cmd+X cuts, the held repeat arrives with an empty selection and arms the
sequence. Once armed, on_key consumes characters, digits, Space and Backspace. Route 2 (both): with a sequence armed, a
fresh prefix reaches Key::Prefix, which ends it and disarms the slot; the held repeat reaches the field and arms again.

Rules: R-NJ651, in a launcher field the prefix with a selection "keeps that normal Cut"; the ONCE_PER_PRESS comment for
BeginSequence (actions.rs) says a repeat arriving after a cancel "cannot arm a new sequence either", which is false in
these fields.

Tests: launcher/view_tests.rs::the_prefix_in_a_launcher_field_begins_a_sequence_only_with_nothing_selected sends only
fresh presses, and expects the Mac cut to arm nothing.

Verify by following a held repeat through actions::intercept and the two handlers.

Fix: in both handlers, take a held repeat with nothing selected without running the handler (focus::key_held on the Mac,
event.is_held on Linux), as on_interrupt and on_escape_when_empty do. Arming the held-key guard when a sequence ends
would cover route 2 only if it includes the second prefix, and would not cover route 1.

Confidence: confirmed from source for both handlers; that macOS delivers repeats of a held Cmd chord as key-downs is
taken from the comment on MAC_MENU_CHORDS in actions.rs, not checked.

Possible cover: none known. R-22S0V is the nearest rule and does not accept it.
