# Claude's `--settings` is refused in Custom permission flags

Farhelm now refuses `--settings` in Custom permission flags for Claude Code, as it does Codex's `-p`/`--profile` and
Grok's `--leader`/`--no-leader`, because it passes that flag itself (R-QTED7, `CONTRACT/launch-agent-options.md`). The
agents overview names only the other two as examples, and the Claude Code page does not mention it.

What a user can trip over: a session, template or recent setup saved with the flag. Restart and a plain Replace keep
working, while Clone, Replace with, Restart with and the template are refused until the flag is removed. Claude's own
settings files are the place for those settings.

For the custom commands and Claude Code pages, distinguish the Command tab from Custom permission flags. A command
declared as Claude can still pass `--settings`. If the start or resume command contains the flag before `--`, Farhelm
leaves out its tracking hooks. Older saved Claude sessions with the flag behave the same way. Restart may be
unavailable. See R-ESR6G and R-Q6EV7. The hook injection page says custom commands always get the hooks once you declare
the agent, which needs the same exception.

Claude Code 2.1.358 silently used the last `--settings` only. The check stops at the first bare `--` even in a
command like `env -- claude --settings strict.json {farhelm_args}`. That flag, or one supplied by a variable or a
wrapper script, can still cost the user their deny rules or conversation tracking, depending on the order.

The agents overview's YOLO tooltip says Farhelm never inspects the command. The user's answer still decides YOLO.
The settings check only determines whether Farhelm adds its tracking hooks.
