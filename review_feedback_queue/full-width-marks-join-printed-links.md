# A full-width ！ ？ ： or ； after a printed address or path becomes part of the link

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

In a Chinese or Japanese reply, a web address or file path is often followed directly by a full-width colon, semicolon,
question mark or exclamation mark. Farhelm takes the mark, and any text after it up to the next space, as part of the
link. A web link then opens a wrong address, and a file path is not clickable.

## Details

Bucket: `high`, as for `cjk-punctuation-joins-printed-links.md`: for users who work in Chinese or Japanese this breaks
links in ordinary replies (`src/main.rs：` before an explanation is a usual form). Uncertain: nothing is lost and other
users never see it, so `other` is arguable.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `cjk-punctuation-joins-printed-links.md` has the same cause, but its outcome names stops, commas and closing brackets
  only. PR 1 of its plan, `plans/queue/terminal-links-open-whole.md`, lists these four marks under "Not built". PR 4 of
  that plan is about one ASCII colon after a path.
- `full-width-opening-bracket-breaks-path-link.md` is about brackets before a path.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-grid-model/src/links.rs:21` (`URLS`) and
`crates/gui/farhelm-grid-model/src/paths.rs:66-72` (`DELIMITERS`, `SENTENCE_END`, `CHUNK_END`)

Both character classes of `URLS` exclude ASCII punctuation, whitespace and box-drawing characters, but not U+FF01,
U+FF1F, U+FF1A or U+FF1B. So `https://example.test/x！` followed by more text matches through that text. `host_prefixed`
(`:161`) compares only the start of the address up to the host, so the match is kept. If the mark follows the host
directly, the address is refused and there is no link at all.

For paths, `path_tokens` (`paths.rs:143`) splits only at whitespace and ASCII delimiters, and strips only ASCII sentence
marks from the end. `src/main.rs：` with text after it is one path, which the host doesn't find, so the link stays
inactive (`Check::from_stat`, `crates/gui/farhelm-gui/src/terminal/files.rs:196`). Text in front of a path joins it the
same way: `文件：src/main.rs` is one piece. Terminal rows and transcripts share both recognizers through `text_links`
(`paths.rs:196`).

What the rules say: R-N67K8 (`CONTRACT/file-links.md`) excludes trailing punctuation from paths and doesn't limit it to
ASCII. No rule names these marks for web addresses.

Verify: call `text_links` on `https://example.test/x！请看`, `src/main.rs：修改` and `文件：src/main.rs`. Each link
should end before the mark, and the last path should start after it. By reading, none does.

Fix: add the four marks to the one list that PR 1 of the plan creates. There they separate paths as well as end them,
which also settles text in front of a path. Name them in R-N67K8. The cost is the one the plan accepts for the other
marks: a file name or an unescaped address that contains one is cut there. Best done after that PR.

Confidence: confirmed from source.

Possible cover: R-N67K8 states the behavior for marks at the end of a path, but nothing schedules it. The plan's "Not
built" leaves the problem out of its scope and doesn't accept it.
