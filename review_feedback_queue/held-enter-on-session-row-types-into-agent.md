# Holding Enter on a session row or terminal tab types repeated Enters into its agent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A keyboard user who reaches a session in the sidebar with Tab and holds Enter past the system's key-repeat delay opens
the session, and the same held key then keeps pressing Enter inside the agent's terminal. That submits whatever unsent
draft is in the agent's prompt, or accepts the highlighted choice of a question the agent is showing (for example a
permission prompt). The user pressed Enter only to open the session.

## Details

Bucket: `highest`. Repeated Enters the user did not mean for the agent can submit an unsent draft or accept a permission
prompt. The keystroke route is established in shipped code. That an agent's permission prompt accepts a bare repeated
Enter was not checked; without it this is high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-S0XCJ's accepted gap concerns focus going home when nothing holds it, not a session or
tab the user chose (R-CAC7H). R-TJPYT requires the guard that is missing here.

Location: `crates/gui/farhelm-gui/src/focus.rs:648`

R-TJPYT (crates/gui/farhelm-gui/src/focus/INTERNALS.md) says 'A held key's repeat never crosses a focus handoff; a fresh
press or a click ends the guard' and 'for Enter and every other key the coordinator keeps a held repeat from crossing
the focus handoff (the answering Enter's auto-repeat must not submit a terminal's draft)'. The guard is armed only when
a layer closes (note_closing, focus.rs:283, from return_to at focus.rs:1994, layers.rs:1714 and a few layer and drag
owners) or dictation is cancelled (note_voice_escape). choose_terminal (focus.rs:648) moves focus from a page control to
a terminal and arms nothing. Route: the session row is a list row whose fresh Enter acts on key-down
(components/list_row.rs:171 -> components/mod.rs:478, which ignores held repeats only while the row itself has focus) ->
session_list/row.rs:540 selection::switch_to -> selection.rs:351 choose -> session_pane.rs act_on_choice ->
focus::choose_terminal. For the session already open (R-CAC7H includes it) the terminal is mounted, so focus moves at
the next render. The next auto-repeat: note_press (focus.rs:344) finds no closing guard and does not swallow it;
intercept (actions.rs) stops a repeat only for a once-per-press action, which plain Enter is not; the focused terminal's
key listener (terminal/attached.rs:2491, program_input) passes is_held to map_key
(farhelm-input-mapping/src/keys.rs:116), which uses it only for app shortcuts, so Enter is sent. Both supported
platforms report the repeats as held key-downs (vendor/gpui_platform_linux wayland/client.rs:2282,
vendor/gpui_platform_macos events.rs:151). Same shape: Enter or Space on a focused terminal tab
(components/tab_strip.rs:162 -> terminal/set.rs choose -> choose_terminal). The quick switcher is covered, since its
dialog closes. Not affected: a directly integrated agent, whose prompt editor submits only on a fresh Enter
(direct_agent/view.rs:8257-8259), so this is limited to sessions and tabs shown as terminals. Verify by reading, or with
a focus test like focus_tests.rs:1838: focus a page row, press Enter so it runs choose_terminal, send a held Enter and
assert that the recording terminal saw nothing. The held-key tests in focus_tests.rs (1838-2301) all close a layer
first, so none covers this. Fix: arm the guard for held repeats only (note_closing(true, ..)) where a control's own key
press chooses the terminal. Not blindly inside choose_terminal: the previous/next tab chords also go through
terminal/set.rs choose (set.rs:1408, step), and R-T9ZRX (CONTRACT/terminal-tabs.md) has them repeat while held, which a
guard armed there would swallow (a swallowed key is stopped before its physical-key row runs, actions.rs intercept).

Reviewer's bucket suggestion: highest, with uncertainty: an agent can act on input the user did not give it (a submitted
draft or an accepted permission prompt). The keystroke route is established in shipped code; that a given agent's
permission prompt accepts a bare repeated Enter is agent behavior not checked here. Without that part it is high.
Confidence: confirmed by source, not observed during execution. Possible cover: R-S0XCJ (CONTRACT/keyboard-focus.md) has
an accepted gap: 'because focus returns home on its own, a key can occasionally land in a terminal unexpectedly.' It
concerns focus going home by itself when nothing holds it, not the app moving focus because the user chose a session, so
it does not accept this. It may accept the neighbouring case where Enter removes the focused page control (dismissing
the last notice) and focus recovers to the terminal. Contrast: the quick switcher is a dialog, so its pick closes a
layer, close_taking calls return_to, and return_to's first statement is note_closing (focus.rs return_to), which records
the Enter; its repeats are swallowed until a fresh press or a click. A session row closes no layer, so nothing records
its Enter. R-S0XCJ, full detail text reread: every listed cause is focus going home when nothing holds it. R-CAC7H is
the separate rule for choosing a session, and carries no such acceptance; R-TJPYT covers 'Enter and every other key'.
Its two enforcing tests both close a layer, so the rule's enforcement does not cover this handoff either. Two
neighboring cases need the same guard, but not in the same place: focus recovering to the terminal after a page control
or approval card with focus goes away, and the key that ends a quick-launch sequence. note_closing(true, ..) swallows
held repeats of the last fresh press, and note_press records that press before the key capture, a binding or a control
sees it (focus.rs note_press; actions.rs intercept), so the recorded key is right in all three cases. But the cases
share no code path: this one moves focus in choose_terminal; the vanished control moves it in recover; the quick-launch
sequence moves no focus as it ends. There on_key (templates/armed.rs:329-337) disarms the capture on Enter, Escape or
the prefix and answers Consumed, the terminal has held focus all along, and the next repeat finds neither a capture nor
a guard. So a check that focus changed since the press would cover the first two but not the sequence, which needs its
own call where on_key ends the sequence. The arming points must leave repeating tab chords alone, as said above.
