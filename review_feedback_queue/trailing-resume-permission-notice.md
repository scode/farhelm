# Cancelling a permission from a failed resume can hide the notice that Antigravity returned no history

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Cancelling a permission from a failed resume can hide the notice that Antigravity returned no history

## Details

Review report restart-history-2/l6 on a59e25757828a662fd62b7725a6dad0fb6aaf630

Under crates/farhelm-supervisor/src/direct_agent/, acp.rs:6272–6279,4515 and 4446 select a history-reporting fallback
load after an interrupted cold Restart and a rejected resume. R-A6JEC explicitly covers a pending permission at this
point (CONTRACT.md:2255–2261, acp/tests.rs:11020–11053). Its local cancellation at acp.rs:2446,7850 is emitted after
runtime.rs:3140–3144 replaces the transcript (3205–3214). transcript.rs:1590 counts PermissionResolved, so
runtime.rs:3166–3176 treats that cancellation as an earlier message even when the load itself returned none. This
contradicts CONTRACT.md:2225–2226 and CONTRACT/sessions-restart.md:377–378. Synthesis confirms transcript.rs:1287–1316
retains the resolution even without its original request. The test at acp/tests.rs:11020–11053 checks the cancellation
in isolation. The empty replay test at runtime/tests.rs:17169 covers held input without this cancellation. This differs
from l4 and restart-history-1/l1 and needs no trimming. Track whether the replay itself supplied content, separately
from events generated on entry, preserving that fact through adoption. Check the existing failed-resume case combined
with an interrupted retry and an empty successful load.

Suggested bucket: other. The missing explanation affects an unusual retry path. No loss of the agent’s stored
conversation is established.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
