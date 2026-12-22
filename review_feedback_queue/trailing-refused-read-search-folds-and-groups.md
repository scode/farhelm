# Refused Read/Search calls reported as Completed still fold and join exploration groups

Reviewed commit: 9f978bbfb55c8e6f4f5c937f76f86ba6015912e6

## TLDR

If the user rejects a permission request for a `Read` or `Search` tool call and the ACP agent still reports that call as
`completed`, the direct-agent transcript folds the refused call shut and collapses it into a `2 reads` /
`N reads, M searches` exploration group with adjacent successful reads instead of keeping it ungrouped and distinct.

## Details

Bucket: `other` (transcript display and grouping accuracy only; the permission rejection was already transmitted to the
agent and its separate `asked: ... → <Reject>` line remains visible in the transcript).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only.

### `Transcript::member` and non-`Execute` `default_open` ignore `self.refused`

Reviewer record `direct-agent-folding-and-header/f1` (finding, log line 14); location:
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1242-1250,1790-1799` (commit
`9f978bbfb55c8e6f4f5c937f76f86ba6015912e6`, still present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and
`649b5362b83a683d669e47dc7d139a506cf09eed`).

- Reviewed commit: `9f978bbfb55c8e6f4f5c937f76f86ba6015912e6` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:444-465`) states the refusal rule in
  its command paragraph without addressing refused reads/searches, while `R-P2FZ3` (`CONTRACT/direct-agents.md`) states
  "Only consecutive successful reads and searches within one turn group together." Neither rule explicitly accepts
  folding or grouping a refused read or search.
- Caveats: Source and contract analysis only; not executed in tests.

Commit `9f978bbfb55c8e6f4f5c937f76f86ba6015912e6` added `Transcript::refused` because ACP does not guarantee which
outcome a tool call ends with after the user rejects its permission request (`transcript.rs:1039-1051`). In
`Transcript::add` (`PermissionResolved`, `transcript.rs:820-845`), rejecting any permission request inserts its
`tool_call` ID into `self.refused` regardless of `ToolKind` and calls `self.refuse(id)` (which runs
`drawer_runs`/`refold`/`inherit_groups`). However, both downstream consumers ignore `self.refused` for non-`Execute`
calls:

1. `Transcript::member` (`transcript.rs:1242-1250`) checks only:
   ```rust
   (matches!(call.kind, ToolKind::Read | ToolKind::Search)
       && call.outcome == Some(ToolOutcome::Completed)
       && self.tool_folds.get(&call.id) != Some(&true))
   .then_some(call)
   ```
   without checking `!self.refused.contains(&call.id)`.
2. `default_open` (`transcript.rs:1790-1799`) applies `refused` only to `ToolKind::Execute` and unconditionally returns
   `false` for `ToolKind::Read | ToolKind::Search | ToolKind::Fetch | ToolKind::Think` when
   `outcome == Some(ToolOutcome::Completed)`.

When a turn has a completed read `r1`, followed by `ToolCallStarted(r2, Read, ...)`,
`PermissionRequested(req, tool_call: Some("r2"))`, user rejection `PermissionResolved(req, Selected(RejectOnce))` (which
appends `Item::Permission` after `r2`, leaving `r1` and `r2` adjacent in `self.items`), and
`ToolCallFinished(r2, Completed, ...)`, `member(0)` and `member(1)` both return `Some`, collapsing `r1` and the refused
`r2` into a folded `2 reads` group. Even when the group is opened, `r2` starts folded with an empty stat (`tool_stat`
returns `""` for completed non-`Execute` calls at `transcript.rs:1834-1840`), visually indistinguishable from a read
that succeeded.

How to verify: Replay the sequence `r1 (Completed)` → `r2 (Read started)` → `PermissionRequested(r2)` →
`PermissionResolved(RejectOnce)` → `r2 (Completed)` in `direct_agent/transcript.rs` tests and check whether `r1` and
`r2` collapse into a `2 reads` group.

Fix: Exclude refused calls from exploration groups in `Transcript::member` (`&& !self.refused.contains(&call.id)`), and
settle in `R-F20D9` whether refused `Read`/`Search`/`Fetch`/`Think` calls reported as `Completed` should also remain
open by default in `default_open` (which `self.refuse` already prepares via `drawer_runs`/`refold`).

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `direct-agent-folding-and-header/f1` (finding), group `direct-agent-folding-and-header`, findings log line 14
