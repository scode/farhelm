# Cancelling Quit after export completes can clip the saved path even when the result fits alone

Reviewed commit: 071c404dffc1761feb61c8402aeb8f42e9a8e8e7

## TLDR

If export finishes behind the unfinished-messages warning, cancelling Quit can scroll the end of the destination out of
view.

## Details

Review settings-5/l7 at 071c404dffc1761feb61c8402aeb8f42e9a8e8e7

Static trace under crates/gui/farhelm-gui/src/. Start Export with the keyboard and request Quit with an unsent draft as
in settings/transfer_tests.rs:1420–1448. Use a destination long enough that the result fits alone, not together with
Export (2691–99,2740–59). settings/transfer.rs:1706–11 closes progress and reveals the result once. settings.rs:2301–12
consumes the request under Quit. settings/editing.rs:730–33 prioritizes the line. But layers.rs:1767–87 gave Quit the
Export opener. Cancel returns focus to that button and focus.rs:2819,2060–71,2111 scroll it back into view. The bottom
of the path cannot also fit. R-5YFKT gives the result priority. Retain the reveal until Settings is uncovered, after
focus restoration. Check the result bounds after Cancel in the exit test, which only checks focus.

Suggested bucket: other, the path remains manually scrollable. Confidence: confirmed by source, no execution.

Possible coverage: none
