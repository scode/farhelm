# Holding Enter on an approval answer, Clear or Dismiss types repeated Enters into the session's agent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A keyboard user presses Enter on an approval card's Allow, on the marked bar's Clear or on a notice's Dismiss, and holds
the key a little too long. The control goes away, focus returns to the open session's terminal by itself, and the
still-held key types Enter into the agent. That can submit an unsent draft or accept the highlighted choice of a
question the agent is showing.

## Details

Bucket: `highest`. The harm is the same as for a held Enter on a session row: input the user did not give can submit a
draft or accept an agent's prompt. R-S0XCJ may accept part of it, which argues for high. What a given agent does with a
bare repeated Enter was not checked.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-layers-focus-3/f3`, `gui-layers-focus-4/f3`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-S0XCJ (CONTRACT/keyboard-focus.md) may cover this: "Accepted gap: because focus returns
home on its own, a key can occasionally land in a terminal unexpectedly. That is accepted in exchange for never having
to click back into the terminal." Its causes include a focused control that the user closed or that went away on its
own. It doesn't mention held repeats, which R-TJPYT (focus/INTERNALS.md) forbids to cross a focus handoff, and
swallowing only repeats would cost no click. The two rules disagree, so triage should decide.

Location: `crates/gui/farhelm-gui/src/focus.rs:2071`

the approval region is not a layer (R-YNWCW), so a card leaving calls neither close_taking nor return_to, and
note_closing (focus.rs:283) is never reached: nothing arms the held-repeat guard. Route: focus on an answer button (Tab
reaches it with no dialog open; on macOS with Keyboard navigation or Option-Tab) -> Enter -> Region::answer
(approvals/region.rs:351) -> answers::send. The buttons stay focused but busy while the answer is out (region.rs card(),
busy). When the helm's pushed collection drops the request the card is not drawn, GPUI reports focus lost, and recover
(focus.rs:2071) applies Move::Recover to the resting place, which is home, the selected session's terminal. The held
key's next repeat passes note_press unswallowed and is sent by the terminal (terminal/attached.rs:2491, `program_input`;
`map_key`, farhelm-input-mapping/src/keys.rs:116, uses is_held only for app shortcuts). If another request waits, its
card is drawn instead and recovery still goes home, since recover looks for a closest control only inside a layer.
R-TJPYT (focus/INTERNALS.md) says 'the coordinator keeps a held repeat from crossing the focus handoff (the answering
Enter's auto-repeat must not submit a terminal's draft)'; an approval answer is an answering Enter in the plainest
sense. approvals/region_tests.rs:1524 guards a held Enter only for Add host, which opens a dialog. Verify by reading, or
with a focus test: home on a recording terminal, focus on a control outside any layer, press Enter, stop drawing the
control, send a held Enter, assert the terminal saw nothing. Fix: when recovery sends focus to a terminal home, arm the
guard for held repeats of the last press only (note_closing(true, ..)). That leaves a fresh key alone, so it keeps what
R-S0XCJ wants. It is separate from the guard needed in choose_terminal, for a held Enter on a session row.

Reviewer's bucket suggestion: high; highest is arguable for the same reason as for a session row (input the user did not
give an agent). Confidence: likely. Unverified premises: that the helm drops the answered request before the key is
released (a local round trip against the system's repeat delay plus the hold), and what a given agent does with a bare
repeated Enter. The missing guard itself is confirmed by source. Possible cover: R-S0XCJ (CONTRACT/keyboard-focus.md),
accepted gap; R-TJPYT pulls the other way, so the two rules disagree about this case.

Other page controls that remove themselves take the same route, with no reply to wait for: Clear on the marked bar
(session_list/marking.rs; `the_bar_replaces_the_heading_and_the_cut_band_stays` shows focus landing in the terminal
after Clear) and Dismiss on the terminal's tunnel notice (terminal/tunnels.rs, `notice_element`). The button acts on the
fresh key-down and clears itself, and the next frame's focus-lost report sends focus to the terminal. `settle_home`
(focus.rs:974) moves focus home without calling note_closing either. The existing held-key tests all close a layer
first. If the behavior is meant to be accepted, R-TJPYT should say that recovery is excepted.
