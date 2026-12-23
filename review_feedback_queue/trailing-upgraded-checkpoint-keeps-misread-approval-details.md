# After an upgrade, a carried-over agent can still be approved on details the old build misread

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

Agents keep running while Farhelm is updated. A permission question already waiting then, or one asked later about a
tool call already running, can still show the wrong edit or an older command, and the user can approve it, although the
update was meant to stop that.

## Details

Bucket: `other`. The consequence, approving something other than what is shown, would be `highest`. It needs an agent
that sends malformed tool data, which nobody has shown an installed agent do; evidence of that would move it.
`FILTER.md`'s upgrade filter was not applied, because it excludes a security consequence. The plan
`acp-gap-stale-tool-actions.md` moves the checkpoint to format 7 but does not distrust details saved by older formats,
as far as its text says.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `supervisor-direct-agents/f5` (findings log line 24); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:1514`. Source and contract analysis only.

Commit: 4533e73ddc1be045d9476b0f50cd110ac4729bd1 and d2c39c26ef2256a45abbeb91107ea91f529f8403 (the fixes; neither
handles state saved before them).

Details (source reading only, nothing executed): the driver's checkpoint keeps each running call's action
(CallRef.action) and each pending request's details (PermissionWait.details). The older build read a diff with an
unreadable text as an empty or new file, and dropped a whole tool-call message with one unreadable field, keeping the
call's previous action. Both results are saved as ordinary known details. restore (acp.rs:1347-1625) checks only their
size and encoding, and checkpoint.rs still writes and reads format 6 (115), so state from before the fixes cannot be
told apart and is shown as exact. R-2G0T3 (direct_agent/CONTRACT.md:905): 'If an older checkpoint cannot establish the
action, withhold approval and explain why.' Verify: compare the two diffs with restore. Fix: write a new format number,
and on reading an older one drop the kept actions of running calls and treat pending requests as having no known
details, as for formats 1 and 2.

Suggested bucket: other. It needs an agent that sent malformed data, a call or question open across the update, and it
ends with that call. Confidence: likely; confirmed that nothing distinguishes the older state, unverified that the
installed agent ever sends such data.

possible_cover: R-AE47K lists its accepted gaps; this is not one of them.

proposed_drop: none.
