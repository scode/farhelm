# A reply line fenced by three backticks on one line is dropped, and what follows reads as code

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the agent writes a short command such as `cargo test` as one whole line that starts and ends with three backticks,
the transcript leaves that line out without a word. Everything after it, up to the next line of backticks, is drawn as
code and loses its headings, links and tables. Copying the reply omits the line too.

## Details

Bucket: `high`. Part of the agent's answer disappears from the screen and from copies with no sign of it. It would be
other if one-line fences are judged rare.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-1/f2`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2676`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

ReplyBlocks::read (transcript.rs:2656-2690) calls any line whose trimmed body starts with three backticks a Place::Fence
and flips the open/closed state. reply_into skips a Fence line without making a row (transcript.rs:2717-2720). It never
looks at the rest of the line. CommonMark's fenced code block rule says a backtick fence's info string cannot contain a
backtick, so such a line is inline code, not a fence. Two more cases come from the same test: (a) a block opened with
four backticks, the usual way to show Markdown that itself contains a fence, is closed by the inner three-backtick line,
that line is dropped, and the inner code is read as markup; (b) inside a block, a line of three backticks followed by
the word text closes it, though only a bare fence of at least the opening length may.

The effect is not limited to display: copying uses the drawn rows (R-NZ6AQ), and table::find shares ReplyBlocks, so a
table after the line is not recognized.

Why wrong: R-Z6HX9 (CONTRACT/direct-agents.md) promises that code blocks are styled and that other unfinished or
unsupported syntax 'show[s] as written'; nothing in it accepts dropping text. A fence's language word is dropped as
well, which is ordinary, but here the dropped text is the reply's content.

Verify: Transcript::rows for a reply of three lines: 'Run this:', then `cargo test` between two runs of three backticks,
then 'Then read' and a link to docs/a.md. Today it gives two rows, 'Run this:' and the last line as Block::Code. The
existing tests use only well-formed three-backtick fences (transcript.rs:5910, 5964, 6102; table.rs:335-461), so none
covers this.

Fix: treat a line as an opening fence only if what follows its run of backticks holds no backtick; remember the run's
length; close only on a line that is a run at least that long with nothing but spaces after it. Keep the change in
ReplyBlocks so the table scan agrees.

Confidence: confirmed from source, not executed.

Possible cover: none known.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this: three reviewers met the
two cases above again, the one-line fence and the document wrapped in a longer fence, and one of them found a third form
that the fix described here would leave. Markdown also allows a code block to be fenced with three or more tildes, which
is another usual way to wrap text that itself contains backtick fences.

`ReplyBlocks::read` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2966-2994`) knows only backticks. The tilde
lines are shown as written, and everything between them is read as Markdown: a shell comment such as `# install` is
drawn as a heading without its hash, stars and backticks disappear, and a copy has the same losses. Backtick fences
inside such a block are not drawn at all. The same code is on main at `f3cacd97a`.

Fix: remember the opening fence's character as well as its length, and close only on a run of the same character. The
change belongs in the same function. Confidence: confirmed from source; how often the shipped agent uses tildes is not
known. Nothing was run.
