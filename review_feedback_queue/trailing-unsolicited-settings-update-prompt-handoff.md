# An unsolicited settings update before prompt handoff can suppress the new model check

Reviewed commit: 49244895ddca5a38a3512907ee7ce226ae77c8e8

## TLDR

Farhelm can warn that a switch failed and keep the wrong model for Restart even when Codex applied it.

## Details

Review codex-14/l4 at 49244895ddca5a38a3512907ee7ce226ae77c8e8

Under crates/farhelm-supervisor/src/direct_agent/, runtime.rs:1294–1333,1386–1401 processes successive lines of one host
record synchronously. A switch reply can release a queued second start (codex/settings.rs:1087,
codex/input.rs:406–424,502–509). The new switch is already marked sent before checkpoint and handoff. A following root
settings notification in that same record necessarily predates the second start. codex.rs:1076–1123 passes no unsent
information to notification, and :832–844, codex/settings.rs:720–727 assign the report to that start anyway. Acceptance
at codex/input.rs:651 then consumes it at codex/settings.rs:687–692,733–745,1004–1015 and skips thread/read. For
instance a late update for the first switch reports its pair while the second requests a different one. The prior
notification-only path already lacked correlation, but this now defeats #7058’s new read even with readily available
evidence. R-A6JEC requires an update answering this switch. Use the runtime’s unsent information to restrict such
reports to updating current settings and still check the accepted start. Inspect the multi-line path against the
single-step notification tests. Synthesis: runtime.rs:454–462,1574–1580 already classifies unassigned intent as unsent.
codex/tests.rs:40–51 always gives the driver an empty unsent slice, so its early-report cases cannot detect this. In
runtime/tests/codex.rs the switching peer never emits the unsolicited update. The strongest ordering is a first switch
check still pending after completion, a newer pick and queued prompt, then a single host record with the first read
reply and a notification. No assumption about a goal is needed. The defect is established for these permitted input
orders, without evidence of their frequency in Codex.

Suggested bucket: other, incorrect switch indication and persistence under specific ordering. Confidence: confirmed by
source inspection only.

Possible coverage: none
