# Replace manual promises the same folder even when an older session’s alias has moved

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

An agent is told that starting over keeps the old working folder and checkout. For a session without a saved resolved
path, the new agent can start elsewhere.

## Details

Compare the unconditional manual text with CONTRACT/launcher-flow.md:189-193 (R-FEC0R) and spec-lore/HISTORY.md:38-40.
crates/farhelm-helm/src/agent_requests.rs:3431-3455 rejects a changed destination only with a recorded path. Its test at
10285-10344 expressly admits the changed folder without one. The card qualifies checkout reuse at
crates/gui/farhelm-gui/src/approvals/model.rs:790-799 but may be waived. Explain that the current resolved folder is
used for older sessions lacking that record and checkout continuity then cannot be guaranteed. Qualify the same promise
in CONTRACT/agent-cli-launch.md:96-99 and CONTRACT/agent-cli-core.md:87-88.

Suggested bucket: other. Inaccurate instructions about placement, no demonstrated loss of work. Confidence: confirmed by
source for unrecorded paths, no assumption that every old session owns a managed checkout.

Possible cover: R-FEC0R intentionally permits this resolution but does not promise the old directory.

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review request/l6.
