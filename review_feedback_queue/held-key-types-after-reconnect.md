# A key still held when the helm connection drops and returns is typed into the terminal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user dictating by holding a chord such as F5 may still be holding it when the app loses its helm connection and
reconnects. The recording is gone, and the key they are still holding then repeats into the agent's terminal as if they
had pressed it there.

## Details

Bucket: `other`. One key must be held through a break and a reconnect, and the established result is stray repeats in a
terminal. A repeat that answered a permission question there would make it `highest`; no such route was shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-2/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-S0XCJ's accepted gap may cover it, but R-TJPYT and R-6VHWT promise the guard for held
repeats, so the match is not clear.

Location: `crates/gui/farhelm-gui/src/actions.rs:1044`.

While a chord or cancelling key is down, VoiceKeys.held makes `voice_cancellation` (`actions.rs`, about 762) swallow its
repeats. When the channel leaves Connected, `session::receive` (`crates/gui/farhelm-gui/src/session.rs:228-247`) retires
the session, calls `layers::close_all` and then `actions::reset_key_capture`, which replaces VoiceKeys with its default
(`actions.rs:1044`), so the held key is forgotten. Nothing takes over: `layers::close_all` (`layers.rs:1780`) does
nothing with no layer open, and the closing guard is armed only for a layer that is closed; a chord starts a recording
only when no focus-taking layer is open (`voice_key_down`, 809), so in the ordinary case none is. After the reconnect
the pane makes the still-selected session's terminal home again ('a reset drops the mounted terminals ... while the
selection stays', `crates/gui/farhelm-gui/src/session_pane.rs`, before the last `focus::set_home` of the function) and
`settle_home` (`focus.rs:974`) sends focus there without user input. The next repeat has `is_held` set: `note_press`
finds no closing guard, `voice_cancellation` finds no match, `voice_key_down` returns false because of its `is_held`
check, and `runs_once_per_press` covers only once-per-press actions, so it reaches the terminal's listener, whose
`program_input` passes held keys on (`terminal/attached.rs:2114`). The same handoff is unguarded for any other key held
across a reset outside a layer: a letter being consumed by an armed template sequence (the capture slot is cleared in
the same function) or typed in a page text field.

R-TJPYT: 'the coordinator keeps a held repeat from crossing the focus handoff'. R-6VHWT: 'consume the cancelling press
and its repeats in Farhelm, even if the modifier comes up first'.

Limits: the default voice shortcut is a lone modifier, which sends no key-downs, so the voice case needs a rebound chord
or an ordinary key held after cancelling a hold. The key must stay down until the reconnect. A directly integrated
agent's question keys ignore held repeats (`direct_agent/view.rs:4405`).

Verify by reading, or with a test that presses a key, drives the connection to Reconnecting and back with a terminal as
home, sends a held repeat and asserts that the terminal saw nothing. `session_tests.rs:437` covers the capture's
disarming, not a key still held afterwards.

Fix: arm the coordinator's held-repeats-only guard for the last pressed key when the UI session resets, whether or not a
layer was open.

Confidence: likely. The key route and the return of focus are confirmed from source; whether a user holds a key that
long is the unverified premise.

Possible cover: R-S0XCJ (`CONTRACT/keyboard-focus.md`): 'Accepted gap: because focus returns home on its own, a key can
occasionally land in a terminal unexpectedly. That is accepted in exchange for never having to click back into the
terminal.' Focus does return home on its own here. Against it: R-TJPYT and R-6VHWT speak specifically of held repeats,
and guarding them costs no extra click, which is the reason the gap gives.
