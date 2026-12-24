# A checkout folder on a hung network disk keeps a restarted host completely offline

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Suppose a host has a prepared spare checkout, or an unfinished trash removal, on a network disk that has stopped
answering. If Farhelm restarts on that host, its startup cleanup waits for the disk before it accepts any connection.
The whole host stays unreachable, including sessions that have nothing to do with that disk.

## Details

Bucket: `high`. The whole host, including sessions unrelated to the disk, can't be reached until the mount answers. That
is severe but rare, and no data is lost. The reviewer suggested other. If R-DCCV6 is read as covering network mounts,
there is nothing to fix.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-DCCV6 may cover all of this. Its detail says 'Do not add complexity to recover from or
bound those problems solely to keep the affected host making progress; the outcomes are accepted, not defects', and
R-C77XD puts waits caused by a hung filesystem under it. The doubt is scope: R-DCCV6's summary speaks of a host's 'local
filesystem', while R-QQNRA (CONTRACT/checkouts.md) names NFS among the supported filesystems for managed checkouts.
Triage should decide whether a network mount is inside the acceptance. (CONTRACT/global.md R-DCCV6;
CONTRACT/host-operation-waits.md R-C77XD)

Location: `crates/farhelm-supervisor/src/service/core.rs:8906`

`serve()` awaits two pieces of cleanup before its accept loop (`core.rs:8965`):

- `repo_cache::sweep` (`core.rs:8906-8921`). For each cached repository it calls `spare_checkouts::sweep`
  (`crates/farhelm-supervisor/src/repo_cache.rs:246-254`), which opens the checkout root of every location in that
  repository's spare record by path (`crates/farhelm-supervisor/src/spare_checkouts.rs:496-500`).
- `trash_remover::recover` (`core.rs:8943`), which goes through `checkout_trash::resume_retirements` and opens the
  recorded checkout root of each accepted removal (`verified_root_dir`,
  `crates/farhelm-supervisor/src/checkout_trash.rs:212`).

Both run on blocking threads, but `serve()` waits for them and neither has a deadline. An open on a hard-mounted network
path whose server is gone does not return, so the accept loop is never reached. The socket is already bound by then, so
a client connects and gets no hello.

R-XDD1K (`crates/farhelm-supervisor/CONTRACT.md`) says that the supervisor 'runs startup sweeps (the launch directory,
the repository cache, attachment reconciliation) before it accepts'. It gives the order and requires the sweeps to
survive a kill. It doesn't discuss a sweep that never finishes.

How to verify: follow the two awaits to the opens above. A test could block one root open and check whether a client
gets a hello.

Fix, if one is wanted: run the root opens under a bound, or run this cleanup after accepting, with the use of spare
checkouts held back until it has settled. The short rename recovery is deliberately done before new session paths are
accepted (comment at `core.rs:8941-8942`), so moving it needs the same kind of fence. If the behavior is accepted
instead, R-DCCV6 should say that it includes network mounts used for checkouts.

Confidence: likely, from source only. Whether an earlier startup step already blocks on the same disk was not traced.

Possible cover: R-DCCV6 and R-C77XD. R-DCCV6's detail also sets the boundary: 'requests involving the affected host may
fail or remain pending, but the helm must otherwise continue to function.' Only the affected host is stuck here, which
argues for the acceptance. Against it, R-DCCV6's summary is about a host's 'local filesystem', and R-QQNRA says
'Ordinary reboots and remounts on supported filesystems such as btrfs, NFS and overlayfs remain supported for managed
checkouts'.
