# Stop can attribute cleanup failures for two hidden terminals to the same Terminal N

Reviewed commit: 1255f0c025272f1caa55a47ea86d15e5bb17ab16

## TLDR

When two tabs shared a stored number but showed different names, Stop can blame the older tab for the newer tab's failed
cleanup after both disappear.

## Details

Review terminal-7/l4 at 1255f0c025272f1caa55a47ea86d15e5bb17ab16

CONTRACT/terminal-tabs.md:163-169 (R-PEVNX) explicitly allows duplicate stored numbers after recovery.
crates/farhelm-proto/src/lib.rs:2666 assigns the later tab a fallback. Both shells can exit before cleanup completes,
e.g. while scope cleanup is unavailable.
crates/farhelm-supervisor/src/service/core/host_tabs.rs:216-224,1551-1571,1608-1620 retain hidden tabs independently. In
crates/farhelm-supervisor/src/service/core.rs:16386-16396,19287-19311 Stop excludes both from visible and then gives
each its raw number because neither conflicts with a visible name. Even if only the newer cleanup fails, it can report
the older tab's number. Check the naming helper with two finished entries sharing one stored number. Use the generic
closing-tab description for ambiguous hidden numbers and cover this case beside core.rs:19703. R-PHXYW calls for the
names users saw.

Suggested bucket: other, a rare diagnostic mixup only. Confidence: confirmed by source, no execution.

Possible coverage: R-PEVNX accepts reused names after removal but here both entries are retained in the same Stop.
