# A Claude menu left open is announced as a question

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens one of Claude's own menus, looks at it and moves on to another session without closing it. Farhelm takes
the menu for a question from Claude. The row turns red, the waiting bell rings and, with phone alerts on, a message says
that the session is waiting for them. They go back and find only the menu they left open.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. It is a false call that the user can explain once they look.

With no input box on screen, `ClaudeReader::read` reads Waiting for any screen whose last two rows contain "esc to
cancel" (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:944-952`). Only the detailed transcript and the
model picker are excluded. The picker got its exclusion because opening it had listed the session as waiting.

The Recently denied tab of `/permissions` ends in "Esc to cancel" on 2.1.304
(github.com/anthropics/claude-code/issues/103756). Notes of another project give `/permissions` and `/resume` an "esc to
close" ending on newer versions, which Farhelm reads as Idle once the menu is still. The footers of `/config`, `/mcp`
and other menus on current versions were not checked.

Verify by opening each menu in a current Claude and running the reader on the captures.

Fix: recognize menus the user opens by their own words and keep the previous status for them, as for the model picker,
or require the shape of a question for Waiting. The second is riskier, because an unknown real question should go on
reading Waiting.

Confidence: likely. The rule in the code is confirmed. Which current menus are affected is not, so this may turn out to
concern older versions only. Possible cover: R-9PXZ6 (`CONTRACT/agent-integration.md`) says that a menu the user opened
"leaves the previous status in place", which this breaks. R-HSP22 accepts wrong status in general.
