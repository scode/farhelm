# An interrupted credential delivery leaves a hidden copy of the token that withdrawal does not remove

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If delivering an API key or GitHub token to a host is cut off partway, a hidden temporary copy can stay there.
Withdrawing the credential later removes only the real file, and Farhelm shows the removal as clean. New agents are not
given the copied token, but any agent or program running there as the same user can read it.

## Details

Bucket: `highest`. A credential the user withdrew stays readable on the host. Uncertain: the copy is private to the
account and Farhelm never uses it, which would justify other, but the agents run as that account, so the higher bucket
is used.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-credentials-2/f4`, `common-teststate-1/f2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-7NVTN (INTERNALS.md) leaves crash leftovers uncovered by default and wants approval for
a new start-up sweep; the fix here is a sweep during the removal, and one route needs only a dropped connection. R-CH45P
accepts files 'removed by the next attempt at the same operation', which a removal does not do. R-S8F1D accepts
delivered files staying on hosts no helm reaches, not on a host the helm still reconciles. R-JSRGA foresees interrupted
uploads being private, not their staying after a withdrawal.

Location: `crates/farhelm-helm/src/provisioning/credential_delivery.rs:1983`.

`sync_file` uploads to `.github-token.farhelm-tmp-<uuid>` or `.agent-credentials.farhelm-tmp-<uuid>` beside the real
file (`credential_delivery.rs:1973-1982`; prefixes at 216 and 222). A failed install tries to remove its temporary
(`cleanup_temporary_failure`, `crates/farhelm-helm/src/provisioning/backend.rs:1756`), but that needs the same
connection, and a pass dropped at its deadline or with its last lease runs no cleanup at all. The only later sweep,
`cleanup_orphaned_temporaries`, has two callers: `install_source` (`backend.rs:1450`) and `upload_source` (1642). A
withdrawal takes the other branch of `sync_file` and calls `remove_owned_file` for the final path only
(`credential_delivery.rs:1983-1988`; `backend.rs:1407`). The supervisor does not sweep it either: its state-directory
sweep takes only names starting with .running-version.tmp- (`crates/farhelm-supervisor/src/service/core.rs`,
`sweep_running_version_temp_files`). So the copy stays until another credential is installed in the same slot, or the
environment is deleted.

Tests: `remote_upload_sweeps_orphaned_temporary_before_creating_nonce` covers the sweep before an upload of the program.
No delivery test covers a leftover token file on removal.

Verify: list the callers of `cleanup_orphaned_temporaries`. Fix: sweep the slot's temporaries on removal too.

On an ordinary SSH host the supervisor stages the same two files as `.agent-credentials.tmp-<uuid>` and
`.github-token.tmp-<uuid>` in its state directory. Nothing sweeps those either, and its removal also deletes only the
final path (`crates/farhelm-supervisor/src/service/credential_files.rs`, apply). Only a crash or forced kill between
creating and renaming the file leaves one: a returned error removes it, and an orderly stop waits for the write
(`service/core.rs`, `on_owned_runtime`).

Confidence: confirmed from source that a removal does not sweep; likely that an interrupted upload leaves the file, the
unverified premise being that the remote shell does not remove it when its connection ends (`upload_script` has no trap
that does).

More on the ordinary SSH host route (trigger: the supervisor is killed or loses power during the write). apply() in
`crates/farhelm-supervisor/src/service/credential_files.rs:277-279` installs with `write_durable_sync`, which stages the
full content beside the destination (`crates/farhelm-common/src/files.rs:287`), then fsyncs and renames. The module docs
(`files.rs:149-169`) say that a hard crash leaves the staged file to a backstop sweep whose pattern 'covers every tier',
but no sweep covers these files. The only sweep of the state directory's root matches `.running-version.tmp-` alone
(`crates/farhelm-supervisor/src/service/core.rs:4545-4575`, called at :8899), and its docs omit the credential files
from the root's other entries. The removal branch (`credential_files.rs:280-286`) unlinks only the final path, and a
later install does not sweep either, so on these hosts nothing ever removes the copy.

More on the environment host route. A push runs inside a select on the lease and a `timeout_at` deadline
(`credential_delivery.rs:1475-1480`, 1601-1607), so losing the lease or passing the deadline drops the install future
(R-B4ZQZ). Upload and rename are separate remote commands (`backend.rs:1551`, 1577-1592), and the cleanup after them
(1613-1616) is then never reached.

What it affects: R-4FXJF (`crates/farhelm-supervisor/src/service/CONTRACT.md`) says 'A removal fsyncs the directory, so
a crash cannot bring back a credential the helm has recorded as withdrawn'; R-5XH5Y and R-EAJ19 describe removal of the
file. None mentions a staged copy. The copy is exposed to the account, which includes the agents running there, and to
backups. The test `a_delivery_installs_and_replaces_the_exact_private_file` checks for leftovers only after a successful
write, and the root sweep's test (`core.rs:19406`) plants only a `.running-version` orphan.

The fix for both routes is a sweep of the slot's temporaries during the removal (and, on the supervisor, during an
install).

Possible cover: R-7NVTN (`INTERNALS.md`) leaves crash leftovers uncovered by default and wants approval for a new
start-up sweep; the fix here is a sweep during the removal, and one route needs only a dropped connection. R-CH45P
accepts files 'removed by the next attempt at the same operation', which a removal does not do. R-S8F1D accepts
delivered files staying on hosts no helm reaches, not on a host the helm still reconciles. R-JSRGA foresees interrupted
uploads being private, not their staying after a withdrawal.
