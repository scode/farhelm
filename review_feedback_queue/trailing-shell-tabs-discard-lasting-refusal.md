# Shell tabs discard the lasting refusal marker and show the ordinary Detached banner instead of Session unavailable

Reviewed commit: 39072d9beefe5e95397abfce5415890f921d62eb

## TLDR

A shell tab needing repair looks like any other stopped connection. Its reason and manual Reconnect remain available,
but the promised Session unavailable heading never appears.

## Details

Review hosts-16/l5 at 39072d9beefe5e95397abfce5415890f921d62eb

CONTRACT/session-view.md:301-306 (R-48MNQ) requires Session unavailable for explicit lasting refusals, restricting only
automatic retry features to streams that retry. crates/farhelm-proto/CONTRACT.md:776-782 includes shell tabs.
crates/farhelm-proto/src/gui_api/CONTRACT.md:147-149 (R-W8BNX) explicitly includes them in presentation. Trace an
explicit tab selection after an unsafe folder refusal (crates/farhelm-supervisor/src/service/handlers.rs:1871-1873). The
helm sends both markers (crates/farhelm-helm/src/terminal.rs:350-365). In
crates/farhelm-helm-client/src/terminal.rs:691-694,1046-1051 the stopping branch discards lasting_refusal, and Detached
at 278-283 cannot carry it. crates/gui/farhelm-gui/src/terminal/chrome.rs:205-209 always uses Detached. Carry the
indication through stopped tab state and show the prescribed heading while preserving manual retry and remembered-tab
fallback. Parity tests (terminal/tests/parity.rs:96-100,261-262,378-389) compare two implementations that both discard
the bit. Check the actual marked tab presentation independently.

Suggested bucket: other, presentation mismatch with reason preserved. Confidence: confirmed by source.

Possible coverage: R-2VD3M requires manual Reconnect and the reason, without a heading exception. If the existing banner
is intended, clarify the product and wire rules.
