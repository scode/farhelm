# Bulk Restart/Replace can swap the visible order of names in a mixed-direction session title compared with its marked row

Reviewed commit: 4270f75cf0b99193a0d559a0186ac66bf901386e

## TLDR

A Hebrew title distinguishing two filenames can show the filenames in the opposite order when the user checks which
session is being replaced.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l14` at `crates/gui/farhelm-gui/src/session_list/bulk.rs:1855`.

Commit `4270f75cf0b99193a0d559a0186ac66bf901386e` newly uses the existing bulk dialog for Restart/Replace.

Under crates/gui/farhelm-gui/src, session_list/row.rs:660-672 renders a standalone element.
session_list/bulk.rs:441-450,1852-1856 renders the same title alone in a HostSentence, whose default is left-to-right at
host_text.rs:485,946. Compare the ordering assertions in host_text.rs:2869-2892 on an unwrapped title. Use a standalone
host text element with equivalent accessible naming or extend the direction rule for standalone titles. Check painted
order as well as the accessible text.

Suggested bucket: other, misleading target identification, no retargeting demonstrated.

Confidence: confirmed by source and existing test assertions, not executed.

Possible cover: components/CONTRACT.md:231-241 R-V21EK permits either standalone representation and prescribes
left-to-right for sentences outside approval cards. This is a product consequence of that choice, not an assertion that
the approval-only exception applies. The explicitly accepted Linux wrapped-line reversal is different. Related to
warnings-2/l15 on a separate surface.

Proposed drop: none
