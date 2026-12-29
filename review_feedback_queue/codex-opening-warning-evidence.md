# A refused Codex opening downgrades observed unrestricted access to a possible bypass in the session list

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

When Codex explicitly reports Full access during a Guarded opening and Farhelm refuses it, the shield still warns but
says only that the agent may have run without checks.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review codex/l8 at `crates/farhelm-supervisor/src/direct_agent/codex/open.rs:124`.

Under crates/farhelm-supervisor/src/direct_agent/, codex/open.rs:100-107,124-129 latches the legacy bool. :193-201
returns before the new evidence path. codex/policy.rs:385-391,417,443-445,573-577 only projects observed evidence with
an active policy. runtime.rs:3432-3453,4282-4297 and ../service/status.rs:782-783 send the legacy flag without
observed_unrestricted. crates/gui/farhelm-gui/src/session_list/row_marks.rs:183 and permission.rs:179-188,209-211
consequently use possible-bypass wording. R-X3YRS in CONTRACT/session-status-row.md:384-387,400-402 requires an observed
warning for conflicting root reports too. Compare codex/tests.rs:2189-2196, which checks only the bool. Carry an
independent observed bit from the identified opening into run history even without a live offer, keeping current access
unknown. Check the summary and hover after failed opening and adoption, excluding children.

Reviewer priority — other, inaccurate evidence wording while the shield remains escalated. Confidence: confirmed by
source only.

Possible overlap — R-XK5ZE reserves ambiguous wording for legacy-only evidence. This is a fresh report on a current
supervisor. l6 concerns the separate assertion that every switch fails.
