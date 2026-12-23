# A permission answer outside the window's side edge counts as shown

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

With a wide sidebar in a small window, the session pane runs past the window's right edge. A permission question's
answers can then be partly or wholly outside the window, yet after 400 ms y, a, n, a digit or Enter in the empty prompt
editor approves or rejects as if they had been shown.

## Details

Bucket: `highest`. The reviewer suggested `other`. The commissioner raised it, because the result is an approval of an
answer that was not visible and the route is established in source, however unusual the layout. The reviewer's proposed
drop was only that the check predates the reviewed range, which is not coverage, so it was not taken.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `questions-and-guards/f4` (findings log line 23); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1410`. Source and contract analysis only.

Commit: the geometry check is from 3e000ee438 (#5849), which predates the range. 7b73315e2 (#5961) reworked the check
around it, added the 'uncovered' condition and the spec text on being out of view, and left this gap.

Details: RenderedAsk::whole (view.rs:1410-1425) compares an option only with the options list's own bounds.
record_options (1430) and presented (1444) use only that, and ask_uncovered (3934) tests live, inert, focus layers and
window activity, not position. The list itself can be off window: main-shell is overflow_x_scroll with a 320 px pane
floor (main_view.rs:291-306), and the stored sidebar width may be 656 (farhelm-proto ui_channel.rs:1009) at a 720 px
minimum window (bootstrap.rs:60). sidebar/tests.rs:582 asserts that layout: pane left 656, width 320, so 64 px visible.
R-N40W8 wants the option 'shown in full', and R-K1HWE a 'wholly visible, presented option' (its detail says 'in the
options viewport of an uncovered, active view', which the code meets literally). The ask bar tests put the pane wholly
inside the window (tests.rs:5904), so none covers this. Verify: read those lines; no test was run. Fix: also require the
option's snapped bounds to lie inside the window's content area (or the clip in force at prepaint), and on a refused key
scroll main-shell to the pane as well as the list, or the option could never be answered by key.

Suggested bucket: other. It is a consent gap, but needs a sidebar and window that do not fit together, and keyboard
focus left in a mostly off-window pane. Evidence that ordinary use reaches this with focus kept in the editor would
raise it. Confidence: confirmed by source, not executed. Focusing the editor does not bring the pane into the window:
reveal_control scrolls only registered regions and only vertically (focus.rs:1511-1590, 'the horizontal offset is left
alone'), and main-shell has no scroll handle and is not a registered region (main_view.rs:289-300).

possible_cover: R-K1HWE's 'in the options viewport' wording and R-3WZ1J (a narrower window scrolls sideways). Neither
says an off-window option may be answered.

proposed_drop: only on range grounds: the check was introduced by 3e000ee438, an ancestor of the range's base b0f611243.
No rule text accepts the behavior.
