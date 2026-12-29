# /clear promises a specific Antigravity mode even though the new conversation chooses its own

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

With Skip permissions on, clearing after a mode change can open in a different mode from the one named before Enter.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l1 at `crates/gui/farhelm-gui/src/direct_agent/slash.rs:2714`.

Verified l1. crates/farhelm-supervisor/src/direct_agent/acp.rs:6090-6101 chooses the old opening ID for the offer.
crates/gui/farhelm-gui/src/direct_agent/slash.rs:2713-2716 promises that exact name. Trace a Default opening followed by
Plan and a new conversation reporting Plan. acp.rs:3437-3477 replaces opening at 2821, requests no native switch on this
launch and announces Plan. The skip flag remains on. Disclose that the agent selects its starting mode and report the
actual value on opening. The same wording problem applies when the new Guarded list offers only Default instead of Auto.
Synthesis confirms both paths. crates/farhelm-proto/src/direct_agent/permissions.rs:109-122,205-231 binds the offer but
RestoreOnClear carries no native ID. crates/farhelm-supervisor/src/direct_agent/acp.rs:6171-6173,3311-3317,2217-2245
sends session/new without a mode. antigravity.rs:110-113 adds only instructions. For Guarded, acp.rs:3446-3455,2489-2498
and antigravity.rs:136-143 select from the NEW list, whereas acp.rs:6077-6089 names the old list's preference. Disclose
the Guarded preference and fallback, not a guaranteed native name. R-A6JEC at CONTRACT.md:1962-1965 explicitly leaves
other modes to the agent.

Reviewer priority — other, incorrect preview with unchanged launch policy. Confidence: confirmed by source inspection
only.

Possible overlap — R-A6JEC permits the agent to choose its own mode but does not accept a misleading preview. R-QHC43.
