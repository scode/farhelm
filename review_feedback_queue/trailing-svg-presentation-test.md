# Timed SVG presentation test never exercises frame delivery

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The animation tests would stay green if the window stopped presenting an otherwise idle animated icon.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `drawing-2/l6` at `vendor/gpui/src/elements/svg.rs:704`.

vendor/gpui/src/elements/svg.rs:704–714 checks only the selected 50 ms interval, which can detect incorrect cap
aggregation but cannot observe presentation. The pose helper at 606–610 advances animations directly.
window.rs:3453–3465 runs only callbacks in simulate_next_frame. Neither route needs the animation-only frame demand,
pacing or presentation at window.rs:2305–2329,2396–2431,2440–2444. Check the tests against removal of animation-only
presentation in that branch by inspection. Cover frame demand and actual present calls with a controlled frame source
and clock, keeping pose and interval tests as unit checks.

Suggested bucket: other, a test limitation with no established shipped failure.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none.
