# A container host that needs a sign-in shows a failed Podman check

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host asks for a password or a second factor. Hosts shows that it needs a sign-in. Settings, Containers and the
launcher's container choice show that the Podman check failed with an SSH error. A user who looks only there tries to
repair SSH. After they sign in, the old error stays until a later check or Refresh.

## Details

Bucket: `other`. The right message is on another page of the app.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`view_for` and `ordinary_identity_refusal` (`crates/farhelm-helm/src/environment/podman_probe.rs:1022-1066`, 1514) look
at the host's ordinary connection state and have nothing for `HostState::SignInNeeded`
(`crates/farhelm-helm/src/manager.rs:445`). The check runs SSH in a mode that cannot ask questions, so it must fail. A
completed sign-in does not start a new check.

Fix: when the host waits for a sign-in, say 'Sign in to this host first' with the same button as Hosts, and check again
when the sign-in is done.

Confidence: confirmed from source, and unchanged on the main branch checked while recording. SSH's exact error text was
not observed.

Possible cover: R-K0SBY describes the sign-in in Hosts. R-CWJ7Q asks these pages to show why a host cannot be used,
which supports the finding.
