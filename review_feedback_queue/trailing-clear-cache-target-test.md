# The Clear cache test can pass even if the refusal loses the target host’s name

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test cannot tell whether the error itself identifies the host whose cache the user tried to clear. The current row
supplies the same name independently.

## Details

Review report identity-3/l9 on 494f4e6eed221c4a42c4adc30910f3ce13f2f722

In crates/gui/farhelm-gui/src/settings/checkouts.rs:621,640 the live alias equals the target name on the reply. Lines
645–654 look for it anywhere in the accessible status and painted frame. The status label always includes the live name
(400–407), and a separate heading already paints it isolated (382–385). settings/tests.rs:413–422 collects the whole
frame. Both checks therefore still pass if the refusal omits the target or uses the current alias after a rename, as
long as the ID and holder survive. Use a distinct live alias on the pushed row, retain the earlier name in the reply,
and inspect the refusal within the status element. The shared sentence test checks the formatter separately.

Suggested bucket: other, missing regression coverage only.

Confidence: confirmed by source inspection, no execution.

Possible cover: none

Proposed drop: none
