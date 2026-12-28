# The reconnect card can report a deletion or a missing session during an ordinary restart

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

While Restart relaunches an agent, reopening the session or reconnecting a shell can say the session is being stopped or
deleted, or that it does not exist. Even an attachment upload can trigger the Stop or Delete message.

## Details

### Source from `reconnect/l10`

Change under review: 0a69e6bda45bb1c0d86ecc409bae8217d2b3d805 (new display of existing inaccurate refusals)

Location: `crates/farhelm-supervisor/src/service/handlers.rs:1845-1872`

Resolved by tracing attach while the restart holds its claim (crates/farhelm-supervisor/src/service/core.rs:13575-13578)
and keeps the session listed but off the active map (:14413-14458,14480-14512). In service/handlers.rs:1845-1872 any
contested shell claim says “being stopped or deleted”, even during ordinary upload staging
(service/uploads.rs:1029-1068). Main attach skips the claim and reads the absent entry as “no such session”. A shell can
reattach on link loss independently of the main terminal, and the Restart hold excludes tabs
(crates/gui/farhelm-gui/src/session_pane.rs:68-78). crates/farhelm-helm/src/terminal.rs:328-363,541-548 sends both as
retriable Other. crates/farhelm-helm-client/src/terminal.rs:923-934 and GUI terminal/chrome.rs:338-351 now display these
reasons. Compare service/handlers.rs:8101-8153 which pins the misleading words, and GUI
terminal/attached/tests.rs:1667-1706 which checks rendering with invented refusals. Give a neutral busy reason for a
contested claim and consult restarting_rows under the sessions lock as at handlers.rs:2804-2824 to explain a missing
agent during relaunch. Preserve retries.

Suggested bucket: other, misleading temporary diagnostic without deletion.

Confidence: confirmed by source for concurrent requests. No runtime observations.

Possible cover: R-48MNQ requires showing the reason, not misidentifying the cause.

Proposed drop: none
