# History: crates/farhelm-helm

Read before changing or removing a cited rule; nothing here is a current rule.

## Clients of the HTTP API

- 2026-12-26 (R-YFS7C): Only the helm knows which request lost its reply. A supervisor can refuse Restart with the same
  words, so clients need a distinct marker. Source: `uncertain-launch-and-restart-notices`.

- undated (R-T9M0P, R-08Y9D): the removed browser UI also called the helm's HTTP API; once it was gone only the GUI did,
  so a route converted to the accepted form keeps no blocking mode for it; source: I0047.1, I0047.2.
- 2026-12-26 (R-TPNGF): #1404 kept tab requests cancellable because the helm had nothing left to do locally if the
  caller disconnected. The helm now has to report late failures even when the window disconnects before the reply
  deadline. See plan `late-action-bell-notifications`, the TODO "Report late failures and unconfirmed outcomes of Stop,
  Restart, Rename, and session creation in the Notifications bell." See also the council's recommendation in
  `product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`, question 2.

## Loopback guard

- undated (R-A4NRA, R-B9YV9, R-FV91W, R-PDQWA): the custom-scheme origins the Dioxus webview needed were once allowed;
  they left with the Dioxus webview; source: I0550.3.

## GUI reset

- undated (R-JDYE1): when the GUI's reset design replaced its lost-reply reconciliation, retry keys and request fences,
  the helm dropped only machinery that existed solely for the old GUI; idempotency the command line or agents use (the
  launch idempotency keys in `crates/farhelm/src/agent_client.rs`, for example) stayed; source: I0070.2.
