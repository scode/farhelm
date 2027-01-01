# Two Replace success tests send unresolved /tmp paths on macOS and hit the folder refusal

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

Two tests fail before checking removal on machines where /tmp is an alias, including standard macOS installations.

## Details

1d8675a35 added the adopted host test. 225ab3100 added the canonical path requirement and copied-launch test.
crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs:1941,1975,2030 pass row.cwd and entry.info.cwd
unchanged through line 1547. session_for_stop at 2064-2084 supplies StateDir.path(), from core.rs:20701-20710 and
crates/farhelm-teststate/src/lib.rs:64,669-672,695-711 under /tmp. Locked tempfile 3.27.0 src/util.rs:29-37,67 preserves
absolute bases. core.rs:10976-10998,11135-11139,11251-11286,13563-13570 keeps the spelling separate from the canonical
path. On macOS /tmp resolves to /private/tmp (crates/farhelm-supervisor/src/hosts/process.rs:893). The matching launch
fails core.rs:10833-10839 before SessionCreated. No Linux gate at core.rs:19370 or on these tests. Use the saved
canonical path for both requests as the helm does. Check both success calls against the path comparison.

Suggested bucket: other, test portability only. Confidence: confirmed by source for symlinked /tmp. No runtime
observation.

Possible cover: none

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review relay/l10.
