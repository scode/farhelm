# The new output button counts a whole paragraph as one line

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You scroll up to reread something while the agent works. It answers with one paragraph that fills eight lines of the
pane. The button at the bottom says "1 new line", so it looks like nothing worth going down for.

## Details

The count is of rows added to the transcript since the reader left the bottom (`unread` and `appended` in
`crates/gui/farhelm-gui/src/direct_agent/view.rs`). A row is one line as the agent wrote it, however often it wraps.
Adding text to that row leaves the count unchanged. You can now click **↓ Latest** to get back to the end even when the
count is zero.

Scroll up and have the agent stream a 100-word paragraph without a line break. Check the label both when the first words
arrive and when the paragraph fills the pane. One option is to say "New output" without a number.

Suggested bucket: `other`. The activity line still shows that the agent is working, and scrolling down finds the text.
Confidence: confirmed from source.

Possible cover: R-Q76YA specifies counting appended rows. The remaining question is what the word "line" tells the
reader when one row wraps across much of the pane.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec.
