# One failed status check discards a finished or nearly finished recipe build

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A recipe build can take many minutes. If one status check to Tensorlake hits a brief network drop or server error near
the end, the build is reported failed, the build machine and its snapshot are deleted, and the user must pay for and
wait through the whole build again.

## Details

Bucket: `high`. One dropped request among hundreds throws away a long, billed build. The previous snapshot is kept, so
nothing the user owns is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-ZT96Z says that a failed build deletes its builder and snapshots, not that a failed read
is a failed build. R-1T7K3 ('never retried') describes single requests, and R-B0VDK says only that these phases are
polled for a bounded time.

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1176`.

`take_snapshot` polls `get_snapshot` every 2 seconds for up to 30 minutes and maps every error to a failed step
(`build.rs:1173-1178`). `wait_running` does the same for up to 15 minutes (`build.rs:1060-1064`). So do both loops in
`prepare_steps` (Starting and Snapshotting, `build.rs:1833` and 1888). The client never retries (`http.rs`
`client_builder`, R-1T7K3), so Transport and Status 5xx or 429 errors arrive here directly. run() then sweeps the
builder, which also deletes the new snapshot because no recipe records it (`build.rs:650-724`). For a host's Add, the
failure also ends setup.

Nothing is ambiguous about a failed read: the snapshot ID is known, the poll is idempotent, and each loop already has a
deadline. connect() shows the intended pattern by retrying Unreachable within its window (`build.rs:1100-1122`).

Verify by reading the four loops; no rule in the tensorlake INTERNALS accepts it. R-B0VDK says only that these phases
are polled for a bounded time and that Failed or Terminated fails them.

Fix: on Transport or Status errors keep polling until the existing deadline and report the last error if it passes; fail
at once only on Auth, NotFound and Refused.

Confidence: confirmed from source.

The same pattern exists in two other waits, each recorded separately: the start wait for a new sandbox in
`crates/farhelm-helm/src/tensorlake/hosts.rs` (`create_recorded`), after which a session launch deletes its new sandbox,
and the Suspend and Resume wait in `crates/farhelm-helm/src/tensorlake/lifecycle.rs` (transition). One rule for which
errors end a wait would fix all three.

Possible cover: R-ZT96Z says that a failed build deletes its builder and snapshots, not that a failed read is a failed
build. R-1T7K3 ('never retried') describes single requests, and R-B0VDK says only that these phases are polled for a
bounded time.
