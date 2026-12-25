# The button that announces new output counts paragraphs, or doesn't appear at all

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You scroll up to reread something while the agent works. It answers with one paragraph that fills eight lines of the
pane. The button at the bottom says "1 new line", so it looks like nothing worth going down for. If you scrolled up
after the paragraph's first words, no button appears however much is added to it, and there is no control for getting
back to the end.

## Details

The count is of rows added to the transcript since the reader left the bottom (`unread` and `appended`,
`crates/gui/farhelm-gui/src/direct_agent/view.rs:9318` and `9330`). A row is one line as the agent wrote it, however
often it wraps, and a row that grows adds none. The button is drawn only for a count above zero and words it as lines
(`view.rs:9779-9799`).

Verify: scroll up, stream a 100-word paragraph without a line break, and read the button. Fix: say "New output" without
a number, and show it also when the last row has grown out of view.

Suggested bucket: `other`. The activity line still shows that the agent is working, and scrolling down finds the text.
Confidence: confirmed from source.

Possible cover: R-Q76YA says the button "counts the rows appended since the reader left the bottom". It does not discuss
what the word "line" tells the user or the paragraph that only grows. `transcript-has-no-scrollbar` from the same review
notes that there is no way back to the end when nothing new arrived.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
