# History: crates/farhelm-helm/src/notices

Read before changing or removing a cited rule; nothing here is a current rule.

## Alerts

- 2027-01-02 (R-JT5RA, R-AQNXK, R-PZ5XH, R-KXXRN, R-30P76, R-898F6, R-AW5H3, R-7GK73): A session used to identify one
  agent. Once another can take its place, clearing the first one's mark or ending its wait could withdraw the second
  one's alert. That's why the withdrawal carries the agent ID. See plan `keep-session-on-replace`.

- 2026-12-19 (R-KWMXF, R-PX0ES): the maintainer confirmed showing sanitized transport causes for all sends and a
  bounded, masked refusal body for Send test alone. Background sends still ignore bodies to keep titles out of logs.
  Source: maintainer decision 2026-12-19.

- undated (R-30P76, R-441ZS, R-898F6, R-DGH04, R-KXXRN, R-PZ5XH, R-Q0EM9, R-QMEWR): before the grace period existed, the
  reconnect blip window was only the 3-second settling time; source: I0568.4.
- undated (R-0880Z, R-8QPR7, R-AW5H3, R-QDESX): until helm schema 105 an agent's blocked report was an `agent_blocked`
  notice in the rail's bell instead of a session mark; schema 104 had widened the notice kinds for it; source: I0570.5.

- 2026-12-24 (R-Q0EM9, R-QMEWR): the sender takes one due alert at a time. Until then it took all that were due
  together, with the settings read once, and an alert already taken could no longer be withdrawn; behind a slow ntfy
  server, alerts went out for sessions the user had since answered, or after alerts were switched off. An alert waiting
  its turn can now also be lost to a reconnect, so R-QMEWR's window includes that wait. Source: triage outcome
  `batched-ntfy-alerts-ignore-late-changes.md`, plan `status-follows-the-agent`.

- 2026-12-29 (R-KWMXF, R-PX0ES): Send test's excerpt leaves out redirect and HTML bodies and prefers the `error` text of
  a JSON reply. The app escapes it. Until this change the helm escaped it too, so line breaks showed as escaped escapes.
  The 2026-12-19 decision stands: masked, bounded, and Send test only. Source: review finding
  `refused-test-alert-shows-raw-reply.md`, plan `settings-and-ntfy-ux` (implementation date).

## Delete and Replace notices

- 2026-12-31 (R-068V0) In plan `agent-replace` the maintainer chose to save a result that leaves or may leave both
  sessions even when the agent gets a timely reply. Its command may already have stopped listening.

- 2026-12-26 (R-068V0, R-T383X): The helm saves every Delete or Replace cleanup notice, including a timely one, and
  sends its ID to the app so Dismiss can mark it read. Until then only a late one or an agent's Delete was saved, so
  dismissing the window's copy, or a reset, lost the leftover path. Source: the TODO entry on persisting left-behind
  checkout notices, plan `delete-trash-and-bell-notices`.

## Schema changelog

- undated (R-QC9C7): helm schema 47 added the dedicated ntfy settings singleton; source: I0572.1.
- undated (R-MQ9HK, R-2QSFJ): helm schema 69 added the durable announcement queue and the database's creation build;
  source: I0482.1.
- undated (R-809DX, R-6FGS2): helm schema 101 admitted the app-wide announcement notice and added its nullable
  preference, which the store's schema 101 step shows is `check_announcements`; source: I0488.1.
- undated (R-87XKZ): the 104 to 105 step created `session_blocked` and deleted the `agent_blocked` notices the mark
  replaced, without rebuilding `notices`; source: I0563.12.
- 2026-12-26 (R-PWMJ4): helm schema 120 admitted app-wide failed agent launch notices. The environment's host is gone
  before the notice is written. See the TODO on failed background sandbox and container launches with no waiting
  requester, plan `delete-trash-and-bell-notices`.
