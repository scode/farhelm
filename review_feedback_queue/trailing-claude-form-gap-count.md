# The form footer counts vertical gaps as extra unread lines

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Long questions can say there are more lines left to read than the form actually contains.

## Details

Review report questions-1/l5 on ec4239c70ed69d05f925dad16ea5bf66139bd55c

crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1397-1411,1443-1453,1666-1668 lays out each message line
separately with 2 px gaps. Lines 2245-2251 divide the entire remaining extent by one terminal line height via
crates/gui/farhelm-gui/src/components/more_mark.rs:120-134. For a long stretch of unwrapped lines the gaps alone add
multiple line heights. The test at crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:4257 uses 80 lines but
checks only relative changes. Compare the count against remaining drawn lines at a known scroll boundary. Count actual
wrapped text rows or agree on wording that makes the estimate explicit.

Suggested bucket: other, inaccurate reading aid. Confidence: confirmed by source.

Possible cover: CONTRACT/direct-agents.md:814 R-YC4WY calls for the number of remaining lines. The component comment
notes an approximation but the rule gives no exception.

Proposed drop: none
