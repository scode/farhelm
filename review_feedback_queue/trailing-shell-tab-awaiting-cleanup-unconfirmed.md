# A shell tab awaiting cleanup after an unconfirmed close can incorrectly advise Reconnect

Reviewed commit: 39072d9beefe5e95397abfce5415890f921d62eb

## TLDR

After Farhelm fails to confirm a shell tab closed, reopening it can suggest trying Reconnect shortly even though Farhelm
will only keep trying to close it.

## Details

Review hosts-16/l4 at 39072d9beefe5e95397abfce5415890f921d62eb

Under crates/farhelm-supervisor/src/service/, core/host_tabs.rs:1493-1506,1575-1624 can settle an unavailable startup
placeholder, then fail to confirm shutdown. mark_end_failed at 388-401 retains the original handle and sets end_failed
without host_ended. Such an unattributed tab stays visible (216-224) and resolves at terminals.rs:245-249. A fresh
attach (e.g. reopening the session and selecting the tab) gets the old transient cause such as Busy.
handlers.rs:1884-1890 recommends Reconnect, but core/host_tabs.rs:230-242,1737-1739 and core/host_handover.rs:1982
explicitly exclude that tab from re-adoption. Cleanup retries instead (R-NN9S9, R-W9PAV). Preserve the close-pending
fact from the resolved tab and explain the ongoing close rather than recommending a futile retry (R-YP71A). Verify by
tracing an unconfirmed end of a Busy placeholder into a fresh attach, missing from the simple Busy case in
core/tests/host_terminals.rs.

Suggested bucket: other, misleading advice on a rare cleanup failure. Confidence: confirmed by source only. Revision
after tracing shutdown: core/host_tabs.rs:1336-1363 and 1426-1452 preserve a live child's placeholder, 1699-1713 calls
session_hosts.rs:336-356 which can fail confirmation. core/host_tabs.rs:325-330 still lists it. The GUI rebuilds from
that list at crates/gui/farhelm-gui/src/terminal/set.rs:2039-2053 and displays the refusal with Reconnect in
terminal/chrome.rs:205-235. core/tests/host_terminals.rs:9785-9829 and 9310-9317 exercise retained listing on failure,
4965-4983 exercise excluded adoption and 6157 onward tests transient advice, separately. None checks advice after failed
close.

Possible coverage: none
