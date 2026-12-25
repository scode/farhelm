# Older Claude versions waiting for plan approval read idle

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has Claude prepare a plan and switches away until it is ready. On somewhat older Claude versions Farhelm does not
recognize the screen that asks them to approve the plan. The session turns Idle, the waiting sound does not play and no
phone alert is sent, so Claude waits unnoticed.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. Claude normally updates itself past the affected versions, so this concerns users who pin a
version or install it in a way that does not update.

With no input box on screen, `ClaudeReader::read` reads Waiting only when "esc to cancel" is in the last two nonblank
rows (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:944-953`). Every other screen goes to change counting,
which gives Idle after three still samples and never Waiting.

Third-party captures show the plan footer as "ctrl+g to edit in <editor>, <plan file>" on 2.1.330 and 2.1.339
(github.com/mvschwarz/openrig/pull/4656), and with "esc to cancel" added on 2.1.341
(github.com/Sfaiug/agentkit/pull/4940) and 2.1.353 (github.com/jwgung/HerdRabbit/issues/235). Farhelm's own captures
stop at 2.1.319 and none shows a plan approval, so nothing protects the newer wording either.

Fix: recognize the plan question by its own words, with captures from an older and a current version. A decision that
such versions are too old to support would also settle it, but the fixture for the current one is still worth having.

Not included here: a footer broken over two rows in a narrow terminal is `narrow-claude-question-reads-idle.md`, planned
in `plans/queue/status-follows-the-agent.md`, PR 2. Whether newer versions that show the plan in a side panel and take
the answer in the empty input box read Idle is unknown. If a capture shows that they do, this belongs in `high`.

Confidence: likely. The reader is confirmed; the older footers come from other projects' captures. Possible cover:
R-HSP22 accepts wrong status between waiting and idle in general. R-X67KB says that a definite gap for Claude is a
defect.
