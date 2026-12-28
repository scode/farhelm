# Restart can delete the only launch evidence before its final check for a finished Claude turn

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A Restart of an unconfirmed launch can start fresh despite a finished-turn report waiting on disk when the transcript is
not visible to Farhelm.

## Details

### Source from `agent-lifecycle/l7`

Change under review: 661e1e843848ab09090d32e02cd947bf270a45ba

Location: `crates/farhelm-supervisor/src/service/core.rs:14099`

Under crates/farhelm-supervisor/src/service/, consider a terminal-less launch with empty terminal_address, a launch
record and a Claude capture with transcript path but no completed turn. Let the first drain (core.rs:13656) put back a
valid Stop report on a temporary read failure (report_files.rs:363-370). The host is gone. core/host_restart.rs:588-640
queues the current record and core.rs:14099 removes it before the final capture_pass at :14104-14113. On this second
read the new core.rs:18291-18302 path gets NoHostStarted from core/host_handover.rs:1598-1607, permanently refusing the
now readable report. core.rs:14123-14165 can therefore choose Start for a missing transcript. R-31KTP
core/INTERNALS.md:222-228 requires the waiting report to count. Keep the record until after final reconciliation or
preserve its socket name for the drain. Compare the same report with retirement before and after that pass. This
ordering predates #6358, which relies on the record to deliver its new guarantee.

Discovery revision resolving the row premise: store.rs:3768-3784,5338-5356 opens the generation with empty address.
service/core/host_restart.rs:805-833 and service/core.rs:14668-14700 retain an unconfirmed replacement without a
terminal. A SessionStart for that replacement can now be admitted from its record before the next Restart
(service/core/vendor/positional.rs:98-103,232-235), leaving a locator. No second fault is needed: its still-running host
can receive a finished turn report after the initial drain, then disappear before settlement (e.g. the previously
unanswered host finally processes shutdown). The report can already be on disk when the host goes away. The old terminal
is absent, so no held-generation exclusion at host_restart.rs:580-615. The existing waiting-turn test
service/core/tests/claude_restart.rs:649-661,703-719 always holds a terminal and has no dependency on the retired
record. Keep evidence through the final pass subject to the cleanup requirement R-XKDVE.

Suggested bucket: other, narrow fallback to fresh start with notification, no demonstrated deletion of conversation
content. Confidence: confirmed by source for this ordering. Timing and frequency not observed.

Possible cover: CONTRACT/sessions-restart.md:196-198 R-KFY26 accepts fresh start after a lost or refused report but does
not authorize prematurely discarding its evidence. R-6HGQG concerns absent evidence, not retiring available evidence
before the final pass.

Proposed drop: none
