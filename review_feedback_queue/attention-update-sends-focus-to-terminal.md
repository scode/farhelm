# Updating a host from the attention list throws focus into the terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The list of hosts that need attention shows two hosts with an Update button. A keyboard user tabs to the first and
presses Enter. The button goes away as the update starts, and focus silently jumps to the terminal of the session that
is open on the right. They press Tab and Enter to go on to the next host. The agent in that terminal gets those keys,
and the Enter can submit a half-written prompt or accept the choice that the agent has highlighted.

## Details

Suggested bucket: `other`, though `high` would be more consistent: triage gave `high` to
`choosing-waiting-request-sends-focus-to-terminal.md`, where the same stray key can reach a running agent. It needs
keyboard use, and the user has to type before noticing. Triage could rate it higher, since a stray Enter in an agent's
terminal can accept something. Confirmed from source for the focus move. What the agent does with the keys depends on
what it shows.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

A requested update makes the host's row a working row at once, and a working row has no button
(`session_list/attention.rs:991`). The button's handler (`:987`) starts the update and moves no focus. Outside a dialog,
focus whose control goes away returns to the open session's terminal and not to a nearby control (`focus.rs:2208-2217`).
Update all and Always update behave the same way when their buttons go.

The same Update button in the Hosts panel does move focus on purpose, to the host's menu button, because otherwise the
progress takes the button's place, "which would leave focus nowhere" (`hosts/update.rs:365-409`). The attention list's
own close button also names a target (`session_list/attention.rs:630-638`).

Possible cover: R-S0XCJ (`CONTRACT/keyboard-focus.md`): "because focus returns home on its own, a key the user presses
then can occasionally land in a terminal unexpectedly. That is accepted in exchange for never having to click back into
the terminal." That is about an occasional effect. Here every press of the button causes it, in the middle of a list the
user is working through.

Verify with a test that focuses a row's Update, presses Enter and checks which control has focus. Fix: move focus to a
control of the same row that stays, and for Update all and Always update to a control in the list's header that stays.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
