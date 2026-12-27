# Folded history puts separate answers inside one direction isolate, allowing reordering across fields

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Two right-to-left answers can appear in reverse field order on the folded history line.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l24` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2860`.

crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2849-2862 joins separate answer values with the app separator
before creating one host row. view.rs:6693-6715 then creates one host part and ../host_text.rs:944-967 adds just one
isolate around both, unlike the single answer's separate title and answer. Two Hebrew labels separated by neutral spaces
and a middle dot can reorder across the boundary. Compare the per-value isolation check in
../host_text.rs:1953-1968,2840-2867 with a settled batch header. Preserve each value as its own host part with app
separators per ../components/CONTRACT.md:229-234,248-250 R-V21EK and R-N9C6S and direct_agent/CONTRACT.md:343-349. Keep
the same accessible and copy text. question.rs:655-659 similarly flattens several option labels.

Suggested bucket: other, display order can misattribute answers.

Confidence: confirmed by source for missing per-value isolation. No rendering observed.

Possible cover: l22 concerns direction within a single value. Independent isolates between fields are necessary even
with first-letter direction. l2 concerns ambiguous punctuation on review.

Proposed drop: none
