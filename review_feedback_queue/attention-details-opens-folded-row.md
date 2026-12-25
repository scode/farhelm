# Details on a host that needs attention opens a row that explains nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A server was reinstalled, so the sidebar says that it needs attention: "Identity mismatch". The user presses Details.
Hosts opens with that row in view, and the row says "Identity mismatch" and nothing more. What it means and what to do
about it appear only after turning on a separate switch that unfolds every host. For undelivered credentials or failed
tunnels the row says just "Connected", so the problem seems to have gone.

## Details

`HostsPanel::reveal` (`crates/gui/farhelm-gui/src/hosts.rs:378-382`) remembers a target only through `failure_target`,
which returns one only when the host has a connection failure or needs a sign-in
(`crates/gui/farhelm-gui/src/hosts.rs:1194-1202`). `disclosed` (`crates/gui/farhelm-gui/src/hosts.rs:477-490`) does not
look at the revealed host. It opens the row for the Details switch, a run, a refusal, or a host owned by another
Farhelm. The explanations and remedies, such as the one for a changed identity
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:713-716`), are drawn only in an open row.

A failed setup or Update does open its row, and a host that failed to connect shows its last error, so those cases are
fine.

Verify with a host in the identity mismatch state: press Details with the switch off. Fix: let the reveal open the
target row's own details for that visit, whatever the problem is, without changing the switch.

Bucket: `high`. Every problem of this kind takes this route, and the only offered action does not do what its label
says.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-QSNZS, R-NBDPZ (`CONTRACT/hosts-ui.md`) and R-72Z0W (`CONTRACT/hosts-connection.md`) specify that only
the last connection failure comes into view and that the switch shows the remedies. None accepts the missing
explanation.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
