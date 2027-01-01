# Containers settings recommends Adopt even when its own host list shows the reported ID has been claimed

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After a reinstalled host is added again, the container check can direct users to an action that Farhelm will refuse.

## Details

Review report identity-1/l9 on 6375f55ee296edae4d76d567fd0341072da31d5c (rewritten Adopt guidance retains a pre-existing
gap)

Trace the state before Adopt at crates/farhelm-helm/src/manager.rs:18553-18585. The original entry remains frozen on a
mismatch after the other entry connects. hosts.rs:361 supplies the registry to environment/podman_probe.rs:1563-1594,
but only a frozen Duplicate uses it. A mismatch gets the Adopt instruction at 2285-2287 ahead of any cached result
at 1604. crates/gui/farhelm-gui/src/settings/containers.rs:632-636,1068-1072 uses the plain reason when no duplicate was
supplied. For a mismatch check the reported ID against the supplied rows and emit the structured container refusal when
another entry holds it. Retain the mismatch advice otherwise. CONTRACT/hosts-connection.md:582-590 R-JWFRY governs
duplicate container checks. CONTRACT/environments-containers.md:382-387 R-EC0HD still blocks new work.

Verified the intermediate guards and transport. manager.rs:3090-3106 retains the mismatch because the original row's
recorded ID is unchanged. environment/podman_probe.rs:1626-1636,212-219 carries the plain reason and absent duplicate
metadata into hosts.rs:359-362. No missing runtime premise for the advice.

Pass 3 interface comparison confirms separate handling. Use duplicate_holder_in_rows (manager.rs:893-900) on the
existing snapshot and ContainerCheck metadata (environment/podman_probe.rs:1579-1583). No extra registry read or
provisioning change is needed here. Host Update builds a text refusal (provisioning/service.rs:4579-4594) and Uninstall
forwards the holder to a dedicated refusal builder (service.rs:2765-2778). Neither feeds this view.

Suggested bucket: other. Misleading recovery action with safe refusal.

Confidence: confirmed by source.

Possible cover: crates/farhelm-helm/src/manager/CONTRACT.md:468-472 R-K156Q permits the previous prompt until adoption
is refused. It does not require repeating that advice in a fresh container check. Related to identity-1/l3 and
cleanup-1/l11, which concern different callers.

Proposed drop: none
