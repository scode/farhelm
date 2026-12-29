# A lost Codex session can retain a green shield after an unidentified permissions update

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

Farhelm can report that it lost the Codex conversation and still show that the agent currently reports restricted
access, even though further changes are no longer tracked.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review codex/l11 at `crates/farhelm-supervisor/src/direct_agent/codex.rs:617`.

Under crates/farhelm-supervisor/src/direct_agent/, start from a confirmed Guarded root with no pick. codex.rs:811-821
rejects settings without a thread before report can invalidate evidence. Lines 1159-1160,613-617,653-663 call lost and
mark the driver failed. codex/policy.rs:546-557 invalidates evidence on gap or dispatched loss only. Updated after
checking late handling and tests. codex.rs:1138,567-586 ignores subsequent settings notifications, :1309-1322 also skips
gap invalidation after failure. runtime.rs:6320-6346 publishes the new core status without closing the link.
codex/tests.rs:787-806 tests an identified root widening which reaches report(), not this earlier failure.
runtime.rs:3403-3409,3472-3478,4203-4211 reports session loss and Error but :1106-1108,3441-3454,4282-4288 preserves
Reported and Restricted while the host stays connected and stdout open. ../service/status.rs:782-783,894-898 exports it
without unknown_authoritative. crates/gui/farhelm-gui/src/session_list/row_marks.rs:369-374 and permission.rs:150-162
retain green per crates/farhelm-proto/src/direct_agent/permissions.rs:62-70. This contradicts R-QJB3P
CONTRACT/launch-agent-options.md:313-319. Withdraw current evidence on driver failure while retaining history, as gap
does. Check both list and offer after failure with no pick and the process still running.

Reviewer priority — other, misleading status alongside a visible error. Confidence: confirmed by source only.

Possible overlap — approval-ui/l14 has unknown evidence and a historical warning. Here current evidence remains positive
with no historical warning. Protocol/l4 concerns stale cache only.
