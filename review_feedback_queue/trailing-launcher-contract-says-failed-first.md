# Launcher contract says failed first messages live only in desktop memory while direct-agent recovery persists them

Reviewed commit: a0741ad30221abe8a988f33a3b10cdce58c4903e

## TLDR

The launcher's retention promise contradicts the recovery that lets users retrieve a failed direct-agent first message
after reopening Farhelm.

## Details

Review messages-13/f2 at a0741ad30221abe8a988f33a3b10cdce58c4903e

CONTRACT/launcher-flow.md:579-580 (R-1ZYR9) says "keep the first message only in desktop memory" after acceptance and
startup failure. CONTRACT/direct-agents.md:815-821 (R-ATSYP) includes that very first message across desktop and
supervisor restarts. crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2993-3005 (R-ACCKR) explicitly includes
failed starts. runtime.rs:824-825,1907-1910,2053-2074 gives the waiting prompt its own ID and records its text as
undelivered. Scope the memory-only statement to the launcher's separate Copy buffer and reference direct-agent
persistence. The narrower stored-launch exclusion in CONTRACT/session-creation.md:458-468 still applies.

Suggested bucket: other, contradictory product rules. Confidence: confirmed statically.

Possible coverage: R-EY9J7 uses the narrower recovery-copy wording.
