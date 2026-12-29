# Reopening a recalled fragment lets a model or effort fill take the arrows away from history

Reviewed commit: 9d0cfc453dca762633fb11d8272d77176bdf6f92

## TLDR

A model command filled from a recalled partial name shows choices during a history walk. Down changes the highlighted
model instead of returning to the user's draft.

## Details

Review composer-1/l5 at 9d0cfc453dca762633fb11d8272d77176bdf6f92 (fragment reopening, carried through
52dfe9ad3074ea1c204f3b48a8b90af782efa9c6).

Static trace under crates/gui/farhelm-gui/src/direct_agent/. With choices available and room, a typed /mo has reopen set
by view.rs:6342. Ctrl+C stores the clone before closing (5243-5249,6261-6269,2474-2480). Up from another draft restores
it with the walk still active (6175-6202). Enter reopens the command menu (4793-4807). After presentation the next Enter
takes Target::Row (4787-4789), bypassing the draft-only close at 4812. Run::Fill writes /model with a space and passes
false to follow_slash while browsing (6516-6537). slash.rs:1280-1296 still filters the existing catalog to its choices
before consulting may_open. Thus view.rs:5963-5972 takes Down for the menu. INTERNALS.md R-51AQN requires filling only
during a walk. Close the existing list on a setting fill during history, including selection by click. Compare
tests/slash_menu.rs:863-881, which uses a whole name with the list closed. Revision after checking attribution: #6812
view.rs:3871-3884 already reopens the fragment, and its lines 5275-5291 explicitly intend to leave the arrows to history
but 5095-5104 keep the open list when choices match. #6821 retains this behavior in Slash::change. Later bb9ca28f24
makes the exception explicit in INTERNALS.md:816. The later close at view.rs:4812 only covers the draft branch. The same
fill from a visible row still misses it.

Suggested bucket: other, recoverable by dismissing the list. Confidence: confirmed from source only.

Possible coverage: composer-4/l4 also involves may_open but concerns a missing choice list after late metadata outside
history. This path has choices throughout.
