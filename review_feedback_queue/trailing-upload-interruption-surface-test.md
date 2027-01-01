# Interrupted upload tests cannot distinguish the originating surface from the receiving surface

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A shell upload interrupted and reported in chat could be described as a missing draft attachment without failing the
tests.

## Details

Review report checkout-2/l7 on 2486f996058fa91c7bf2ac77f67614ae5c334b2f

In crates/gui/farhelm-gui/src/terminal/, attachments/tests.rs:2995-3033 uses DirectAgent on both sides. The closed-tab
case at :2949-2989 uses terminal surfaces on both sides. Using self.kind instead of upload.kind in attachments.rs:1878
would pass both, defeating the reason for storing the kind at :799-801 and :1811-1820. set.rs:2243-2268 and R-6YTCT
allow a different surface to take the lines. Add a dispatched shell upload handed to chat and assert that it still
reports the missing path. Coverage gap only.

Suggested bucket: other, diagnostic or specification accuracy without loss of work. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
