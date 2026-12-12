# Guarded setup can classify the same reported switch as both unrestricted and safe to release prompts

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A conflicting name and ID can make Farhelm flag YOLO and release waiting prompts at once. Actual unguarded work is
unconfirmed.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

This is about inconsistent treatment of a single report. Actual permission bypass depends on how the agent interprets
the conflicting mode.

Reviewer `clear/l37`, log line 117, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location —
`crates/farhelm-supervisor/src/direct_agent/acp.rs:903-923,943-946,985-996,1124-1131 and antigravity.rs:79-99`

TLDR: During a Guarded clear Farhelm can mark the run as having switched to YOLO yet send a waiting prompt on the very
same mode report.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: crates/farhelm-supervisor/src/direct_agent/antigravity.rs:84-115
accepts asking modes by ID alone but identifies unrestricted ones by ID or name. For a switch during carried settings to
a listed mode whose ID is accepted as asking but whose name indicates unrestricted permissions,
acp.rs:1203-1211,2064-2072 latches YOLO. :979-998,1060-1073 detects the unrestricted mode yet :1019-1022 returns false
based on ID, so setup releases held work. :1485-1496,2407-2412 has the same conflict after a gap.

R-3CZP5 direct_agent/CONTRACT.md:482-496 identifies auto/default as Guarded and requires stopping on a reported switch
away from asking during settings. Resolve conflicting evidence explicitly in a single adapter decision for the setup
check.

Check consistent outcomes for the live and gap branches alongside acp/tests.rs:3139-3187. Different from l3: the mode is
listed, recognized as unrestricted, and stays current.

Bucket other for the contradictory classification, confidence confirmed for the source decisions only. Actual unguarded
work not established. Would be potentially highest if an agent uses that ambiguous mode without safety checks. No
in-tree evidence of such vendor behavior.

possible_cover R-3CZP5:482 names asking IDs and CONTRACT/session-status-row.md:387-389 R-9K96Q says observed YOLO is
display only, but neither explains conflicting classifications inside the clear safety check itself. Keep display latch
separate. proposed_drop false.
