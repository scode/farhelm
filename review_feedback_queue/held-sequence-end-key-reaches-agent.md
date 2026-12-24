# Holding the Enter or Escape that ends a quick-launch sequence sends repeats to the agent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user finishes or cancels a quick-launch sequence with Enter or Escape and holds the key a moment too long. The key's
repeats go to the agent in the focused terminal. Enter can submit a half-written draft or accept the choice the agent is
showing, and Escape can interrupt its turn. If the new session opens while Enter is still held, its agent gets the
repeats.

## Details

Bucket: `highest`. An unintended Enter can accept a permission prompt an agent is showing, and Escape can interrupt its
turn. The route into the terminal is established from source; what the agent does depends on what it shows. Between
`highest` and `high`, the higher was taken because approving an agent's request without meaning to has a security
impact.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-1/f2`, `gui-templates-3/l5`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `R-APRGK` says Escape "cancels and is consumed" and `R-22S0V` that held keys "never launch
again"; neither accepts the repeats reaching a program.

Location: `crates/gui/farhelm-gui/src/templates/armed.rs:329`

on_key (templates/armed.rs:292) calls end() on Key::Enter (:329), Key::Escape and Key::Prefix (:334), and end() (:347)
calls actions::disarm_key_capture (:349), so the slot is Idle for the next key-down. The is_held guard (:308) protects
only while the sequence is armed. For a repeat, actions::intercept (actions.rs:625) finds nothing to stop it: captured()
returns false when nothing is armed (actions.rs:1065); focus::note_press (focus.rs:348) swallows a repeat only when
moved.closing is set, and layers::hide_pill (layers.rs:2299) does not set it; plain Enter and Escape are not
ONCE_PER_PRESS actions. The terminal keeps focus and its key mapping sends held keys to the program by design
(farhelm-input-mapping/src/keys.rs:47, "is_held suppresses app shortcuts, not terminal repeat"). A held second prefix
does not reach the terminal's program, since BeginSequence is a once-per-press action there; in a launcher field it arms
a new sequence, which is a separate defect in the launcher's text fields.

Routes: (1) into the terminal the sequence began in: Escape on any sequence; Enter with nothing queued; Enter on a
sequence that launches out of sight, until the reply moves focus. (2) into the new session's terminal: on success
launcher/launch.rs:1164 selects the session, held repeats do not count as moving on (focus.rs, note_press returns before
advancing the count), and focus::choose_terminal (focus.rs:648) moves focus without arming the guard. With naming on,
the naming dialog opens instead, and the held Enter closes it. (3) in the open launcher: the repeat of the cancelling
Escape reaches layers::dismiss_top (layers.rs:1812), which has no held-key check, so the launcher closes. When Enter
opens New or Templates, the repeats go to that dialog, whose fields and buttons ignore held Enter.

Rules: R-TJPYT (focus/INTERNALS.md), "A held key's repeat never crosses a focus handoff", is contradicted by route 2.
For route 1 focus does not move, so the nearest rules are R-APRGK (Escape cancels and is consumed) and R-REG31, which
stops a held or double-tapped Escape after a dialog, menu or dictation ends "so a double tap cannot interrupt an agent
in its terminal"; the pill is not a layer (R-TP5EW), so this is an uncovered case with the same harm. The app already
arms this guard for things that are not layers: ending dictation (actions.rs:822), closing a pane inside the launcher
(launcher/view.rs:247, :252) and a drag (session_list/pin_drag.rs:1015).

Tests: escape_cancels_and_never_reaches_the_program and enter_ends_the_sequence (templates/armed_tests.rs) send one
fresh press and assert no program input; modifiers_alone_and_held_repeats_change_nothing sends held repeats only while
still armed. None sends a held Enter or Escape after the end, so the suite passes with the leak.

Verify: in a test, arm from the terminal, press escape, then send a held escape and read program_input.

Fix: call focus::note_closing when a sequence ends on Enter, Escape or a second prefix. note_press records the press
before the key capture runs (actions.rs:631-632), so the guard then holds the right key, and its repeats are stopped
before any binding. Do not arm it for a key that cancels the sequence and passes on to its target. Add tests for each of
the three keys. The guard does not cover a separate Mac route in which a held Cmd+X in a launcher field cuts and then
arms a sequence.

Confidence: confirmed from source; not executed.

Possible cover: none known. R-08A13, R-ZTWH0, R-17VXP, R-Y35VV, R-22S0V and R-6V6DF were read and none accepts it.

Second route, merged when recorded: Holding the Escape that cancels a sequence also closes the launcher and drops its
draft

Location: `crates/gui/farhelm-gui/src/templates/armed.rs:329`

armed.rs on_key ends the sequence on a fresh Escape (the Key::Escape arm, about 329) through end(), which disarms the
key capture and hides the pill. It never calls focus::note_closing, the only thing besides cancelling dictation that
makes repeats of a closing key be swallowed (focus.rs note_closing and Closing::repeated_by). focus::note_press cleared
any earlier guard on the fresh press, so the next repeat is not swallowed; the capture is idle, and Dismiss is not in
ONCE_PER_PRESS (actions.rs:1118-1154), so intercept lets it through to the escape binding (actions.rs:513). The root's
Dismiss handler (focus.rs:1030-1034) calls layers::dismiss_top without checking for a repeat. The launcher's hook
(launcher/view.rs:234-259) keeps the dialog only for a write in flight, open command results or the save panel, and
otherwise answers Close, which drops the draft without asking. Where command results are open, the first repeat closes
them and arms the guard, so the launcher survives. R-RPNXY says Escape closes one layer at a time and focus.rs's Closing
doc promises a held Escape 'closes one layer and then reaches nothing'; R-APRGK says Escape cancels the sequence and is
consumed. Verify by reading those lines; no armed_tests or dispatch_tests case repeats Escape after the sequence ends
(escape_cancels_and_never_reaches_the_program presses it once). A held Enter is safe in the launcher because its fields
and buttons ignore repeats (R-9RDJC).

Fix: arm the same guard when a sequence ends on a key it consumes. That also stops the repeats that otherwise reach the
agent in the focused terminal.

Confidence: confirmed by source; not executed.
