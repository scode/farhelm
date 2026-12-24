# An unasked bulk Delete, Stop or Restart can still act on a session unmarked just before the press

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user clicks a marked session to take it out of the selection and then clicks Delete, Stop or Restart/Replace. If the
window was too busy to redraw between the two clicks, the session just taken out is still deleted, stopped or restarted.
When the action needs no question, nothing asks first. Pin, Mute, Seen and Group leave such a session alone.

## Details

Bucket: `highest`. An unasked Delete can remove a session, and its stored state, that the user had just taken out of the
selection. The reviewer suggested other because it was not shown that two clicks reach GPUI before a draw; the vendored
X11 event loop collects all queued events and handles them in one pass, which supports it on Linux. Uncertain: the bar
on screen still counted the session, and R-5NHH8 may accept this.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-bulk-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-5NHH8 accepts that an action in the sub-second window before the screen updates may be
carried out as delivered, but its detail gives no reason beyond the maintainer's confirmation. R-CYFE7, R-DT3YT and
R-G9KB0 (a press acts on the frame shown) also argue for today's behavior. R-Q4DVY ('Before acceptance, keep only
original targets still displayed and marked') and the marking.rs module contract argue against it.
(CONTRACT/helm-connection.md R-5NHH8)

Location: `crates/gui/farhelm-gui/src/session_list/bulk.rs:1047`

`marking.rs:22-23` states the contract for every marked action ('An action takes the targets as they were drawn, keeps
only those still shown and marked when it runs'), and `apply_metadata` (`marking.rs:1244`) uses admitted (248, called at
1258). `confirm_bulk` checks marks and shown (`bulk.rs:1153-1163`) and environment actions check `still_shown`
(`bulk_environment.rs`). `bulk_lifecycle`'s unasked path (from `bulk.rs:1047`) and `bulk_start` (from 1384) check only
the store id, exclusions and whether a bulk question is open; the drawn targets then go straight to `run_batch`.
`ActionFrame::shown` keeps returning the last presented snapshot until a newer frame is presented, so it does not reject
the press. Keys are safe: vendored GPUI draws a dirty window before key dispatch
(`vendor/gpui/src/window.rs:7249-7252`). Mouse events are not: `dispatch_mouse_event` (`window.rs:7169`) uses the last
rendered frame's listeners without drawing.

Tests: the suite covers presses handled before a redraw for other state changes (`test_support::click_before_redraw` in
`bulk_tests.rs`, for example `marked_delete_asks_about_a_drawn_tab_that_has_since_closed` at 1189), but none was found
that presses twice without a redraw, or unmarks and then presses before one; `a_batch_acts_only_on_the_marks_shown`
(1498) waits for the new frame. Unasked Delete covers sessions with nothing alive, and with Skip session confirmations
also running ones without open tabs.

Verify: with a and b marked and idle of anything alive, toggle b's mark and call `click_before_redraw` on Delete in one
update; b is in the batch.

Fix: filter the drawn targets through the same marks-and-shown check in `bulk_lifecycle` and `bulk_start`. Source
analysis only; not executed.

Reviewer's suggested bucket: other. The effect would be loss of a session the user had just excluded, but the bar on
screen still counted it when Delete was pressed. If the premise below is confirmed, highest is arguable.

Confidence: likely; unverified premise: that a stalled main thread hands both queued clicks to GPUI before a draw on a
real platform.

Possible cover: R-CYFE7, R-DT3YT and R-G9KB0 say a press acts on the frame shown, which argues for the current behavior;
R-Q4DVY ('Before acceptance, keep only original targets still displayed and marked') and the `marking.rs` module
contract argue against it.

On the premise: `process_x11_events` in `vendor/gpui_platform_linux/src/linux/x11/client.rs` (660 on) polls until no
event is left, collects them, and then handles them one after another in a single pass with no draw in the loop. Two
clicks that queued up while the app was busy therefore reach GPUI without a redraw between them on X11. This was read,
not run, and macOS and Wayland were not checked.
