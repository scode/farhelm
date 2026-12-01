# Scripts: changing the tooling

Rules for changing particular tools under `scripts/`. The rules that cover all development tooling (a single-user
machine, one tooling run per checkout) are in the root `INTERNALS.md` (R-JZ3D1, R-6HKFY).

## Summary

- R-Z9TZJ: The agent-screen capture tool skips author-name parts shorter than three characters, with a manual read of
  the diff as backstop.
- R-ZF3K2: The README and docs media stacks run the bare `farhelm supervisor run`, so they test what ships.
- R-MCPW6: The desktop smoke ends terminal hosts with `farhelm internal stop-terminal-hosts` on each state directory
  with a `hosts` entry, and keeps its run directory if a supervisor does not stop within its bound or the command exits
  nonzero; whether it may run on the local state directory before that directory's supervisor is seen gone is undecided
  (open question).

## Rules

### R-Z9TZJ: Short author-name parts are not scrubbed

`scripts/capture-agent-screens.py` replaces the parts of the Git author name in captured screens, but skips parts
shorter than three characters. The manual read of the diff that `docs/agent-screen-fixtures.md`, "Personal data", asks
for is the backstop.

Why: to avoid false matches.

enforced_by: review

### R-ZF3K2: Media stacks run the shipped supervisor

The README and docs media stacks (screenshot and video capture: `scripts/readme-screenshot.sh`,
`scripts/docs-screenshots.sh`, `scripts/readme-video.sh`) start their supervisors as the bare `farhelm supervisor run`,
so they exercise what ships.

enforced_by: review

### R-MCPW6: How the desktop smoke ends its terminal hosts

Common ground: unlike the test harnesses' state directories (R-B7SE2), the desktop smoke (`scripts/gui-e2e-smoke.py`,
which stops its stack through `scripts/gui-agent.py`'s `stop`) ends its terminal hosts by running
`farhelm internal stop-terminal-hosts` on each state directory that has a `hosts` entry. The stack waits for its helm to
stop, too. For a remote state directory it runs the command only once the supervisor that could start another host there
is seen gone. When any state directory's supervisor, local or remote, is not gone within its bound, or the command does
not exit 0, the run's stop fails and its run directory stays for a person to retry.

open-question: I0265.4 says the desktop smoke runs the command on each such state directory "but only once the
supervisor that could start another host there is seen gone (the stack waits for its helm too)". Today
`scripts/gui-agent.py`'s `stop` follows that for remote state directories only: for the local state directory it runs
`stop_terminal_hosts` even when the local supervisor did not stop, after recording that failure. Must the local command
also wait until the supervisor is seen gone? The other side is the code; no rule states it.

enforced_by: review
