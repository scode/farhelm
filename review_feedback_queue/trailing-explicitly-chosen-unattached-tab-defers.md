# An explicitly chosen unattached tab defers upload interruption reports despite the no-terminal reporting rule

Reviewed commit: ac55bc0b7850c91bf83f3fb46c7b9c13a66f73c3

## TLDR

If the user selects a shell beyond the 32 attached tabs and another shell with an upload closes, Farhelm gives no
interruption report until the user changes tabs or sessions.

## Details

Review hosts-12/l8 at ac55bc0b7850c91bf83f3fb46c7b9c13a66f73c3 introduced the switch behavior and product wording,
retaining the old hidden-strip policy.

Static source under crates/gui/farhelm-gui/src/. terminal/set.rs:1727-1750,1809-1820 permits an explicit choice and ends
restoration. At :2125-2145 only the first 32 get terminals. After roster removal at :2156-2163, :2247-2255 passes false
to terminal/attachments.rs:1821-1844, leaving the interruption pending. session_pane.rs:996-1009 checks for a missing
set or visible recovery card, neither of which applies. terminal/attachments.rs:818-831 skips this selected session.
terminal/set/tests.rs:3116-3154 explicitly expects silence with 34 tabs reduced to 33. Compare
CONTRACT/attachments.md:72-75,326-327 R-DYVZK, which promises a notice if no terminal or chat is shown. Treat a settled
explicit tab without a terminal as unable to report, preserving waits during opening or restoration. If the deferred
report is intentional, reconcile the product wording and test.

Suggested bucket: other, delayed feedback in a large session. Confidence: confirmed by source for the delay, likely for
the product mismatch given the narrower internal wording.

Possible coverage: terminal/INTERNALS.md R-6YTCT names a missing terminal set, but does not explicitly accept delaying
feedback on a settled unattached tab. R-P79B4 covers restoration only.
