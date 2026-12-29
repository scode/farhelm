# A replaced no-room draw can make Enter set a different model from the one highlighted

Reviewed commit: 52dfe9ad3074ea1c204f3b48a8b90af782efa9c6

## TLDR

An open model menu can stay visible while Enter uses the agent’s replacement setting instead of refusing the withdrawn
one.

## Details

Review composer-4/l3 at 52dfe9ad3074ea1c204f3b48a8b90af782efa9c6

All paths under crates/gui/farhelm-gui/src/direct_agent unless noted. Static analysis only. slash.rs:1448-1454 clears
presented and marks the draft hidden when a key drew a layout without room. As ../prompt.rs:1455-1469 and R-TS3VJ
explain, this callback runs before the dirty redraw, even if the no-room frame never goes up. If the prompt area shrinks
back before that request (e.g. a waiting request disappears), the redraw shows the original frozen menu. Its own
presentation callback is one request later. In between, slash.rs:1538-1540 routes Enter to Draft, bypassing the visible
row. A typed /model x with a changed option ID but the same choice x therefore passes view.rs:6451-6459 without checking
the withdrawn row. view.rs:4787-4815 and slash.rs:889-893 send the new option ID. Synthesis also found that even with
unchanged metadata this bypasses the offscreen check for a typed /clear when the default was scrolled away in a long
list of matches and remains out of view after the replacement redraw. The live draft parser returns NewConversation
(slash.rs:866-874) rather than revealing the row (1558-1568). This would clear an idle conversation despite the unseen
default. Whether the specific scroll offset persists through temporary lack of room depends on the retained
ScrollHandle. The option-ID case requires no scroll assumption. Additional source check confirms
vendor/gpui/src/window.rs:2381-2418 takes the callback list before drawing and presenting the replacement, leaving its
callbacks until another request (2441-2448). slash.rs:1739-1762 clears hidden only at that later callback. Compare
tests.rs:30189 reused_choice_id_under_another_setting_requires_presentation with the replaced draw in R-TS3VJ. R-51AQN
requires a presentation without room, and R-YT23K keeps explicit checks. Invalidate this hidden admission if its
replacement redraw shows rows, consuming Enter until presentation when the last actual visibility is uncertain.

Suggested bucket: other, rare wrong setting change or unintended conversation reset, with no demonstrated loss of
durable work. Confidence: likely, depends on a key landing between the replacement redraw and its admission. The
callback ordering is documented.

Possible coverage: none
