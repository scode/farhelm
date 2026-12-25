# Claude's `--settings` is refused in Custom permission flags

Farhelm now refuses `--settings` in Custom permission flags for Claude Code, as it does Codex's `-p`/`--profile` and
Grok's `--leader`/`--no-leader`, because it passes that flag itself (R-QTED7, `CONTRACT/launch-agent-options.md`). The
agents overview names only the other two as examples, and the Claude Code page does not mention it.

What a user can trip over: a session, template or recent setup saved with the flag. Restart and a plain Replace keep
working, while Clone, Replace with, Restart with and the template are refused until the flag is removed. Claude's own
settings files are the place for those settings.
