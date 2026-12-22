# Unclosed [label](... followed by whitespace breaks out of inline(), dropping later Markdown and literal-link guards

Reviewed commit: bedf7a542fc04d4ab5edc25e1ea8564b9ce3a322

## TLDR

If an agent reply line has an unclosed `[label](...` followed by whitespace (for instance prose like `[a](b` before
another link), the inline Markdown parser stops parsing the rest of the line instead of continuing after the whitespace.
Later Markdown formatting and links on that line are ignored, and a later unfinished or unsupported `[label](/long/path`
on the same line loses its literal-link protection and has its path shortened inside raw link syntax.

## Details

Bucket: `other` (localized Markdown/path-shortening correctness bug on lines containing an unclosed `[label](...`
followed by whitespace).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `transcript::inline` executes `break;` after narrowing `literal_link` to whitespace

Reviewer record `direct-agent-readable-replies/f1` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2292-2304` (extends `break;` from
`422c33489d161d501ce342b249957d5efb5d3cf2`).

- Reviewed commit: `bedf7a542fc04d4ab5edc25e1ea8564b9ce3a322`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Requires an unclosed `[...](...` followed by whitespace earlier on the same line.

In `direct_agent/transcript.rs:2292-2304`, when `ch == '['` is followed by `](` and `destination(dest)` returns `None`,
commit `bedf7a54` narrows the `literal_link: true` span to the first whitespace in `dest`, sets `start = end`, and then
executes `break;`. After `break;`, line 2373 appends `&line[start..]` as a single plain `Span` with
`literal_link: false`.

Two failures follow:

1. On a streaming line such as `[a](b [c](/workspace/inbox/recordings/voice-1.wav`, `destination` returns `None` at
   `[a](`, `[a](b` gets `literal_link: true`, and `break;` skips parsing `[c](/workspace/inbox/recordings/voice-1.wav`.
   `links::linked` (`links.rs:230-238`) then sees `literal_link: false` over the second unfinished link and shortens it
   to `[c](/workspace/inbox/…/voice-1.wav`, violating `CONTRACT/direct-agents.md` (`R-Z6HX9`: "Keep an unfinished or
   unsupported inline `[label](target)` literal, including the path").
2. Even on a completed line such as `[a](b and [c](/workspace/inbox/recordings/voice-1.wav)`, `destination()` counts the
   `(` in `[c](` as nested (`depth` reaches 2 and drops only to 1 at the closing `)`), so `destination` returns `None`,
   `[a](b` stops at the space, `break;` abandons parsing `[c](...)`, and `links::linked` shortens the raw destination to
   `[c](/workspace/inbox/…/voice-1.wav)` while dropping all later formatting (`*italic*`, `**bold**`, `` `code` ``, or
   valid links) on that line.

Fix: When `dest.find(char::is_whitespace)` finds `Some(n)`, a valid inline link destination cannot contain whitespace
(`transcript.rs:2310`), so advance `rest = &line[end..]` and `continue` parsing the rest of the line instead of `break;`
(breaking only when `dest` has no whitespace, i.e. `end == line.len()`).

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-readable-replies/f1` (finding), group `direct-agent-readable-replies`, findings log line 11
