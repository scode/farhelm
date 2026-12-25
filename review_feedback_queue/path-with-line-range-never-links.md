# A file reference with a line range, such as src/main.rs:12-20, never becomes a link

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user asks an agent where something is handled, and it answers with `src/login.rs:40` and `src/session.rs:12-58`. The
first can be hovered and downloaded. The second does nothing. Farhelm drops a single line number from a printed path,
but a range stays in the file name, so it looks for a file that does not exist and says nothing. References written as
`src/main.rs#L12` fail in the same way.

## Details

`LOCATION` (`crates/gui/farhelm-grid-model/src/paths.rs:63`) is `:[0-9]+(?::[0-9]+)?$`. `:12-58` and `#L12` do not
match, so `without_location` leaves them on, and the host looks up the whole string and answers not found, which is
silent (R-F53V8). Without a slash, `session.rs:12-58` is refused earlier, because `SCHEME` (60) reads `session.rs:` as a
scheme. No test in the crate has a range or an `#L` suffix.

Verify with `text_links` on `src/session.rs:12-58`, `session.rs:12-58` and `src/main.rs#L12-L20`.

Fix: let the location suffix also take `-digits`, and `#Ldigits` with an optional range. It is best done together with
`trailing-colon-blocks-file-link.md`, which changes the same place; that item's fix alone does not reach this.

Confidence: confirmed from source for the recognition. That agents write ranges is general knowledge; the captured agent
screens in the repository contain none.

Suggested bucket: `other`. The path can be copied by hand.

Possible cover: R-N67K8 excludes "Diagnostic line/column suffixes" from paths and does not mention ranges.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
