# Host menu smoke can still fail on a delayed push because it compares helm state instead of displayed frames

Reviewed commit: e704e8068570834ee36283f50feaf1ffa18436ad

## TLDR

A legitimate ignored click can fail the smoke run without getting a retry.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/l7` at `scripts/gui-e2e-smoke.py:299`.

scripts/gui-e2e-smoke.py:1070-1075 waits for the helm's new preference, then :282-299 samples the helm twice. Both reads
can see the new value while the menu opens with the old one and receives the push just before the click.
crates/gui/farhelm-gui/src/hosts/menu.rs:552-569 and prompt.rs:1292-1306 discard the press until presentation.
hosts/remove/tests.rs:72-97 specifies precisely that redraw interval. The same applies to delayed host changes. The
snapshots establish menu presence only. Check a presented action generation via the bridge, or allow bounded retries
while the menu remains open and keep the strict invariant in controlled GUI tests.

Suggested bucket: other, affects test reliability only

Confidence: confirmed, the schedule is possible, actual occurrence unknown (source inspection only).

Possible cover: none

Proposed drop: none

Synthesis: vendor/gpui-agent/crates/cli/src/main.rs pointer fetches the tree, resolves a point, then separately sends
mouse events (:376-383,821-844). It does not require a displayed preference matching the REST reads. The opposite blind
spot is that menu.rs:552-556 captures asks_first, not every preference. A change to an unrelated preference between the
REST samples at scripts/gui-e2e-smoke.py:282-299 can excuse an ignored first press on an unchanged action. Compare the
action’s actual inputs at presentation.
