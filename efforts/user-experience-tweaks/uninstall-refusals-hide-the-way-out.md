# Uninstall refusals for a host that is not connected name no remedy that works

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote Mac has restarted, so Farhelm's service there is not running. The user picks Uninstall. Farhelm signs in, sees
its own service file, and answers that it can't uninstall while the host isn't connected and to choose Uninstall again
once it is. The host will not connect by itself. Update would start the service, but nothing says so. For a machine that
is gone, the user sees only an SSH error, and nothing mentions Remove.

## Details

`not_connected` (`crates/farhelm-helm/src/provisioning/uninstall_refusal.rs:142-146`) is one sentence for every case.
`uninstall_plan` returns it when the host answered over SSH, no supervisor did and the service file is still there
(`crates/farhelm-helm/src/provisioning/service.rs:2652-2653`). It returns the same sentence for every error of the probe
or the inspection, dropping the error (2570, 2588). The same happens after a setup that failed once it had written the
service file, where running the setup again is the way on.

On a dead machine the sign-in check fails first (`crates/farhelm-helm/src/provisioning/service.rs:2546-2547`), so the
user sees an SSH error instead. A supervisor that was started by hand, or a service loaded from another place, is
refused without a next step (2675-2697).

A host shown as disconnected after an internal failure gets different bad advice: "restart the helm, then choose
uninstall again" (`crates/farhelm-helm/src/provisioning/service.rs:2513-2517`). The app has no such command, and the
host's own row says that Retry is enough (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:733-735`).

Fix: tell these cases apart. For a stopped service say that Farhelm is installed but not running, and to choose Update
and then Uninstall. For the disconnected state name Retry. Add the sentence about Remove that other refusals already
have (`REMOVE_INSTEAD`), and keep the SSH error.

Bucket: `other`. Remove and Update are both in the same menu, so there is a way out.

Confidence: confirmed from source. That the service of a restarted Mac stays stopped is taken from R-6CS4N. On main at
`f3cacd97a` only the refusal for a service that is still running has new words ("Reconnect the host, then choose
uninstall again"); the ones here are as before.

Possible cover: R-RZVT2 (`CONTRACT/hosts-provisioning.md`) supports the finding: "The refusal points to Remove as the
way to stop using the host without uninstalling." R-X4H7J and R-C8FF5 explain the refusal, not its words. The plan
`containers-leave-nothing-behind` offers Remove only for a machine that held containers.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
