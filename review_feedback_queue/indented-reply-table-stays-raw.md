# A reply table indented four or more columns stays raw pipes

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent puts a table inside a list item whose content is indented by four or more spaces (or a tab), you see the
raw pipe and dash lines instead of a table. There are no aligned columns, no pinned heading, no Copy table and no column
names for a screen reader.

## Details

Bucket: `other`. A formatting shortfall; all text stays visible and copyable.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-3/f1`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: Possible cover: R-PW8TS wants the header and delimiter "outside code", if indented lines
are meant to be code there. It does not mention indentation, and the transcript has no indented code elsewhere.

Location: `crates/gui/farhelm-gui/src/direct_agent/table.rs:240`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

table.rs starts_block (the `line.len() - text.len() > 3 || text.starts_with('\t')` test, about line 240) returns true
for such a line, with the comment that the fourth column is where indented code starts. find() then refuses it as a
header, delimiter() refuses it as a delimiter, and an indented row ends an open table. But nothing else in the
transcript has indented code: ReplyBlocks::read (transcript.rs, about 2665-2690) knows only backtick fences and returns
Place::Text for these lines, and reply_into then draws them as prose with emphasis, links and shortened paths. So the
line is neither code nor a table. In Markdown, text indented to a list item's content column is not code either, and
Farhelm's reader has no notion of lists to tell the two apart. R-PW8TS lists what a table needs (a header line and a
delimiter line with matching cells, same quote context, outside code) and does not mention indentation. How to verify:
read a_near_miss_stays_prose in table.rs, which pins the four-space and tab cases as prose, against ReplyBlocks::read,
which gives them Place::Text. A fix: accept an indented header and delimiter when both have the same indentation and
follow a list item, or state the limit in R-PW8TS.

Confidence: confirmed from source; how often agents indent tables this far was not measured. Nothing was executed.

Possible cover: R-PW8TS (CONTRACT/direct-agents.md) by its words "outside code", if indented lines are meant to be code
there; the test a_near_miss_stays_prose shows the refusal is deliberate in the code.
