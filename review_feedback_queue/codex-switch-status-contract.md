# The status contract still says an unrestricted Codex report fails a Guarded run even during an allowed switch

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

The status rules say a session launched Guarded stops when Codex reports Full access, even though the new permission
picker allows that switch and the session continues.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review codex/l6 at `CONTRACT/session-status-row.md:400`.

This change invalidated the blanket statement at CONTRACT/session-status-row.md:400-402 (R-X3YRS) and the reason given
for retaining the old latch at crates/farhelm-supervisor/src/service/status/CONTRACT.md:307-316. Even the old boolean is
still set on current runs at crates/farhelm-supervisor/src/direct_agent/codex.rs:847-850. In that module
CONTRACT.md:2305-2310 allows either policy while waiting. codex/policy.rs:593-611 accepts a matching dispatched Full
report and codex/tests.rs:362-377 explicitly requires Ready even when that report precedes rejection. Restrict failure
language to reports outside the permitted combinations and describe retention independently of failure. No runtime
defect claimed.

Reviewer priority — other, contradictory specification for an otherwise functioning change. Confidence: confirmed by
source.

Possible overlap — R-30RW7 limits its legacy paragraph to the old latch, but the live driver still writes that latch and
R-X3YRS has no such qualification.
