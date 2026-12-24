# During Delete all on several hosts, the Trash button's help names only one of them

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While 'Delete all' runs on several hosts at once, the Trash button's help says space is being freed on only one of them.

## Details

Bucket: `other`. Incomplete status text while requests are pending.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/trash.rs:428`.

`snapshot` keeps a single `deleting: Option<i64>` and overwrites it for every host whose trash key is in flight
(`trash.rs:421-429`), so the last one in registry order wins. `HostSnapshot::freeing` and `Snapshot::freeing`/`help`
(`trash/listing.rs`) name a host only if it is that one or already reports `removing`. `delete_batches` starts one
request per host together (`trash.rs:594-596`), so until each host answers (up to the helm's 20-second host wait) the
others are missing from 'Emptying the trash: freeing space on ...'. `shows_host_section` (`trash/dialog.rs:780`) uses
the same single value. R-E07VN: the 'tooltip names the hosts freeing space'. The Snapshot doc ('The registered host that
delete runs on') assumes one delete, which bulk deletes break. Fix: keep a set of hosts with a delete in flight. Verify:
read the lines named; a two-host Delete all with both replies held shows it.

Confidence: confirmed from source.
