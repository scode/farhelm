# History restoration and audio append move an upper wrap-edge caret onto the next row

Reviewed commit: fa4204784e7e52cee62c61aa110d9a351f238a12

## TLDR

After clicking the end of the first wrapped row, browsing back to the draft or receiving audio can move the cursor to
the next row. Up then moves within the draft instead of recalling history.

## Details

Review messages-15/l6 at fa4204784e7e52cee62c61aa110d9a351f238a12 (history), 84f3f03dc02510245ce26a69b6e9faed0f4e9f3e
(audio)

Under crates/gui/farhelm-gui/src/, components/text_input.rs:427-431 and components/tests/text_input.rs:2213-2242
establish two positions at one byte offset. direct_agent/view.rs:6183-6198 saves only byte ranges and direction.
components/text_input.rs:1036-44,1050-64 restores on the lower row and explicitly scrolls there. Audio uses the same
restoration at 1014-22. With unchanged width, the visual row queried at 1127-33 changes, affecting
direct_agent/view.rs:5981-91. Preserve which side of the wrap held the caret when still applicable. Check the existing
wrap click case across history return and append, including the next Up. R-ATSYP and R-27FD6 promise caret restoration.

Suggested bucket: other, narrow positioning error with no change to insertion byte. Confidence: confirmed by source and
documented Kit contract, no execution.

Possible coverage: none
