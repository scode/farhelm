# History: crates/farhelm-helm

Read before changing or removing a cited rule; nothing here is a current rule.

## Clients of the HTTP API

- undated (R-T9M0P, R-08Y9D): the removed browser UI also called the helm's HTTP API; once it was gone only the GUI did,
  so a route converted to the accepted form keeps no blocking mode for it; source: I0047.1, I0047.2.

## Loopback guard

- undated (R-A4NRA, R-B9YV9, R-FV91W, R-PDQWA): the custom-scheme origins the Dioxus webview needed were once allowed;
  they left with the Dioxus webview; source: I0550.3.

## GUI reset

- undated (R-JDYE1): when the GUI's reset design replaced its lost-reply reconciliation, retry keys and request fences,
  the helm dropped only machinery that existed solely for the old GUI; idempotency the command line or agents use (the
  launch idempotency keys in `crates/farhelm/src/agent_client.rs`, for example) stayed; source: I0070.2.
