# Inline code between double backticks loses the backticks inside it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Markdown uses double backticks to quote code that itself contains backticks, such as a shell command with a `...`
substitution. The transcript drops the inner backticks. The command it shows, and that a copy yields, differs from the
one the agent wrote, and nothing marks the change.

## Details

Bucket: `other`. The changed text can be a command the user copies, but approvals never use this reader.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-1/f8`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2985`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

inline() knows only single backticks. The first of two has the second right after it, so the n > 0 filter skips it
(2985-2987). The second then pairs with the next backtick, which belongs to the code. Traced for the line: Run
``echo `date` `` now. The runs are 'Run `', code 'echo ', 'date', code ' ', '` now', so the row reads: Run `echo date `
now. Both backticks around date are gone. For a double-backtick span with no backtick inside, one backtick stays on each
side, which is only untidy. emphasis_end (2914-2964) pairs backticks singly too. Cells use the same reader.

Why wrong: the module docs say 'Inline code and link destinations likewise keep their punctuation' (28-30), and
a_replys_markdown_loses_its_markers_and_keeps_its_text states that 'every character of text stays'. R-Z6HX9 lets only
unsupported link syntax show as written and accepts no lost text. No test has a double-backtick span.

Verify: spans() or rows() for the line above.

Fix: take the opener as a whole run of backticks and close it only at a run of the same length, else leave it as text;
do the same in emphasis_end.

Confidence: confirmed from source, not executed.

Possible cover: none known.
