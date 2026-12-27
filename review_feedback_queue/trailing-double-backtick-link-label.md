# Double-backtick code still shows its markers inside a Markdown link label and can require an extra click

Reviewed commit: dcb8e46d8f76110d34dcb5fb0cdcff78df487d96

## TLDR

A file name styled as code in a link can copy with extra backticks and require disclosure even when the name spells the
exact destination.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-1/l7` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3578-3596`.

In crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3396-3408 and 3529-38 the new code reader handles same-length
runs and padding. The label path at 3578-96 still strips just one tick and refuses any inner tick. A label made solely
of a double-backtick code span therefore retains both delimiters and differs from its plain destination.
view.rs:6799-6807 treats it as a disclosure and 6235 copies the displayed spelling. This is incomplete coverage of the
fix, not a regression in the old label path. Extend the single-tick equality case at transcript.rs:6869-79 to multiple
delimiters and padding. Apply the same code reader to a span covering the entire label before comparison.

Suggested bucket: other, narrow formatting and interaction error.

Confidence: confirmed by source.

Possible cover: R-Z6HX9 does not enumerate supported label styles, but the equality test specifies code labels.

Proposed drop: none
