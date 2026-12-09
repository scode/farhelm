# History: crates/farhelm-helm/src/approvals

Read before changing or removing a cited rule; nothing here is a current rule.

## Links

- undated (R-6D18Q, R-9MT3V, R-QR62Q, R-TRH3Z): the preapproved Open/Dismiss card for a helm without a native opener
  dates from the browser UI, which needed the user's click to open a window itself; the standalone helm is gone, so only
  tests start a helm without an opener; source: I0900.4.

## The agent YOLO guard

- undated (R-P9FQE): the agent YOLO rule's entry point was once `yolo_guard::check_agent`, now a test-only helper;
  production calls `check_agent_wrapper` before the card and `check_agent_approved` after the wait and at dispatch;
  source: I0907.2.
