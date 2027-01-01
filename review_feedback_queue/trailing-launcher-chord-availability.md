# A one-key sequence in New can report a currently working chord as unassigned

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If a template gets a number shortcut while a sequence is open in New, the launcher can show the new shortcut and tell
the user that same chord has no assignment.

## Details

Review report templates-2/l3 on 236ccd2bf12972465568fd8b0ee28378568d1e5f

Confirmed the separate launcher path. In crates/gui/farhelm-gui/src/templates/, armed.rs:269-272 captures the old map,
sequence.rs:238-261 correctly refuses a previously free key, armed.rs:447 calls dispatch.rs:136-148. Only the page uses
Hint. New uses sequence.rs:439-449,456-467, which now names the direct chord even for a one-item sequence. Compare
launcher/view/search/start.rs:857-866 and templates/rows.rs:131-141 (corrected range-end citation after checking the row
builder) showing the current assignment. Trace the same push as armed_tests.rs:920-947 with New open. Describe the
assignment at sequence start, keeping resolution frozen. The old message also used present tense but didn't name the
live direct chord.

Suggested bucket: other, confusing diagnostic only. Confidence: confirmed by source.

Possible cover: R-H3AH3 mandates the captured map for resolution only.

Proposed drop: none.
