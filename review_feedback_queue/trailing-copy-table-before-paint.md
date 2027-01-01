# Copy table can include unpainted changes to the same completed table on resumed append

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The table pasted can contain more rows or different cell text than the completed table shown at click time.

## Details

Review report selection-2/l3 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

Synthesis with selection-1/l5 narrows this to the content revision. Under crates/gui/farhelm-gui/src/direct_agent/,
view.rs:11539-11541,11577-11604 renders a row count and captures a completed table ID. transcript.rs:3920-3926 keys it
by occurrence and start. Withdrawal removes the item, replacement changes the occurrence even for identical bytes, and
an incomplete table fails view.rs:11975-11981. But #7512 keeps the occurrence on an interleaved append at
transcript.rs:1244-1250. The pre-existing refresh at view.rs:11971-11984 now allows the same still-complete occurrence
to supply unseen bytes. tests/tables.rs:900-920 deliberately expects that result. Compare that expectation to R-G9KB0.
If the displayed revision governs, bind the button to it and reject changed contents. Otherwise specify latest retained
contents explicitly. Independent of drag endpoints or selection preservation.

Suggested bucket: other, transient clipboard mismatch

Confidence: confirmed by source for the changed bytes. Whether the button promises the rendered revision needs triage

Possible cover: selection-1/l5 rules out a table swap. R-NZ6AQ says “Copy table writes the complete retained table
including headings without metadata”. R-G9KB0 includes exceptions for early input and trivially undone stale controls.
R-DT3YT addresses requests and questions, so does not by itself establish a violation for local copy.

Proposed drop: none
