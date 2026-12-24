# Typing an agent command's full name and Enter can run a longer command that starts with it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the agent offers two commands where one name begins with the other, such as /review-pr and /review, and lists the
longer one first, typing /review and pressing Enter sends /review-pr. With an agent command called /mode, typing /mode
and Enter opens Farhelm's /model choices.

## Details

Bucket: `high`. The agent gets a command other than the one typed in full. Other is defensible, since the wrong row is
visibly highlighted. An agent command whose name is the start of `clear` (such as `cl`) would run Farhelm's /clear and
discard the queue, which would be highest, but no agent is known to offer one.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-view-3/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-51AQN prefers an exact name for choices ("A choice the typed filter names exactly is
highlighted ahead of the active one") and says nothing about commands beyond a name shared with a built-in.

Location: `crates/gui/farhelm-gui/src/direct_agent/slash.rs:426`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

entries() lists built-ins and then the agent's commands in the agent's order, keeping every name that starts with the
filter (slash.rs:363-388). default_highlight() looks for an exact match only for Query::Choices; for Query::Commands
`exact` is None, no entry is an active choice, and it falls to `unwrap_or(0)`, the first row (slash.rs:426-448).
view.rs:4861 is its only non-test caller, and submit runs the selected row (view.rs:3807-3812), as does Tab's
completion. The supervisor keeps the agent's order and does not sort (commands_of,
crates/farhelm-supervisor/src/direct_agent/acp.rs:5944-5959). With the menu closed, Enter on the same text goes through
typed() and sends /review as written (slash.rs:749-790), so the menu being open changes which command a fully typed name
runs. For choices the same mismatch was found by a review and fixed: exact_rank's comment says the menu and Enter
`never pick different choices for one draft`, and the test
a_choice_typed_exactly_is_highlighted_over_a_longer_active_one pins it. Commands did not get the fix.

Route: a ready agent advertises review-pr before review; type /review; Enter. hold_unseen_default does not stop it,
since the highlighted row is in view. Mitigation: the wrong row is visibly highlighted, and a trailing space closes the
menu and sends the typed name. A built-in as the default over an agent command of the SAME name is specified (R-51AQN,
R-QHC43) and is not part of this. An agent command that is a proper prefix of `clear` would run Farhelm's /clear, which
discards the queue; that needs an unusual name such as `cl`.

Tests: those with prefix-sharing agent commands list the shorter name first (clean, cleanup) and type a shorter prefix,
so none covers this. I found no such test in the command sets tests.rs advertises. Established by source reading; not
run. Not established: whether an agent Farhelm supports today advertises such a pair in that order.

Fix: for Query::Commands, highlight a row whose raw or escaped name equals the filter, built-ins first, before falling
back to row 0.

Confidence: confirmed from source for the selection; likely in practice, the unverified premise being the agent's
command list.

Possible cover: R-51AQN (INTERNALS.md) says
`A choice the typed filter names exactly is highlighted ahead of the active one` and says nothing on commands beyond a
shared built-in name.
