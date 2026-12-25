# Attached files past the visible rows are hidden without a sign

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have attached enough files to fill two rows and are writing about them when the agent asks for permission. The
second row vanishes. You think those files were lost and attach them again, so the prompt goes out with duplicates. With
a long list, a file you meant to remove can be out of sight and go to the agent. Nothing shows that there is more to
scroll to, or how many files are attached.

## Details

`chip_list` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8944-8960`) limits the list to 3 rows, or 1 while a
request waits, in an area that scrolls but draws no scrollbar. The height is a whole number of rows, so not even part of
a row hints at more. The wheel and Tab do reach the hidden files. The strip for uploads beside it does draw a mark while
it overflows.

A fix is to draw the same mark here, or to end the last visible row with "+N more".

Confidence: confirmed from source.

Suggested bucket: `other`.

Possible cover: none found that accepts it.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
