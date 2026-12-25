# Double-clicking a web address or file path to copy it also opens it or downloads it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A double click on a word, or a triple click on a line, is the usual way to select and copy text in a terminal, and
Farhelm copies on both. When the word is a web address or a file path, the first of those clicks already counts as a
click on the link. The user who only wanted to copy an address gets a browser page in front of them, and the user who
only wanted a file's name gets the file saved to Downloads.

## Details

`crates/gui/farhelm-gui/src/terminal/attached.rs:4203` (`press`) records a link press without looking at `click_count`.
A single press leaves an empty selection (4304), so `link_released` (2890) finds nothing selected and acts at the first
release: `cx.open_url` for a web address (2963), or a save for a file path whose display was already on screen. The
second press then selects the word (4263-4270) and copies it. A file path needs its hover display presented first, so it
takes a short rest of the pointer before the double click.

A related case: Shift alone counts as a plain download (`ClickAction::of`, `terminal/files/download.rs:92`), and Shift
extends only a selection that is not empty (4291-4295). Shift-clicking the end of a stretch that ends on a file path
therefore downloads the file.

This differs from `double-click-opens-link-twice.md`, which is about the second click acting again when the program uses
the mouse. Its recorded fix keeps the first click's action, which is the defect here.

Fix: hold a plain click's action for the double-click interval and drop it when a second press follows. That delays
every link opening slightly. The alternative is a separate way to copy a link (see
`terminal-link-address-cannot-be-copied.md`) with this behavior stated as accepted.

Confidence: confirmed from source.

Suggested bucket: `other`. The extra page or file is easy to discard, and dragging selects without acting. `high` is
arguable because the gesture is so common.

Possible cover: R-MMYJW ("Web links open on click"), R-N7S0F and R-M5XPE define what a click does and do not mention a
double click.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
