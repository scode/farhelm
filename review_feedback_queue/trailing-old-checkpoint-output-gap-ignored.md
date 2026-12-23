# After an update, lost output recorded by an older build doesn't withhold approvals

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

If an older Farhelm lost some of the agent's output and is then updated, the new version applies its stricter approval
rule only when the turn that lost output is still open. Otherwise a permission request can still show outdated or
partial details with Allow available.

## Details

Bucket: `highest`. An approval can be offered on outdated or partial details of a command. The item it descends from,
`trailing-acp-gap-keeps-stale-tool-actions.md`, was `highest`. What would move it down: it takes a host started by an
older build that lost output, then an update, then a request that leaves out the details, which no capture shows an
agent sending. The half about an idle session also needs a tool call running between turns, which is not shown; the half
about a superseded turn does not, since that turn's calls run on (`R-7SXR6`). `R-AE47K` may cover it ("Accepted gap:
they record no other loss"). An independent check disagreed: the build before format 7 wrote an `OutputGap` into the
transcript the checkpoint saves, idle sessions included, so the stated reason does not hold. Triage can use that record
on adoption or correct the rule's reason. The transcript is trimmed and is not a complete record. The doc comment on
`an_older_certain_turn_keeps_its_tool_calls` (`direct_agent/checkpoint/tests.rs`, about line 3020) repeats the same
premise.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `acp-approvals/f6`

After an update, a session that lost output while idle or in a superseded turn starts without the approval guard
(spec-accepted; proposed drop)

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:5236` (findings log line 8).

Commit: c6388d65a3a96725673a71877079cba7e7a7b4a9.

Details: on_restored (acp.rs, about 5236) calls lose_tool_state only when the open turn is uncertain. For formats 3-6, a
gap in an idle session sets no uncertain flag, and a superseding prompt replaces the uncertain turn with a certain one
while its calls keep running with their kept actions. Such a state restores with tool_state_lost None and stale actions
intact, so on_request holds requests against them. The driver state has no other record, but the checkpoint's transcript
can hold an OutputGap event, which was not considered as evidence.

Verify: format 6 mid-turn golden with a certain turn after a gap: the call keeps its action and an unseen-call request
is held (an_older_certain_turn_keeps_its_tool_calls shows the second half).

Suggested bucket: highest by consequence; the window is one adoption of a host started by an older build. Confidence:
confirmed from source.

possible_cover: R-AE47K.

proposed_drop: spec-accepted in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md, R-AE47K: 'Adopting formats 1–6
starts with `tool_state_lost` absent, unless the open turn is marked uncertain, which counts as an output gap and
withholds approval of the requests waiting there (R-2G0T3). Accepted gap: they record no other loss.' The stated reason
is that the older formats hold no other record of a loss; the transcript's OutputGap is the one thing that could qualify
it.
