# History: crates/farhelm-helm/src/approvals

Read before changing or removing a cited rule; nothing here is a current rule.

## Maintainer decisions

- 2027-01-02 (R-YART0, R-QK3AE, R-1K60C): The maintainer narrowed the decisions of 2026-12-24 and 2026-12-27. An
  approval can't authorize acting on another agent in the same session, even if the launch is identical. A Stop card
  that couldn't describe its target in time still authorizes stopping by session on the same connection. Source: plan
  `keep-session-on-replace`.

- 2026-12-27 (R-5V5T8, R-P5Y0N, R-QK3AE): The maintainer excluded resuming an active or unknown goal from both command
  permissions. The launch on a Restart card can stay identical while the goal changes, so holding the request to that
  launch alone would miss the change. See decision 2 of the `direct-agent-codex` plan.

- 2026-12-26 (R-6CE4M): the Restart heading and waiting-list label now follow the 2026-12-24 decision that a card shows
  what its action leads to.

- 2026-12-24 (R-6CE4M): the maintainer decided that "every question and card shows the whole action and what it leads
  to, or says what it can't show", and approved this text. A Claude Restart card named only the resume command, although
  Restart can start fresh (R-KFY26). The outcome also allowed one sentence saying so without the command; the plan chose
  the command, because the card then has everything that can run. Source: the triage outcome
  `agent-restart-card-omits-fresh-start.md` and the `approval-cards-tell-everything` plan.

## Links

- undated (R-6D18Q, R-9MT3V, R-QR62Q, R-TRH3Z): the preapproved Open/Dismiss card for a helm without a native opener
  dates from the browser UI, which needed the user's click to open a window itself; the standalone helm is gone, so only
  tests start a helm without an opener; source: I0900.4.

## The agent YOLO guard

- undated (R-P9FQE): the agent YOLO rule's entry point was once `yolo_guard::check_agent`, now a test-only helper;
  production calls `check_agent_wrapper` before the card and `check_agent_approved` after the wait and at dispatch;
  source: I0907.2.
