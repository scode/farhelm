# The launch test masks whether held Enter makes Farhelm leave the new session unselected

Reviewed commit: 8e151ee7093a20716ef33591e92b5d82112cb3aa

## TLDR

A regression where holding Enter stops the new session opening could pass the test meant to catch it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `keys-1/f1` at `crates/gui/farhelm-gui/src/templates/dispatch_tests.rs:1260`.

In crates/gui/farhelm-gui/src/templates/dispatch_tests.rs:1237-1267 the terminal input check catches leakage, but a
fresh Enter before the reply guarantees the user moved on regardless of how repeats affected the count
(focus.rs:429-437). The sibling at 1282-1289 injects repeats only after the reply. Trace a count increment on a consumed
repeat with no terminal input. The expected original selection and report still follow. Include a reply with repeats
alone and assert selection of the new session, retaining the fresh press case.

Suggested bucket: other, missing test discrimination only.

Confidence: confirmed by source, no execution.

Possible cover: R-22S0V and R-ATB8Q

Proposed drop: none Synthesis qualification: focus_tests.rs:1661-1668 separately checks a generic held b against the
movement counter. That protects against a general counting regression, but does not exercise the sequence's closing
guard or a pending launch.
