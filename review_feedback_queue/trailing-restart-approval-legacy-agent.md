# Restart approvals omit the stored agent for resumable legacy sessions

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When an agent asks to restart an older session, the approval can show the resume command without identifying the known
agent that will run.

## Details

Review report approvals-1/l4 on 50e718c204c38f39d604d4fa567c331858444c97

R-PQBQ7 now requires agent product names on Restart cards. Compare
crates/farhelm-proto/src/session_launch.rs:116-124,353-366 (migration preserves agent_kind even without a selection) and
crates/farhelm-helm/src/agent_requests.rs:3397-3402,3466-3471 (the stored launch reaches Restart).
crates/gui/farhelm-gui/src/approvals/model.rs:921-924,1249-1299 names structured and declared agents, but the legacy
branch drops the known kind. Verify by following a migrated Claude session with a usable stored resume command under
R-TXQH8. Display the product name for known stored integrations via the shared mapping, keeping genuinely unknown cases
distinct. Pin the agent row on such a Restart card. The omission predates the commit but leaves its expanded promise
incomplete.

Suggested bucket: other, limited to legacy sessions and the command is still disclosed.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
