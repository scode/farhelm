# History: crates/gui/farhelm-gui/src/session_pane

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2027-01-02 (R-75PZX, R-CA47T, R-BQP53) Shell tabs belong to the session. Changing its agent can leave a shell focused
  while the agent's own view, outstanding question and early dismissal of a recovery card all expire.

- 2026-12-27 (R-A8JR4) The one-click decision assumed the only risk was stopping work. A resumed Codex goal can start
  spending before the user types anything, even after an interruption. Decision 2 of `direct-agent-codex` made that a
  separate question and kept the card's refusal to grant stop permission.

- 2026-12-08 (R-A8JR4): decided that Restart on the interrupted card starts on one click, with no confirmation, as
  Restart asks only about a working agent, settling the open question between P0432.6 (the agent restarts only when the
  user chooses and confirms) and I0431.2 (the card's Restart starts without confirmation); source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-24 (R-75PZX): whether the session's row lists shell tabs joined what decides what the pane mounts, and the
  recovery card, which used to drop the open session's whole terminal set, now replaces only its main surface while
  shell tabs are listed (R-S4T8H). It still drops a parked set. Source: the triage outcome
  `recovery-card-strands-live-shell-tabs`, built by the `tab-closes-ask-and-report` plan

## Rule moves

- 2026-12-12 (R-RXT95, R-75PZX): R-RXT95 bound both the session list and the session pane; its pane half, which store
  and connection state decide what the pane mounts, moved to R-75PZX in the pane's INTERNALS, so a change to the pane is
  routed to it. It also gained whether the session is retired, which the pane already followed, and the parked set a
  directly integrated agent's submitted work keeps (R-CZFGC): mounted once terminals are allowed, kept behind the
  unavailable card, dropped by the recovery card (R-S4T8H); source: plan `queued-prompt-delivery`, PR 03's
  spec-compliance review
