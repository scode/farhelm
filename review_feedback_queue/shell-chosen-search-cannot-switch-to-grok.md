# With Bash or Zsh chosen, typing `grok` cannot switch to Grok and points to a missing Model field

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After choosing a shell, a user can switch to Claude or Codex by typing the name, but `grok` answers 'No model matches.
Enter a custom model ID in the Model field instead.' A shell has no Model field. Typing `opus` there offers to name the
session opus.

## Details

Bucket: `other`. `harness:grok` or the agent button works. The queued retired-Grok item is in high because it breaks the
upgrade path for old sessions, which does not apply here.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-1/f6`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: trailing-retired-grok-launcher-search-hides-grok-build.md has the same symptom in the same
lines of search.rs for a retired agent. Its proposed fix (exclude retired agents) does not cover Bash and Zsh.

Location: `crates/gui/farhelm-gui/src/launcher/search.rs:633`

Search turns a bare word that names both an agent and a family into a model query whenever any harness is chosen on the
Agent tab (names_agent && harness.is_some(), crates/gui/farhelm-gui/src/launcher/search.rs, line 633), and Bash and Zsh
count as a harness. No catalog row is offered by a shell (LaunchCatalogModel::offered_by,
crates/farhelm-proto/src/launcher.rs:51), so the result is always empty. The Model field is left out for a shell with no
model (crates/gui/farhelm-gui/src/launcher/view.rs:2236). A registered agent whose ID is a family word is blocked the
same way. For a family word that names no agent, models are empty too, and the name fallback takes it.

Why wrong: R-5N5HH says the word chooses the agent 'if none is selected' and searches that agent's models 'with an agent
selected'. The product treats shells apart from agents (R-1EK0W's own group; the refusal 'Choose an agent or shell
before launching'), and a model search cannot serve a shell. R-8TXJ4 (CONTRACT/harness-shells.md) settles the reading:
'A shell launch has no agent, model, effort, permission mode'. With a shell chosen no agent is selected, so R-5N5HH asks
for the agent.

Workaround: `harness:grok`, or the chip.

How to verify: search_tests.rs has no case with a shell chosen; add `grok` with harness Bash and expect the Grok row
preselected. Source analysis only.

Fix: treat a chosen shell as no agent for names_agent.

Confidence: confirmed in source.

Possible cover: none known.

`trailing-retired-grok-launcher-search-hides-grok-build.md` is the same misreading for a retired agent. One change to
what counts as a chosen agent in search can fix both.
