# The custom-agent test never supplies a launch with reporting disabled

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression that hides recovery guidance for custom agents launched with reporting off could pass the new desktop test.

## Details

Review report commands-1/l9 on 1a64260348fa07620cd3ec8cad03a8d21269c05e

crates/gui/farhelm-gui/src/session_pane/header_tests.rs:2775–2780,2814–2825 changes the offer and current catalog, but
the launch never has custom_reporting set. crates/farhelm-proto/src/session_launch.rs:683 rejects this missing field for
a custom agent. crates/farhelm-supervisor/src/agent_kind/mod.rs:2586,2599–2602,2621–2624 uses Some(false) to disable
integration. An erroneous check hiding the pointer for that stored value would pass all cases. Set the launch flag in
both cases before opening, independently of the catalog, and assert it in the fixture. Correction after checking the
whole validator at session_launch.rs:683–690: also supply the required YOLO permission and validate the compiled launch.
header_tests.rs:94–99 changes only kind and offer.

Suggested bucket: other. Test coverage only.

Confidence: confirmed by source, no execution.

Possible cover: R-CMJ6R and R-H04DG distinguish launch reporting from current registration.

Proposed drop: none.
