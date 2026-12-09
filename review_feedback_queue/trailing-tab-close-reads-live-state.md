# Terminal tab close decisions read live state instead of the frame the user saw

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Two places in terminal tab closing decide from state the user was not shown (the R-CYFE7 pattern). Whether a tab close
asks "Close Tab N?" follows the Skip session confirmations setting at the moment the press is handled, so a change made
elsewhere within about a frame decides it. And on a Mac, Cmd+W pressed while a shell tab is on screen can skip that tab
and open the session's Delete question when the session's unavailable card was decided just before the press but not yet
drawn; that Delete still asks, because tabs are open.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 2
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### Tab close decides whether to ask from the live Skip session confirmations value, not the drawn one.

Reviewer record `c02/f1` (finding); location: crates/gui/farhelm-gui/src/terminal/set.rs:666.

Reviewer's TLDR: Pressing a terminal tab's close button (in the strip or the new all-tabs list) or the close shortcut
decides whether to ask "Close Tab N?" from the Skip session confirmations setting at the moment the press is handled,
not as it was in the frame the user saw. Preferences are shared by every window and client, so if the setting is
switched on elsewhere within about a frame of the press, the tab's shell and everything it runs are killed at once
without the question the user expected. Every other skippable destructive control captures the setting with what it
drew.

crates/gui/farhelm-gui/src/terminal/set.rs:658-718, ask_to_close, computes `skips` from `session::current_store(cx)` at
call time (set.rs:666-669) and, when true, calls `set.close_tab(id, cx)` at once. Its callers pass only the drawn id,
label and anchor: the strip × (set.rs:1580), AllTabsMenu::close_tab (set.rs:2603-2615, from the row × at ~2690), and
TerminalSet::close_shown (set.rs:2327-2376), whose DrawnTab snapshot (set.rs:822-827) holds id, label and closable but
not the preference. Rules: crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-DT3YT ("Its handlers carry the drawn session
key, row, skip preference and the parts of the environment's state that determine the command");
CONTRACT/destructive-consent.md R-CR7XB detail (terminal-tab Close is a skipped prompt; "Each skipped action runs on the
first click through the ordinary action path, with consent from the state shown by that render"); R-MSEN9 ("When Skip
session confirmations skips a prompt, the click authorizes only the state the screen showed"). Compare
session_list/menu.rs:706-719 (`skips_questions` captured in the drawn target), session_pane/header.rs:606 and :810,
session_list/bulk.rs:825 and :880, session_pane/card.rs:624. The preferences row is shared by all clients
(crates/farhelm-helm/src/preferences/CONTRACT.md R-0SDB4), so a change from another window or device is an established
route. I found no test that changes the preference between a shown frame and the press (set/tests.rs's skipped-question
tests set it before drawing). Fix: capture `skips_questions` where the strip and the list draw (into the × closures and
into DrawnTab for the chord) and pass it to ask_to_close instead of reading the store there. The strip draws nothing
that reflects the preference, so the drawn value matters only in the sense R-DT3YT defines, which is part of why this is
not bucketed higher.

Reviewer's suggested bucket: other. The press is itself a close of the tab it names, and the processes ended are exactly
the ones that × or chord closes; what is lost is the confirmation in a one-frame cross-client race. Considered high or
highest because a tab close kills processes; not chosen since the user asked to close that very tab.

Confidence: confirmed (source reading; not executed).

proposed_drop: none.

possible_cover: none known.

### The close chord's inert check reads live state before the shown-frame check, so a Cmd+W aimed at a shell tab the user saw can become a session Delete.

Reviewer record `c02/f2` (finding); location: crates/gui/farhelm-gui/src/terminal/set.rs:2333.

Reviewed commit: e436376141366ab143fcf9145e256c8696b46e10

Reviewer's TLDR: On a Mac, Cmd+W pressed while a shell tab is on screen is meant to close that tab or do nothing, and to
fall back to deleting the session only when the main terminal, or the card covering it, is what the user saw. If the
session's unavailable card is decided (a host or connection blip) just before the press but is not yet on screen, the
press skips the tab and opens the session's Delete instead. Delete still asks while tabs are open, so the visible effect
is an unexpected Delete question for the whole session instead of the tab close the user aimed at.

TerminalSet::close_shown (crates/gui/farhelm-gui/src/terminal/set.rs:2327-2376 at the tip) returns false at
`if this.inert { return false; }` (set.rs:2333) before it consults `shown_choice`, the ActionFrame this commit added so
that the chord acts only on what is on screen (R-TS3VJ). MainView::delete_or_close_tab
(crates/gui/farhelm-gui/src/main_view.rs:195-209) treats false as "not aimed at a shell tab" and runs header Delete.
`inert` is set live by SessionPane::sync (session_pane.rs:564-570, `set.set_inert(unavailable, cx)`), and nothing
records whether a frame showing the card has been presented. The commit's own docstring on close_shown says the press
"must not fall back to deleting the session from a main terminal the user has not seen"; the R-M0DN7 exception
(CONTRACT/terminal-tabs.md, "while a card covers the terminal, the Mac's Cmd+W still deletes the session") describes a
card covering the terminal, and R-DT3YT / R-TS3VJ (crates/gui/farhelm-gui/src/prompt/CONTRACT.md) require acting on the
shown frame. The opposite direction (card just gone, inert now false, screen still showing it) is already refused
because the drawn snapshot's `closable` includes `!inert` (set.rs ~1638). No test covers the set going inert between the
shown frame and the press. Fix: keep the strip's inert flag in the drawn snapshot and decide the Mac fallback from the
shown value: a shown frame with a shell tab chosen and the strip not inert returns true (refuse) even if the set is
inert now; return false for inert only when the shown frame was drawn inert.

Reviewer's suggested bucket: other. The fallback reaches a Delete that asks while tabs are open
(CONTRACT/sessions-delete.md R-PAD9D) and the header's Delete acts on its own shown snapshot
(session_pane/header.rs:773-783), so the result is a misdirected question, not an unasked delete; the trigger is a card
decided within one frame of the press.

Confidence: confirmed (source reading; not executed).

proposed_drop: none.

possible_cover: none known.
