# The note naming a returned prompt hides the count of the others behind a long quote

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When several prompts come back at once while you are writing something else, the app names the first and says how many
more are in the prompt history. If the named prompt's first line is longer than about two rows, the count and the Up
hint are cut off, so you believe only one prompt is affected.

## Details

Bucket: `other`. The prompts stay in the prompt history; only the notice that they are there is cut.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-view-3/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `TODO.md`, "Plan follow-ups", has this exact work: "Put the additional-prompt count before
the quoted prompt in two-line returned-prompt notes." It names both notes, the cause and the same fix. That bucket is
not on the list of sources that cover a finding (only `Planned` is), so I did not drop it. Triage can close it against
that entry.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:8801`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

prompt_warnings builds Unsent::Named as named_text, then the prompt, then more_unsent_text (view.rs:8765-8778), and
Unsent::Replaced the same way (view.rs:8782-8797). with_prompt adds the prompt's whole first non-blank line
(view.rs:8955-8976); first_prompt_line does not shorten it (transcript.rs:2590-2595) and HostText::from_host has no
length cut (host_text.rs:99). The row is then clamped to two lines with an ellipsis for exactly these variants
(view.rs:8801-8808). more_unsent_text produces ` · N more are in the prompt history (Up).` (view.rs:874-900), so it is
the part cut. Prompts are often one long paragraph, one line here. The whole text remains only in the accessible name.
The function's comment says the attachment count always stays visible; that count sits before the quote, and the prompt
count does not.

Route: send two prompts, start a new draft, have the link drop before either is answered, and reattach to a snapshot
with neither: settle_stale hands both back, the editor is occupied, and name_in_history makes a Named note with
more.count 1. Replaced is reached the same way when the reattach finds a restarted run.

Rule: R-A70GF (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md) wants the others kept "in the prompt history with a
count in the note" and, for a replacement, a note that "names the first such prompt and counts the others".

Test gap: the tests of this wording compare the accessible label (for example tests.rs:28063 with the prompt `first`),
which holds the whole sentence whatever is painted.

Verify: lay the note out with the real text system at an ordinary pane width with a 300-character first line and look
for the count in the painted text. Established by source reading; not run.

Fix: say the count before the quote, as the attachment count already is, or draw it on a line of its own.

Confidence: confirmed for the order and the clamp; likely for how often it bites, which depends on prompt length and
pane width.

Possible cover: none found in the module's CONTRACT or INTERNALS; no rule there mentions the two-line clip.

`TODO.md`, "Plan follow-ups", already asks for this change: "Put the additional-prompt count before the quoted prompt in
two-line returned-prompt notes." The change that fixes this should remove that entry too.
