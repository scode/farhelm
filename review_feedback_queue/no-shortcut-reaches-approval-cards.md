# No key reaches an agent's approval card from a terminal or a dialog

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A keyboard user is typing to one agent when another agent asks for permission, and a card appears at the top of the
window. Tab and Escape go to the program in the terminal. The list of shortcuts mentions no key for requests, and
nothing on the card names one. If a dialog is open, Tab stays inside it. Without a mouse the user cannot answer, and
after nine minutes the request is refused as unanswered and the agent's work fails.

## Details

Suggested bucket: `high`. Answering agents is a main task, and here it is blocked for keyboard-only users. `other` is
arguable, since a pointer answers with one click. Confirmed from source that no shortcut exists and that Tab does not
get there from a terminal or a dialog.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

None of the app's bindings concerns approvals (`actions.rs:515-600`), and the shortcuts dialog lists none. A focused
terminal gives Tab and Escape to its program (`actions.rs:1411-1430`). The cards are not a layer, so a dialog's Tab
order and the return of focus pass over them (`focus.rs:115-119`), and a test says that Tab in a dialog "never reaches
the card" (`layers_tests.rs:4721`). When focus is elsewhere on the page and no dialog is open, Tab does reach the card.

There is no obvious way back either: on a card Escape is swallowed (`layers.rs:3351-3356`). R-DKHMF sets the nine
minutes. That an arriving card takes no focus (R-GF2M4) is right and should stay.

Possible cover: R-54J4H (`CONTRACT/keyboard-focus.md`) says that a waiting item is reached "with the pointer or a
shortcut that answers or focuses it" and notes as a known gap that it "does not settle how each kind of waiting item
announces itself, or which shortcuts reach it". That is an open question without a reason for accepting it. The queued
plan `plans/queue/approval-cards-tell-everything.md` says that it does not build the shortcut.

The missing way out of a terminal is recorded separately. A general exit key would help here only partly, since the user
would still tab through the window, and it would not help from a dialog.

Verify by focusing a terminal, having an agent ask for approval and trying to answer it by keyboard. Fix: one app
shortcut that focuses the open card, but not an answer button that a stray Enter would press. It should work from
terminals and dialogs and be shown on the card and in the shortcuts dialog. Escape on the card should then return focus
to where it was.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
