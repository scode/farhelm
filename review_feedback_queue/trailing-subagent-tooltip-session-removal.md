# A pushed session removal can leave the previous chat’s subagent tooltip on the next pane for one frame

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the open session disappears while a subagent’s hover card is visible, the card can briefly appear over the
replacement pane.

## Details

Review report chat-2/l10 on b16d5820cf1f01f704c6e14749b92d8b46495cb3

CONTRACT/session-view.md:512-518 permits automatic selection following external removal, without input to dismiss hover.
Under crates/gui/farhelm-gui/src, session_pane.rs:953-971,1351-1372 parks the old view and draws another pane.
direct_agent/view.rs:3680-3704 does not hide the help targets. The old view never reaches
direct_agent/view/subagents.rs:40-43 to withdraw them. layers/tooltip.rs:1059-1088 keeps a target and waits for owner
release, layers.rs:3292-3326 and layers/beside.rs:654-663 still place the card using its last bounds.
vendor/gpui/src/window.rs:4346-4351 retains the old frame through drawing. This differs from l3 (separate owners) and l4
(same view remains drawn). Check first paint after a pushed removal with a stationary pointer. Invalidate the previous
view’s targets when hidden or require fresh target tracking before paint. R-F20D9 requires same-frame removal. Synthesis
checked the independent dismissal premise. session_list/tests.rs:933-962 documents an input-free switch after a complete
listing. The explicit dismissal paths in layers.rs:1571,2070 and layers/tooltip.rs:757 involve opening a layer,
dismissal or a pointer press, none required for that switch. vendor/gpui/src/window.rs:4354 clears the previous frame
after the swap. The issue is limited to the first paint. The exact ordering of a particular fleet push relative to
stream shutdown has not been observed. Discovery corrected the frame citations to the vendored dependency selected by
Cargo.toml:293. The ordering is unchanged.

Suggested bucket: other, transient presentation. Confidence: likely, depends on no independent tooltip dismissal before
the first new pane render.

Possible cover: none

Proposed drop: none
