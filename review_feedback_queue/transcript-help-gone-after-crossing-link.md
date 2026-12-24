# In a direct agent's transcript, a line's hover help stops appearing after the pointer crosses a link in it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a directly integrated agent's transcript, pointing at a foldable line or tool-call title shows its help. After the
pointer moves onto a link in the same line and back, the help no longer appears until the pointer leaves the line and
returns. The arrows beside a wide table's scrollbar lose their help the same way once the table was panned to its end
and back.

## Details

Bucket: `other`. Explanatory text is missing until the pointer leaves the line or arrow. Clicks and panning work.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-2/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Two queue files are close but have other causes and triggers:
trailing-transcript-links-folded-at-not-cleared.md (help held back after toggling a row) and
trailing-direct-agent-scroller-missing-hover-modality.md (hover dropped by a key press).

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:7114`

Details, lines: view.rs:6968 and 7114 wrap the line in with_hover_help only in frames where links.line_help
(links.rs:947) is true. It is false over a live link and, on a folded line, anywhere but the label; hover changes
notify, so the view redraws without the listeners. The line keeps its element id and its GPUI element state.
vendor/gpui/src/elements/div.rs:3302-3320 keeps the was-hovered flag in that state, touches it only in frames that have
a hover listener, and calls the listener only when the value changes. Sequence: (1) listener present, pointer on the
line: flag true, help shows. (2) Pointer onto the link: no listener is drawn, the flag stays true, the keyed
TooltipOwner is dropped, and its release removes the entry from LayerStack::hovered (tooltip.rs:504-530). (3) Pointer
back on the plain text: the listener returns with a new owner, is_hovered is true and so is the flag, so hover_began
never runs. hover_moved (tooltip.rs:535) runs but does not add an owner missing from `hovered`, so no help is chosen.
Leaving the line redraws it with the listener and resets the flag. A key press also ends the hover, so a later move
brings the help back.

Details, arrows: table_rail (view.rs:7520) draws each arrow with the same id in every frame but returns it without
with_hover_help when there is nothing more on that side (view.rs:7546). The table can be panned with the pointer resting
on an arrow: TableBlock::prepaint (grid.rs) registers the table's wheel area over the whole block, the scrollbar row
included; under_pointer (grid.rs:382) uses should_handle_scroll, which the arrow's ordinary hitbox does not block;
table_wheel (view.rs:7666) then pans on a sideways swipe or Shift+wheel. Neither a scroll event nor the Shift key counts
as keyboard input (vendor/gpui/src/window.rs:6829), so neither resets the hover. Sequence: right arrow hovered, flag
true; pan to the end, no listener, owner dropped, flag still true; pan back, listener and new owner, flag already true,
so hover_began does not run. The left arrow does the same when the table is panned right, back to the start and right
again. An arrow that has not yet had help under this pointer is not affected: its flag is false and the paint-time check
starts the hover. Dragging the scrollbar does not reach it, because the pointer is then not resting on the arrow.

Rules: R-7WYCK (CONTRACT/desktop-chrome-and-ui.md:695), hover text appears about 300 ms after the pointer rests on a
control that has it; R-4J7VJ. The known deviations listed in tooltip.rs's module NOTE do not include this. Tests:
a_drawers_head_says_what_a_click_does (direct_agent/tests.rs:12342) hovers once; only_whole_disclosed_targets_link
(tests.rs:10965) goes from label to link and checks that help is gone. In the tests read, none returns to the line. A
search of direct_agent for the arrows' help text and ids found only view.rs, so no test there names them. Verify: extend
either test by resting on the line's plain part after the link and checking the tooltip after HOVER_DELAY; for an arrow,
pan by wheel to the end and back with the pointer on it. Fix: keep the listeners wired in every frame and let the help
itself be absent, or have hover_moved start a hover for a hovered owner that is not in `hovered`. The second needs a
pointer move after the help returns, so it leaves an arrow under a still pointer without help; the first covers both.
Established from source; not executed.

Reviewer's bucket suggestion: other - missing explanatory text, recovered by leaving the line or arrow; clicks and
panning are unaffected. Confidence: confirmed from source. Possible cover: none known.
