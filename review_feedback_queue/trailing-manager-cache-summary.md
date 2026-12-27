# Manager cache rule summary omits the required live check on a cached success for Restart and tab open

Reviewed commit: 473bfaf492cde2f29a39f2655a1b040586b09cbf

## TLDR

A reader following the summary could stop a running agent after its systemd manager has died.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-1/f1` at `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md:52`.

Source only. crates/farhelm-supervisor/src/service/sweep/INTERNALS.md:52-53 says usable is cached and only describes
rechecking negatives. Detail :256-261 requires a live question on cached success. Implementing just require() at
service/core.rs:16364 without :16369 would satisfy this summary but fail the dead-since-probe case
(scope.rs:930-943,970), contradicting R-CEY1Z. Include the positive check in the summary, retaining the distinction from
a full probe. The implementation already checks it.

Suggested bucket: other, specification defect only.

Confidence: confirmed.

Possible cover: R-CEY1Z separately states this in detail.

Proposed drop: none.
