# On Linux, Ctrl+Insert with nothing selected clears the agent's draft or interrupts its turn

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On Linux, Ctrl+Insert is a second, older key for Copy. In the prompt editor of a directly integrated agent, pressing it
with nothing selected does what Ctrl+C does there: it clears what the user has typed, or, with an empty editor, stops
the agent's running turn. Someone who thinks text is selected, for example after highlighting something in the
transcript or having lost the selection, loses the turn to a key that everywhere else only copies.

## Details

Bucket: `other`. It needs an uncommon key on Linux with nothing selected. The cleared draft can be recalled; the
interrupted turn cannot be resumed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-5/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-DBDAA (direct_agent/INTERNALS.md) gives this behavior to Ctrl+C and says "ordinary
copying, menu handling and typing are unchanged". It does not mention the second Copy key.

Location: `crates/gui/farhelm-gui/src/components/text_input.rs:1378`

The Linux interrupt does not look at the key. on_interrupt's Linux arm captures Kit's Copy action
(crates/gui/farhelm-gui/src/components/text_input.rs, `Some((Platform::Linux, handler))` in TextInput::render) and runs
the owner's handler whenever selection_empty is true. Kit binds two chords to that action off macOS: ctrl-c and
ctrl-insert (gpui-base-1.1.0 src/input/base/state.rs:308 and 319, comment 'Ctrl+Insert copies, Shift+Insert pastes').
The app does not rebind ctrl-insert in text fields: it is in neither TEXT_FIELD_KEYS (actions.rs:325-333) nor
control_key_bindings (text_input.rs), and a search of the GUI crates and the product spec finds no other mention of it
as a Farhelm key. The composer installs the hook (direct_agent/view.rs:8325); its handler (`interrupt`,
direct_agent/view.rs) clears a non-empty draft, else calls cancel_turn. The Mac arm matches the ctrl-c keystroke itself,
so it is not affected. Why it is wrong: R-DBDAA (direct_agent/INTERNALS.md) gives the behaviour to Ctrl+C and says
'ordinary copying, menu handling and typing are unchanged'. The field's own docs describe only Ctrl+C ('Ctrl+C is Kit's
Copy on Linux, which with nothing selected writes nothing, so taking it there loses nothing') and do not account for the
second chord. The accidental interrupt cannot be taken back; the cleared draft can (Up recalls it). How to verify: by
source; or in the composer tests, press ctrl-insert with no selection under the Linux rule and count handler runs. The
existing tests press ctrl-c only as far as the search shows. Fix: on Linux, act only when the chord is ctrl-c, for
example match the key-down as the Mac arm and the Linux prefix do, before Kit's binding consumes it, or give ctrl-insert
its own binding in the text field context that only copies.

Reviewer's bucket suggestion: other: Linux desktop app only, which the source docs call unsupported today
(text_input.rs, 'Line breaks' note), and it needs an uncommon key with nothing selected. Confidence: confirmed from
source, not run. Possible cover: none known.
