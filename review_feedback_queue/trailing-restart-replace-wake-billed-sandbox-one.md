# Restart with and Replace with can wake a billed sandbox on a one-time YOLO answer shown while connected

Reviewed commit: 5c85508c10ed96137b37dd66e3cc837972a39cff

## TLDR

A sandbox can start billing again when a user answers the launch question before the screen shows that it fell asleep.

## Details

Review hosts-13/l7 at 5c85508c10ed96137b37dd66e3cc837972a39cff (#7069 leaves the pre-existing source-mode gap, adjacent
group reviewed at user request).

Confirmed by tracing the same before-redraw press that launcher/wake_tests.rs:891-896,1194-1228 considers for New. In
crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:189-202 the inline value changes only on render.
prompt.rs:929-982,1735-1745 thus still admits a click from the previously presented question.
yolo_question.rs:808-817,748-770 calls accepts_yolo_destination, whose ends_a_run exception at 320 accepts Restart with
and Replace with even if ask.shown is Connected. For an unchanged verified installation and plain folder,
launcher/view/checkout.rs:448-481 proceeds to view.rs:2380-2399,4650-4686. request.rs:557-568 permits this host to wake.
launch/wake.rs:98-104 sends Resume. The initial launch check does not run on that answer. Compare
wake_tests.rs:757-787,852-864 where suspension is published for both modes before answering. Extend the stale-click
check to both modes and require a presented wake here too. This does not bypass source stop/delete guards.

Suggested bucket: high, unexpected paid usage. Confidence: confirmed by source, no execution.

Possible coverage: CONTRACT/launch-agent-options.md:710-716 R-M95NG requires showing the wake. R-5NHH8 does not waive
named guards under R-YT23K. Revision identifies the actual exception commit and settles the prompt gate.
