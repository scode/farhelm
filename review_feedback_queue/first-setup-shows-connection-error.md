# A healthy first setup shows a connection error above its steps

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user adds their first SSH host and confirms. The row opens and shows the steps moving along, but above them it reads
something like 'Attempt 3: waiting for the next connection attempt... (last error: ... Farhelm could not be found at
...)'. That is exactly what setup is about to fix, but it reads as a failure. The user may cancel, edit the address or
start looking for a problem. The line disappears once setup finishes.

## Details

Confirming registers the host and starts its connection task before the run begins
(`crates/farhelm-helm/src/provisioning/service.rs:1592-1622`). The failed attempts are published with their error, and
after about a minute as plain 'Unreachable'. The words for a missing or stopped Farhelm are at
`crates/farhelm-helm/src/manager.rs:7670-7678`.

An open row draws `phase::detail_lines` before the run section without checking for a run
(`crates/gui/farhelm-gui/src/hosts.rs:985-990`), and a running setup opens its row by itself. The progress card draws
the same line (`crates/gui/farhelm-gui/src/hosts/progress/card.rs`, about 291).

Verify: draw a host in the connecting state with a last error and a running setup. Fix: while a setup, or an update that
restarts the supervisor, is running, leave the connection error out until the connect step runs, or say 'Not connected
yet. Setup connects in its last step.'

Suggested bucket: `high`, because it meets every first SSH setup at the moment the user is judging whether Farhelm
works.

Confidence: Confirmed from source that the host is dialed before the install and that the row draws the result. The
exact words depend on the remote shell's exit status and were not observed.

Possible cover: R-CM77P puts connection details on the card 'while the host is not connected' and gives no reason for
doing so during a first setup. It does not cover the row.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
