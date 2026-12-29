# A held SSH Re-run can skip setup confirmation when another setup’s permanent choice arrives

Reviewed commit: 7c2cfe02db9d7dbc7a3053279e388b56c95f3266

## TLDR

A Re-run press begun while setup still asks can install without a question if the previous setup’s preference save lands
during that press.

## Details

Review hosts-1/l7 at 7c2cfe02db9d7dbc7a3053279e388b56c95f3266 (pre-existing handler, modified by
2c21643e7d20538ae15506509333c2a815e249bd) Attribution correction: the parent of #5899 already uses frame.shown() at
menu.rs:456. #5899 reformatted it. #6566 added the address guard but left this pre-existing preference gap intact.

Under crates/gui/farhelm-gui/src, hosts/setup.rs:342-354 sends the permanent choice independently.
hosts/setup/tests.rs:400-429 confirms no dialog remains while both requests are outstanding. Another SSH host can offer
Re-run. hosts/menu.rs:715-728,733-755 captures the changed asks flag on redraw without changing command text or moving
the item. The address check at 768 still succeeds. vendor/gpui/src/elements/div.rs:3276-3309 delivers release to the
current listener. prompt.rs:1491-1502 distinguishes presentation from presentation before mouse down. The new shown()
snapshot can now supply false and hosts/setup.rs:882,911-914 submits when the preference remains on. Compare a press
held across the preference push to one released before that push. Use shown_before_press for the Re-run frame to uphold
R-DT3YT.

Suggested bucket: other, uncommon timing and previously requested permanent choice, same host. Confidence: confirmed
conditional route by source. Pass 2 checked that hosts.rs:1654-1660 starts a separate preferences operation,
hosts/offers.rs:671-679 checks only the other host key, and setup.rs:262-271 uses pushed state, updated asynchronously
at store.rs:67-81. The stable item remains enabled. components/menu_item.rs:440-450,618-620 guards keyboard highlight
only and components/mod.rs:559-569 forwards mouse release. GPUI keeps down state across redraw outside a drag
(vendor/gpui/src/elements/div.rs:2349-2364,3130-3154). No wait couples opening the second menu to completion of the
first preference write. The conditional schedule is permitted by shipped code. Whether users encounter enough latency in
practice is unmeasured, not an additional source prerequisite. No execution.

Possible coverage: hosts-2/l13 concerns Remove and its distinct preference, not setup. R-Y3802 mirrors permanent answers
but does not address a held press.
