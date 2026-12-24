# On Linux, a dragged session's drop outline goes stale when the list moves under a still pointer

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While the user drags a session, the list can move under a pointer that is not moving, for example with the mouse wheel.
The highlighted group or drop line then stays on the old destination, and letting go moves the session to whatever is
now under the pointer, or nowhere.

## Details

Bucket: `other`. The session lands in a group or pin position the outline did not show. The user can see and reverse it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-2/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Both rules accept that a drop lands where the pointer was released. Neither says that the
outline may show a different destination. (CONTRACT/helm-connection.md R-G9KB0 and R-NX2GG)

Location: `crates/gui/farhelm-gui/src/session_list/pin_drag.rs:1059`

`pin_drag_frame` (`pin_drag.rs:1059-1083`) replaces the targets and bounds on every render but leaves the drag's target
as sampled at the last move, and paint draws the outline and drop line from that stored target (highlighted,
`pin_drag.rs:503`). Only sweeps are re-sampled after a layout change (`session_list.rs:1018`;
`resample_sweep_after_layout`, `pin_drag.rs:1523-1532`, matches `Kind::Sweep` only). `pin_drag_released` re-samples
against the new bounds (`pin_drag.rs:1286`) and sends that target. Routes with the pointer still: a wheel scroll during
the drag; a listed session vanishing (dropped from the held order at once); the order hold expiring after 5 s, since
`session_list.rs:881` keeps it only for a menu or a sweep. The edge-scroll timer does resample (`pin_drag.rs:1246`). On
macOS GPUI repeats the last move while the button is held, which refreshes the outline, so this is Linux.

Verify: in a window test, lift a grip over group A, change the listing so group B is under the same point, draw, and
compare the outline with the request sent on release without another move.

Fix: resample a lifted grip drag after a layout change or scroll, as sweeps already are.

Reviewer's suggested bucket: other. The session lands in a group or pin position the screen did not show, which the user
can see and reverse.

Confidence: confirmed by source; not observed in execution.

Possible cover: partial. `CONTRACT/helm-connection.md` R-G9KB0: 'A drop lands where the pointer was released.' R-NX2GG:
'a pin drag may land where the release puts it.' Both accept the landing place; neither says the outline may show a
different destination.
