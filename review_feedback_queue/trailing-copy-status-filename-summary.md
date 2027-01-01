# Copy status summary omits the required separate filename line

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

An implementation following the summary could put the filename on a clipped line, defeating the change for long errors.

## Details

Review report checkout-2/l1 on 2486f996058fa91c7bf2ac77f67614ae5c334b2f

R-NY7J3 at CONTRACT/file-links.md:94-95 says “with the reason and file name (stays until next click)” while :523-524
requires “the reason and the file name on a separate line.” A short reason and short filename fully visible side by side
on one line satisfy the summary but violate the detail. When the reason grows, the same layout can cut off the name.
This clarification avoids assuming an already invisible name satisfies the summary. Compare
crates/gui/farhelm-gui/src/terminal/files/download.rs:83-98 and 456-472 which keeps a separate sentence even when the
reason is cut. Add “on a separate line” for the name to the summary. This is a spec omission, not an observed runtime
failure.

Suggested bucket: other, diagnostic or specification accuracy without loss of work. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
