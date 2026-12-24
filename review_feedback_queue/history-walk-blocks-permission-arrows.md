# With an attachments-only prompt recalled, Down no longer picks a permission answer but Enter still sends one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You press Up and recall an earlier prompt that was only a file, so the box still looks empty. The agent then asks for
permission, and the request bar says that the arrows choose an answer and Enter confirms it. The arrows step through old
prompts instead. Pressing Down then Enter to pick the second answer can send the first one, which normally allows the
action.

## Details

Bucket: `highest`. The user picks the second answer and the first one goes out, normally the one that allows the action,
so an agent action can be approved against the user's intent. Uncertain: the highlight on screen stays on the first
answer, which could make it high or other.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-view-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-N40W8 defines an empty editor for option navigation as having neither text nor completed
attachments, which this state meets. R-P8XKC, R-K1HWE and R-F8PMQ do not exempt a history walk.
`trailing-escape-retracts-during-empty-history-walk.md` has the same missing condition in Escape, with another
consequence.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:4523`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

`vertical` (view.rs:4522-4526) moves `ask.pick` only when `!self.has_draft(cx) && self.history.is_none() && !composing`
and the ask is ready; with a walk in progress the arrow goes to `browse()` (4545-4552). `submit` (about 3755-3775)
answers with `ask.pick` on `!self.has_draft(cx) && !composing && ask_ready` and has no history condition; `ask_key`
(4328-4370) has none either. The ask bar's highlight and its hint (`or ↑↓ then Enter`) also depend only on `has_draft`.
`has_draft` (4242-4253) reads the chips and the editor text, and its doc comment calls it the one predicate for Enter,
the plain answer keys, the arrows' pick and the key hints. An empty shown entry is reachable: `Transcript::prompts`
(transcript.rs:1527-1532) yields every prompt's text including an empty one, `history_entries` (view.rs:4585-4624) keeps
it, and attachments-only prompts are allowed (R-P8XKC). R-N40W8 defines the empty editor for option navigation as having
neither text nor completed attachments, which is this state. R-F8PMQ and R-K1HWE describe the walk and do not exempt it.
Verify by reading the three conditions side by side; no test title in tests.rs combines a walk with a waiting request
(grep). When the walk is on the newest entry, Down ends it on the empty set-aside draft and a second Down would then
move the pick, so exactly one key press is lost. Fix: give all of them one condition. Either drop
`self.history.is_none()` from the pick condition, or make the walk count in `submit`, `ask_key`, the highlight and the
hint too.

Confidence: confirmed by source; not executed.

Possible cover: none found (R-N40W8, R-P8XKC, R-K1HWE and R-F8PMQ read; none accepts it).

The wrong answer needs Down to leave the box empty: the recalled prompt is the newest entry, so Down ends the walk on an
empty set-aside draft, or the next entry is also attachments-only. If the next entry has text, Down shows it and Enter
sends that old prompt to the agent again instead (`submit`, `view.rs:3758` on, takes the draft path once `has_draft` is
true).
