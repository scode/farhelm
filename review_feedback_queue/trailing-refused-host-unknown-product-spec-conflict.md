# The product spec still promises a known-exited session keeps its status

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

The product promise says a session known to have exited stays shown as exited. A session with a directly integrated
agent whose host Farhelm has given up reading now loses its Exited (or Interrupted) status and shows no status at all,
indefinitely. The product spec never says so, so a later change could restore the old, less safe display and be right by
the governing text.

## Details

Bucket: `other`. A spec contradiction; the code's behavior looks right. Correction to the record: `R-4MQ7F` is in
`CONTRACT/agent-integration.md`.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `direct-listing/f1`

The product spec still promises that known-exited sessions keep their status and that the last known status survives a
supervisor's unknown; the new permanent Unknown for a refused agent host contradicts both

Location: `CONTRACT/durability-and-upgrades.md:251` (findings log line 9).

Commit: 15e39490ff5a94e83a78c657eb1346689e91a40a.

Details: crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:692 (R-N0Z5E) and
crates/farhelm-supervisor/src/service/status/CONTRACT.md:162 (R-BDDCN) put a permanent refusal above a durably recorded
Exited or Interrupted, and crates/farhelm-helm/src/session_list/CONTRACT.md:375 (R-PR742) lets it replace a cached
status. The code agrees (crates/farhelm-supervisor/src/service/status.rs:322-328). The commit changed no file under
CONTRACT/. These product rules were left without an exception: (1) CONTRACT/durability-and-upgrades.md:251 R-CZ0W6
'Sessions already known exited (including user-stopped ones) keep their status.' (2) CONTRACT/session-status-row.md
R-4MQ7F 'After a supervisor restart the helm keeps the last known status, if it has one, while the supervisor reports
unknown (R-PR742)', which is now true only of a provisional unknown, although it cites the rule that was changed. (3)
R-NDD3T (same file, 419) and R-A2A3P (478) explain a missing status only as 'nothing has classified yet' until new
evidence, while here the lack of a status is the final answer. (4) R-2FVZK (463) describes a direct agent's status after
a restart only as restored from its checkpoint. The code's behavior looks like the right one: Unknown makes Delete ask
before ending an agent that may run. The fix is in the text: add the exception to R-CZ0W6 and R-4MQ7F and describe the
lasting no-status case in R-NDD3T or R-A2A3P. Verify by reading the named rules together; this is a source conclusion,
nothing was run.

Suggested bucket: other. A spec contradiction with no wrong action by the code. Confidence: confirmed.

possible_cover: R-N0Z5E, R-BDDCN and R-PR742 state the behavior at module level, but none of them says it overrides the
product rules above.

proposed_drop: none.
