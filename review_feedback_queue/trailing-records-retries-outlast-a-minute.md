# The records tool can retry for many minutes instead of about one

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

When the records service hangs instead of answering quickly with an error, a records command keeps trying for many
minutes before it fails. The maintainer hears about a real outage late, and that slot's other records commands wait
behind it.

## Details

Bucket: `other`. Maintainer tooling only.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `labels-and-tooling/f2` (findings log line 14); location:
`xtask/src/records/backup.rs:216`. Source and contract analysis only.

Commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321 (#6018).

Details: xtask/src/records/retry.rs:8-10 promises 'about a minute in all, so a real outage still fails the command', and
.agents/agent-records.md:92 repeats it. Only the waits are bounded: 61 s in retry.rs:15-22, at most about 91 s with
jitter (retry.rs:69-76). The attempts are not counted. (1) Minting: each attempt has a 60 s timeout (backup.rs:203) and
every ureq error is transient (backup.rs:218-221, Err(_) => true), a timeout included, so an API that hangs costs 7 x 60
s plus the waits, 8 to 8.5 minutes. Permanent errors such as a bad certificate or malformed URL are retried too. (2)
Git: git.rs says the service can stay silent for a minute or more before its first byte (the http.lowSpeedTime comment),
so a 5xx that arrives after such a silence is repeated 7 times; a connection attempt that times out is also in the
retried list (retry.rs, 'Failed to connect' and 'Connection timed out'). (3) A push runs sync before each attempt with a
fresh Retries (clone.rs:256 and 455-461), so the budgets add up. path and push hold the slot's lock throughout
(clone.rs:47-48). The commit itself excluded 'Operation too slow' because repeating it would hold the lock for half an
hour (retry.rs:86-87); these cases are the same concern at a smaller size. Verify: read the loop bounds; no run is
needed. Fix: give Retries an overall deadline and stop retrying once it has passed, and do not retry a mint that used
its whole timeout.

Suggested bucket: other. Maintainer tooling; the command still ends and nothing is lost. Confidence: confirmed for the
mint arithmetic from source; likely for git, where the unverified premise is how long a real outage takes to fail each
attempt.

possible_cover: none known.

proposed_drop: none
