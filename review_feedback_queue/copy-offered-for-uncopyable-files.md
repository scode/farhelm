# The preview offers "copy contents" for PDFs and archives, where it always fails

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user points at `report.pdf` on a remote host and reads "8.4 MB", "click to download" and "⇧⌘-click to copy
contents". They want the PDF in a mail, so they copy it. "Copying…" stays up while the file crosses the link, and then
Farhelm says "Copy failed: the file is not text or a supported image". That was certain from the start. The same happens
with zip archives, office documents and AVIF images.

## Details

`hints` (`crates/gui/farhelm-gui/src/terminal/files.rs:500`, `:522-530`) offers the copy for every file of up to 10 MB,
except images on Linux. `classify` (`crates/gui/farhelm-gui/src/terminal/files/copy.rs:146`) accepts UTF-8 text and the
listed image types, and runs once all bytes are in. The project's sample preview (`golden_displays`, `files.rs:601`)
shows this hint on an 8.4 MB PDF.

A comment there says that no list of binary extensions is ever complete, so nothing is withheld. A short list would
still remove the common dead ends, and `file_icon` (`:537`) already knows PDF, archive and AVIF names.

Fix: leave the hint out, and refuse before reading, for extensions known never to copy; or say "copy text" in the hint.
To verify, preview a PDF of less than 10 MB and copy it.

Confidence: confirmed from source. Suggested bucket: `other`; the failure is explained and nothing is lost.

Possible cover: R-FAC96 (`CONTRACT/file-links.md`) sets the hint by size alone, and R-S05N7 asks for a refusal with a
reason. Neither accepts offering a copy that must fail.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
