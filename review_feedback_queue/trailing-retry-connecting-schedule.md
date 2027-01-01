# Retry during Connecting restarts the full schedule, a case missing from the revised retry contract

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Pressing Retry near the end of the quick attempts buys another full minute of quick attempts. The updated rules leave
this out of their exhaustive list.

## Details

Review report reconnect-2/l3 on 6fd7325914a6df73099b6c6c0ca5018224c8f9f8 (revised contract, pre-existing behavior).

Pass 2 clarifies attribution. 6fd73259^:crates/farhelm-helm/src/manager/INTERNALS.md:61–64,299–307 already omitted this
case. The revised list explicitly covers connected Retry and retains that omission while the changed manager comment
describes restarting during Connecting. crates/farhelm-helm/src/manager/CONTRACT.md:99–102 sends other states to
R-DG7E9. manager/INTERNALS.md:61–64,297–306 limits fresh windows to listed changes. On an idle SSH host still Connecting
after six failed dials, crates/gui/farhelm-gui/src/hosts/offers.rs:685 and menu.rs:637–644 allow Retry. Trace
crates/farhelm-helm/src/manager.rs:4270–4272,4441–4447,6342–6355,6277–6284,5786–5809. Interrupting the last wait
preserves active but discards the index. The next phase starts at zero with all six waits, exactly as
manager.rs:4240–4243 says. No connection was lost or freeze resolved. Distinguish restarting an ongoing window from
entering active mode in both summary and detail, and specify the schedule in R-AGKEP. The new test at 17474 starts Retry
only after Connected. Synthesis confirms a distinct case from reconnect-1/l1. CONTRACT/session-view.md:277 makes Try now
the menu Retry. R-AGKEP and spec-lore/crates/farhelm-helm/src/manager/HISTORY.md:8–10 intentionally restart even a
recovered connection when Retry reaches it connected. The card recheck at session_pane/unavailable.rs:863–871 precedes
the host-only route at hosts.rs:2525–2529. The rules do not settle whether to admit an outdated card request. Keep that
UI timing concern separate. manager.rs:1542–1559,7716,7908–7950,2031,5950–5971 and client.rs:2270 retire the shared
helm-to-supervisor connection, withdraw waiting alerts still in grace and restart attempts for that host. Discovery pass
1 traced the withdrawal through manager.rs:8295–8312,8557 and client.rs:2270–2273,2082–2119,2152–2189. Active terminal
attachments detach, incomplete uploads and downloads can fail, TCP relays close and pending replies drain
(client/CONTRACT.md:710–724,842–848 R-RMEXQ, R-Y967T, R-M53EJ). This identifies affected work if already present,
without asserting any particular transfer starts in the recovery interval. It does not restart the supervisor or its
sessions or cancel already started agent mutations (R-Y967T).

Suggested bucket: other, contract ambiguity with no demonstrated customer harm. Confidence: confirmed by source.

Possible cover: R-DG7E9 could mean only switching regimes, but does not tell a reader whether to retain or reset the
remaining attempts.

Proposed drop: none.
