# A fresh key can answer during the redraw that moves the buttons, before deferred disarming

Reviewed commit: 015086f96078832e9a9c257523b1b71974ffcbc1

## TLDR

When the layout changes with an answer focused, Enter or Space can still answer immediately despite the promised pause.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-2/l10` at `crates/gui/farhelm-gui/src/approvals/region.rs:273`.

For an armed, unchanged request, a dirty window (e.g. a banner changes pane placement,
crates/gui/farhelm-gui/src/main_view.rs:311-336) redraws inside key dispatch at vendor/gpui/src/window.rs:7249-7255.
approvals/region.rs:535 still renders armed, and 267-275 queues the movement check for the end of the update
(window.rs:3322-3326, app.rs:1589-1593,2802-2805). Before then window.rs:7483 dispatches the fresh key to the
still-focused button, components/button.rs:1158-1168,1512 and components/mod.rs:498-501,510 onward invoke its handler.
approvals/answers.rs:180-193 still sees armed. R-YT23K explicitly preserves R-6DGH0 against early input. Compare the
ordering to region_tests.rs:193-200 where band settles first. Record a synchronous disarmed flag in the tracker shared
with all answer paths, deferring only scheduling and notification.

Suggested bucket: other, narrow timing gap for a fresh activation of the same focused answer, no retargeting
demonstrated.

Confidence: confirmed by source order, not executed.

Possible cover: R-5NHH8 is limited by R-YT23K.

Proposed drop: none
