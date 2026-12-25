# Renaming a session with a long title fails after approval and wrongly says the title changed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

To rename a session, an agent has to give its current title. The table it reads shortens long titles, so a title copied
from it never matches. The user is asked to approve the rename and clicks Allow. Only then does it fail, saying that the
title has changed and to list the sessions again. Listing again shows the same shortened title, so another try costs
another approval and fails the same way.

## Details

`crates/farhelm/src/render.rs` clamps every table cell except the ID and the last column to `MAX_CELL_WIDTH` (48) and
marks the cut with `…`. The rename arm in `crates/farhelm-helm/src/agent_requests.rs:566-615` asks for approval before
anything compares titles. The supervisor then compares with the full title and answers "session … has changed title
since discovery; list sessions again before retrying" (`crates/farhelm-supervisor/src/service/core.rs:15388-15402`).

An attentive reader can see the `…`. The manual recommends `--json` only for exact IDs and completeness, and after a
mismatch it also says to list again (`crates/farhelm/src/agent_instructions.rs`, "After an expected-title mismatch").
Nothing says that exact titles come from `farhelm agent sessions --json`.

Fix: say that in the refusal and in the manual, and compare the title before showing the card, so that a request which
cannot succeed never asks the user. The late check in the supervisor has to stay, since it guards against a concurrent
rename.

Suggested bucket: `other`, because there is a way out, although the message points away from it.

Confidence: confirmed from source.

Possible cover: R-GAA80 (`crates/farhelm/src/agent/CONTRACT.md`) caps the cells and R-99JCN
(`CONTRACT/agent-cli-core.md`) requires the observed title. Neither looks at the two together.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
