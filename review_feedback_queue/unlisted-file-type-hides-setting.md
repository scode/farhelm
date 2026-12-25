# Cmd-clicking a PDF says that the type can't be opened, though a setting allows it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent prints `out/report.pdf` and the user Cmd-clicks it to open it. Farhelm saves it and says "not opened (this file
type can't be opened automatically)", which fades after five seconds. The user concludes that Farhelm cannot open PDFs
and goes through Finder every time. In fact Settings has a list named "File types to open with Cmd-click", and adding
`pdf` is enough. A user who emptied that list is told the same about a plain text file.

## Details

`FileLinks::saved` (`crates/gui/farhelm-gui/src/terminal/files/download.rs:165`) prints the fixed sentence whenever the
check on hover said that the file may not be opened. The helm decides that from the shared list alone (`may_open` and
`stat_file`, `crates/farhelm-helm/src/downloads.rs:72`, `:116`). The label of the setting is at
`crates/gui/farhelm-gui/src/settings/file_types.rs:48-49`.

The helm already has accurate words, one sentence that lists the types that can be opened and one that says opening is
turned off (`open_refusal`, `:79`). The window does not ask for opening when the hover said no, so they are almost never
seen.

Fix: say that the type is not in Settings, Terminal, "File types to open with Cmd-click", with a link to it if possible,
and say separately that opening is turned off when the list is empty. Use Ctrl-click on Linux. To verify, Cmd-click a
PDF with the default list; a test in `terminal/files/tests.rs` pins the wording.

Confidence: confirmed from source. Suggested bucket: `other`, since the file is saved and only a setting is missed. One
reviewer suggested `high`, because the types are common and the remedy is withheld.

Possible cover: R-8D3PZ and R-EDXZZ (`CONTRACT/file-links.md`) say that other types are saved without being opened.
Neither fixes this sentence or accepts it.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
