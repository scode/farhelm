# A file path right after a Chinese or Japanese opening bracket is not clickable

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

In a Chinese or Japanese reply, a file is often named in full-width brackets with no space, as in `（src/main.rs）` or
`「src/main.rs」`. Farhelm takes the opening bracket as part of the file name, finds no such file, and offers no link.
The same path in ASCII brackets works.

## Details

Bucket: `high`, as for `cjk-punctuation-joins-printed-links.md`: for users who work in Chinese or Japanese this breaks
file links in ordinary replies. Uncertain: nothing is lost, the path can be copied by hand, and other users never see
it, so `other` is arguable.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `cjk-punctuation-joins-printed-links.md` has the same cause, but its outcome names stops, commas and closing brackets
  only. PR 1 of its plan, `plans/queue/terminal-links-open-whole.md`, lists opening brackets under "Not built". After
  that PR the closing bracket ends the path, and the opening one still spoils it.
- `full-width-marks-join-printed-links.md` is about `！`, `？`, `：` and `；`.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-grid-model/src/paths.rs:66` (`DELIMITERS`)

`path_tokens` (`:143`) splits a line at whitespace and then at `DELIMITERS`, which holds ASCII quotes and brackets only.
So `（src/main.rs` is one piece. It contains a slash, so it counts as a path, and the host is asked about a relative
path that starts with the bracket. `Check::from_stat` (`crates/gui/farhelm-gui/src/terminal/files.rs:196`) drops an
answer of "not found" silently. `separates` (`:136`), which ends the pieces of a path cut over two rows, uses the same
list. Terminal rows and a directly integrated agent's transcript share this code through `text_links` (`:196`).

Web addresses are not affected: `URLS` (`links.rs:21`) starts its match at the scheme, whatever stands before it.

What the rules say: R-E1B0S (`crates/gui/farhelm-grid-model/CONTRACT.md`) says that whitespace, quotes and brackets
delimit printed paths. It doesn't limit that to ASCII, so on a plain reading the code falls short of it.

Verify: call `text_links` on `见（src/main.rs）` and on `「src/main.rs」`. The path should be `src/main.rs` alone. By
reading, today it is the whole bracketed text.

Fix: add the opening partners of the closing brackets that PR 1 lists to its one list of marks, for paths. In web
addresses an opening bracket should probably end the match too, as `(` does today. Update R-N67K8, which will list the
marks. A file name that contains such a bracket is then cut there, a cost the plan already accepts for closing brackets.
Best done after PR 1 of the plan. The curly quotes `“` and `‘` are missing from `DELIMITERS` in the same way and could
be decided at the same time.

Confidence: confirmed from source.

Possible cover: none found. The plan's "Not built" leaves the problem out of its scope and doesn't accept it.
