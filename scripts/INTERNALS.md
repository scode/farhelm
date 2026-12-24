# Scripts: changing the tooling

Rules for changing particular tools under `scripts/`. The rules that cover all development tooling (a single-user
machine, one tooling run per checkout) are in the root `INTERNALS.md` (R-JZ3D1, R-6HKFY).

## Summary

- R-Z9TZJ: The agent-screen capture tool skips author-name parts shorter than three characters, with a manual read of
  the diff as backstop.
- R-ZF3K2: The README and docs media stacks run the bare `farhelm supervisor run`, so they test what ships, except that
  headless Linux runs turn systemd scopes off.
- R-MCPW6: Desktop smoke stops terminal and agent hosts via `farhelm internal stop-terminal-hosts` on state dirs with
  `hosts`/`agents` and keeps the run dir on timeout or nonzero exit (remote waits for supervisor exit; local runs even
  if supervisor survived; detail).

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
so they exercise what ships. A headless Linux run has a private session bus with no user manager, so it uses the scope
opt-out (R-S4XJZ).

enforced_by: review

### R-MCPW6: How the desktop smoke ends its terminal and agent hosts

Unlike the test harnesses' state directories (R-B7SE2), the desktop smoke (`scripts/gui-e2e-smoke.py`, which stops its
stack through `scripts/gui-agent.py`'s `stop`) ends its terminal and agent hosts by running
`farhelm internal stop-terminal-hosts` on each state directory that has a `hosts` or an `agents` entry. The stack waits
for its helm to stop, too. For a remote state directory it runs the command only once the supervisor that could start
another host there is seen gone. For the local state directory it runs the command even when the local supervisor did
not stop, after recording that failure, so most local leftovers end at once; a surviving supervisor could start another
host afterwards. When any state directory's supervisor, local or remote, is not gone within its bound, or the command
does not exit 0, the run's stop fails and its run directory stays for a person to retry.

enforced_by: review
