# An automatic update can start on a host while its Uninstall question is open

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After Farhelm itself was updated, several hosts are behind and are updated one after the other. The user opens Uninstall
on a host that is still waiting for its turn and reads the list of steps. Meanwhile the host's turn comes, and its
update starts. The question does not change. When the user confirms, they are refused, have to wait for an update they
did not want, and start again.

## Details

Planning an uninstall does not hold the host. The scan for automatic updates looks only at hosts that are busy and at a
hold of 30 seconds after a shared sign-in (`crates/farhelm-helm/src/provisioning/automatic.rs:206-219`, 298-311;
`crates/farhelm-helm/src/provisioning/service.rs:123-142`). That hold exists only when the uninstall shared a sign-in
with an automatic update. `start_uninstall` then fails to claim the host
(`crates/farhelm-helm/src/provisioning/service.rs:2755-2769`).

Fix: treat an uninstall plan that has not been confirmed yet as a reason to put off automatic updates of that host,
until the question is cancelled or for a few minutes.

Bucket: `other`. The uninstall can be repeated and nothing is lost. An update has to fall due at just that time.

Confidence: confirmed from source. Main has changed nearby uninstall texts since then, not this one, as of `f3cacd97a`.

Possible cover: R-NNKM3 and R-RTNHX specify the 30 seconds after a shared sign-in, without a reason. Neither mentions an
open question without one. The plan `host-updates-land-safely` puts off updates after an uninstall that failed, not
during the question.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
