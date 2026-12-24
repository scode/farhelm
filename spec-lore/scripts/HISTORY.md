# History: scripts

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-08 (R-MCPW6): decided on the maintainer's behalf that the desktop smoke ends local terminal hosts even when
  the local supervisor did not stop, settling the open question between I0265.4 (run the command only once that
  directory's supervisor is seen gone) and the code, which waits for remote state directories only; source: resolved on
  the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-MCPW6): the desktop smoke began running `stop-terminal-hosts` on a state directory with an `agents`
  entry as well as one with a `hosts` entry, so agent hosts it leaves end like its terminal hosts; source: plan
  directly-integrated-harnesses-acp, PR 1.
- 2026-12-23 (R-ZF3K2): the media stacks' supervisors ran with nothing changed from what ships. Headless Linux runs now
  turn systemd scopes off, because their private session bus reaches no user manager and a supervisor without one is to
  refuse sessions. Why the harness does not use the real user manager is in `spec-lore/crates/farhelm/HISTORY.md`, "The
  scope opt-out" (R-S4XJZ); source: plan require-systemd-linux, PR 1.
