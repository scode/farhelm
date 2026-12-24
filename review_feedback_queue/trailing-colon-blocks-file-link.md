# File names in compiler output such as `src/a.c:12:5: error` never become links

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a compiler or linter prints `src/a.c:12:5: error: ...`, or grep prints `src/a.c:12:` before an indented line, the
file name does not become a link, although the same path without the final colon does. The same happens to a path
followed by a colon, as in `Modified src/main.rs:`.

## Details

Bucket: `other`. A convenience is missing on a very common form of output, but nothing wrong is opened or saved.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `grid-model-2/f2`, `grid-model-3/f4`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-1TGWM and R-1ZDXK treat a trailing colon as the end of a row, but only when joining two
rows.

Location: `crates/gui/farhelm-grid-model/src/paths.rs:155`

`path_tokens` (`crates/gui/farhelm-grid-model/src/paths.rs:143-173`) computes the path as
`without_location`(`piece.trim_end_matches(SENTENCE_END)`). `SENTENCE_END` (`paths.rs:68`) is . , ; ! ? and has no
colon, and LOCATION (`paths.rs:63`) is `:[0-9]+(?::[0-9]+)?$`, anchored at the end. For `src/a.c:12:5:` neither strips
anything, so the candidate path is the whole string. The host looks up that literal name
(`crates/farhelm-supervisor/src/service/downloads.rs:88-112` canonicalizes it with no suffix handling) and answers
NotFound, which `Check::from_stat` (`crates/gui/farhelm-gui/src/terminal/files.rs:196-205`) treats as not actionable: no
underline, hover or click. Without a slash (`main.c:12:5:`) the SCHEME pattern (`paths.rs:60`) matches `main.c:` and the
token is refused outright. R-N67K8 says 'Diagnostic line/column suffixes and trailing punctuation are excluded from
paths'. The test `paths_exclude_diagnostic_locations_prose_punctuation_urls_and_versions`
(`crates/gui/farhelm-grid-model/tests/paths.rs:161-193`) covers `src/main.rs:42:7` and `notes.txt:42:7).` but no
trailing colon after a location. `a_head_ending_in_punctuation_or_a_label_never_joins_the_path_below` (same file)
asserts that `Encoded as video/mp4:` gives the path `video/mp4:`. Its stated subject is that such a row never joins the
next one, so the kept colon looks incidental, but a fix has to update that expectation.

Verify by adding `src/a.c:12:5:` to the first table.

Fix: drop trailing colons before stripping the location, in both the chunk's scheme check and the piece; a head ending
in a colon would still not join, because its path would then end short of the padding (`last_end` != end,
`paths.rs:499`).

`grep -n` output such as `src/a.c:42:text` also keeps its suffix, so it is not a link either. The silent hover for a
missing file is R-F53V8.

A narrower fix: when one colon follows a line or line:column suffix, strip both, in the chunk check and in the piece,
and leave a bare label colon alone. That keeps the pinned `video/mp4:` expectation
(`crates/gui/farhelm-grid-model/tests/paths.rs:544-573`).

Confidence: confirmed by source reading for the terminal and, through the shared `path_tokens`, for direct-agent
transcripts; not executed.

Possible cover: R-1TGWM and R-1ZDXK treat a trailing colon as the end of a row, but only for joining two rows. The label
test above pins the colon for one input.
