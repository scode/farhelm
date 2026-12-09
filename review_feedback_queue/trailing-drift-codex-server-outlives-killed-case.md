# Maintainer tooling: the drift runner's private Codex server can outlive a killed case

Reviewed commit: 45b365c2af45f683acdf90dea30a3d7034bd5478

## TLDR

Maintainer tooling only. When the drift runner's per-case limit or a Ctrl-C kills the Codex base case, the private Codex
background server the case started keeps running for up to as long as the case had already been running before it
started the server, typically minutes. The comment on the limit says the server cannot outlive the case.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### The private Codex shared server's 720-second scope limit is counted from the server's own start, not the case's, so it can outlive a killed case.

Reviewer record `c01/f1` (finding); location: crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:186.

Reviewed commit: 45b365c2af45f683acdf90dea30a3d7034bd5478

base.rs:180-186 (DAEMON_SCOPE_MAX) says teardown does not run when the runner's per-case limit (720 s;
scripts/run-harness-drift.py:133 passes `--timeout 720` to the recorder for the whole test invocation) or a Ctrl-C ends
the test process, that the server has setsid()ed so nothing else would stop it, and "The whole case cannot outlive that
limit, so neither may the server." The property is RuntimeMaxSec=720 on the transient scope created in
with_private_codex_daemon (base.rs:571-590), and systemd counts RuntimeMaxSec from the unit's own activation. That scope
is created only inside command_tree_probe, which execute() (base.rs:23-30) runs after base_session() has finished Start,
Stop, Restart and their real turns in another supervisor. If base_session took T seconds, a case killed at the 720 s
budget leaves the server alive up to T more seconds. The recorder reaps only the test's process group, which the
setsid()ed server has left. Consequence: a bounded stray process and its private CODEX_HOME tempdir (the server runs
from a CLI copy inside it), no data loss. Fix: pass the remaining case budget (720 minus time elapsed since the case
started) as RuntimeMaxSec, or state the bound honestly in the comment and in docs/harness-drift-tests.md.

Reviewer's suggested bucket: other (test tooling; bounded leftover process after an abnormal end, plus a false comment).

Confidence: confirmed from source (ordering in execute(), scope created in with_private_codex_daemon); RuntimeMaxSec
semantics are systemd's documented behavior, not observed here.

proposed_drop: none

possible_cover: none
