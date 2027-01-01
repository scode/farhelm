# Two identical fast Try now failures can look like one because the window never receives the intervening progress

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Clicking Try now again can leave exactly the previous failure on screen without indicating whether the host was checked
again.

## Details

Review report reconnect-1/l2 on 724573e3d818d6f3b1c0f8bad648fc7004e7f4d8

At range end crates/farhelm-helm/src/manager.rs:1542–1559,8518–8527 relies on Running between identical Failed values
(R-N2MWH). The feed is a watch, not a per-attempt history. In
crates/farhelm-helm/src/ui_channel.rs:1228–1257,925–950,528–535 both the reply flush and feed change reread the current
state and emit only differing entries. If a second fast dial fails before that read, the row can be identical to the
previous Failed row. The later loss work does not distinguish these attempts. manager.rs:8485–8497 changes incarnation
on a client change or new skew, neither present on two identical failed probes, and hosts.rs:378–382 publishes the
resulting values. The window has only static failure text and the current probe
(crates/gui/farhelm-gui/src/session_pane/unavailable.rs:572–583,844–857). The operation key may briefly block another
press but cannot identify a new failure. Compare the test at unavailable_tests.rs:1246–1259 which injects separate
pushes, and manager.rs:17647–17667 which observes both locally. Check the previous-versus-current host diff with both
changes preceding one read. Carry a per-attempt identifier through completion and present a distinguishable result even
if no Running frame arrived.

Suggested bucket: other, missing feedback for repeated attempts. Confidence: confirmed from source for the coalesced
ordering, frequency unknown.

Possible cover: R-N2MWH, R-08DR0, R-6XCCZ.

Proposed drop: none.
