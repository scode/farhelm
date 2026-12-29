# An unsaved Escape refusal of a child permission loses its delivery warning when the runtime reconnects

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

After the user refuses a subagent request with Escape, the request can reappear on reconnect without the transcript
warning that the refusal might not have reached Codex.

## Details

Review codex-9/l12 at 4202cc9c28b46500c00eb1f7758f80980186f53e

crates/gui/farhelm-gui/src/direct_agent/view.rs:5310-5316,5342-5348 targets a shown permission between turns. Under
crates/farhelm-supervisor/src/direct_agent, codex/input.rs:944-951 routes this user stop to codex/requests.rs:356-364.
Lines 561-576 remove the wait and emit its reply as Protocol, the same as automatic withdrawals. driver.rs:163-176
excludes it from user messages. runtime.rs:2277-2302,2321-2339 therefore omits it when rebuilding from an earlier
checkpoint, contrary to R-650Q4 at CONTRACT.md:1393-1399. Ordinary Decline at requests.rs:388-390 uses PermissionAnswer.
Distinguish an explicit request stop from automatic refusal and track its answer for recovery. Check the transcript
after replacing the core before its refusal checkpoint is acknowledged, comparing Decline and Escape. This concerns the
runtime warning, independent of any local viewer notes.

Suggested bucket: other, missing delivery feedback on reconnect. Confidence: confirmed by static inspection of the
outbound classification and recovery filter.

Possible coverage: none

Additional evidence: runtime.rs:6390-6402 invokes recovery on adoption. The same misclassification suppresses the
warning on agent exit at runtime.rs:1814-1826. Compare acp.rs:3757-3770,6925-6937 using PermissionAnswer for the
equivalent explicit stop. codex/tests.rs:1288-1297 asserts the reply bytes but not the message kind. Broken stdin
explicitly reported by the host still produces a generic notice at runtime.rs:3045-3061.
