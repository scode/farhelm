# Tab can leave the end of a long completion and its caret out of view

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

If Tab fills more rows than the editor can show, the end of the command and the caret can be out of sight.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l65`, log line 152, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/components/text_input.rs:433-449`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
A long slash command can fill more rows than the editor shows. Tab puts the caret at its end but leaves the editor
showing the beginning, so the user cannot see where the next argument will go.

Details: At reviewed crates/gui/farhelm-gui/src/direct_agent/view.rs:1761-1774 (tip :2075-2088), the completion uses
components/text_input.rs:437-451 to reset the value and immediately call set_selected_range.

At tip :216,311-316 the editor grows to 12 rows then scrolls. A short drawn filter can expand to a long command or
setting (direct_agent/slash.rs:459-465, agent-supplied names and IDs up to 256 bytes at
crates/farhelm-proto/src/direct_agent.rs:65,822-824, longer after escaping). In gpui-base 0.9.1
src/input/base/state.rs:1297-1302,1412-1420 the offset resets to zero. Then state.rs:3613-3617 and movement.rs:85-95
explicitly scroll to the end. state.rs:3083-3093,3145-3167 clamps that deferred target to the old short text's scroll
range. element.rs:981-1015 follows the changed selection but :1057-1059 replaces the result with that deferred offset.
Only at :3737-3744 are new dimensions and the new selection stored, so a stable redraw has neither a changed selection
nor a resize to reveal it (:888-913).

R-51AQN direct_agent/INTERNALS.md:301-304 specifies completion with the caret after the choice. Its logical position is
correct. The issue is visibility. Have completion request caret reveal using the new layout, or make the selection
change without scheduling a scroll against the old layout.

Check first Tab from a short draft through a completion longer than 12 display rows using real text, asserting the end
caret is inside the editor.

Bucket: other.

Confidence: confirmed by source for a completion exceeding the editor viewport. Caveats: depends on pane width, font
size and supplied command length. No execution or claim about a particular agent. No lost text established.

possible_cover: l31 concerns undo, l63 ruled out the single-line-only reset mechanism and l64 concerns repeated
completion with correct previous geometry. proposed_drop: false. Basis: cited source and R-51AQN.

Citation correction: components/text_input.rs:433-449 at reviewed commit, :437-453 at tip. Cargo.toml:266-267 pins
gpui-base and gpui-component to 0.9.1. element.rs:3452-3472 computes the wrapped height only in prepaint, :3693-3699
captures the active selection and :3737-3744 saves it alongside the new geometry. state.rs:3031-3055 clamps the chosen
offset without requesting a later caret reveal. The old offset's range can be zero even with the new content
unambiguously taller than 12 rows. No change in bucket or confidence.

Additional source checks: R-51AQN at reviewed direct_agent/INTERNALS.md:214-217. gpui-base 0.9.1
src/input/base/mode.rs:220-235 caps growth by wrapped rows, state.rs:5300-5320 clips both axes, and
element.rs:2939-2949,4030-4038 paints the caret using the selected scroll offset. The plain composer has no extra
code-editor margin (element.rs:720-732).

At tip crates/farhelm-proto/src/text.rs:124-154 expands escaped spelling beyond the raw size. See
crates/gui/farhelm-gui/src/terminal.rs:113-123 for the text-size range and direct_agent/tests.rs:1397-1407 for a narrow
layout with larger type. The short completion check at tests.rs:4285-4319 covers focus and text but never requires
scrolling. This is confined to visibility after expansion beyond the visible rows. No runtime observation.
