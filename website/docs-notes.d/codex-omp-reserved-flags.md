# More options are refused in Custom permission flags

Farhelm now also refuses Codex's `--no-daemon` and `--dangerously-bypass-hook-trust` and OMP's `--append-system-prompt`
in Custom permission flags, because it passes them itself (R-QTED7, `CONTRACT/launch-agent-options.md`). What happens to
saved sessions, templates and recent setups with such a flag is the same as in `claude-settings-flag-refused.md`.

What a user can trip over: OMP keeps only the last `--append-system-prompt`, which is Farhelm's unless its agent
instructions or hooks are turned off on the host, so instructions given that way did not reach the agent. The option is
refused on such a host too. The first message is the place for them.
