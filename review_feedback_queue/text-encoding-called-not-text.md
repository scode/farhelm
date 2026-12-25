# Copying a text file in an older encoding says that the file is not text

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user copies the contents of `customers.csv`, exported from a spreadsheet in a Western European encoding, or of a log
that a Windows tool wrote as UTF-16. Farhelm reads the file and says "Copy failed: the file is not text or a supported
image". The user knows that it is text, so they suspect that the file is damaged or that Farhelm is broken. Nothing says
that the encoding is the reason or that a download would work.

## Details

`classify` (`crates/gui/farhelm-gui/src/terminal/files/copy.rs:146`) uses the same sentence for a NUL byte (`:160`),
which every UTF-16 file with Latin text contains, and for bytes that are not valid UTF-8 (`:164`).

Fix: say that the file is not UTF-8 text or a supported image, and that a click downloads it instead. A UTF-16 byte
order mark could be named exactly. To verify, copy a file that contains a Latin-1 accented letter.

Confidence: confirmed from source. Suggested bucket: `other`; it is occasional and a download works.

Possible cover: R-S05N7 (`CONTRACT/file-links.md`) accepts only UTF-8 text and refuses the rest with a reason. It does
not accept a reason that is untrue.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
