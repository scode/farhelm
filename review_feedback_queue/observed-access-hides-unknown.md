# A prior unrestricted report hides unknown current access in session hover and accessible text

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

After a direct agent loses its host connection, a session with an earlier YOLO observation still warns about that
observation but omits that its current access is unknown.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-ui/l14 at `crates/gui/farhelm-gui/src/permission.rs:210`.

crates/farhelm-supervisor/src/direct_agent/runtime.rs:4280-4289 explicitly clears source and risk while preserving
warnings, exported at crates/farhelm-supervisor/src/service/status.rs:782-783. In
crates/gui/farhelm-gui/src/permission.rs:179-184,209-214 the historical observation returns before either stale or
unknown can be named. session_list/row_marks.rs:183-185,209-250,280-285 and session_list/summary.rs:298-306 use that one
reason with launch facts. R-QJB3P CONTRACT/launch-agent-options.md:310-319 says “Say when access is unknown.” R-XK5ZE
harness/CONTRACT.md:71-73 distinguishes both. Preserve the warning and append uncertainty for modern summaries, as
direct_agent/slash.rs:1039-1048 does. Compare session_list/row_marks_tests.rs:792-795,833-858 which tests stale or
observed separately. Check a modern observed summary with unknown source.

Reviewer priority — other, incomplete status description with warning intact. Confidence: confirmed by source only.

Possible overlap — R-X3YRS CONTRACT/session-status-row.md:394-398 limits legacy-only wording. Here the modern summary
contains an explicit observation. codex/l8 instead lacks that observation. protocol/l4 concerns a stale positive
reading.
