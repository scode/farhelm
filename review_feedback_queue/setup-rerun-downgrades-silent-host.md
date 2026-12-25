# Running a failed setup again on a silent host can install an older Farhelm or miss its owner

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

Setup failed on a host and the user runs it again. SSH works, but the Farhelm on that host isn't running, so it doesn't
answer. Farhelm treats the host as having no Farhelm at all. It can then put an older version over a newer one, or start
installing on a host that belongs to another Farhelm.

## Details

Bucket: `high`. It is rare, but the host can stay unusable until a new enough Farhelm is installed on it. An older
supervisor refuses a newer database rather than changing it (R-K25S1), so no data loss is established.

Found while planning the triage outcomes at `5fb7c4acd1cc918b52ef17057b21a7127ee8b30c` and recorded at the maintainer's
request on 2026-12-24. Source and contract reading only; nothing was executed.

Coverage check when recorded: not covered for Setup. The plan `host-updates-land-safely` fixes the version half for
Update and says that setting up an existing entry again is unchanged. It also plans to reword R-QPEP8 to say that
neither Setup nor Update can tell the owner of a silent host, calling only Update's half accepted.
`update-downgrades-stopped-host.md` and `update-installs-on-unverified-silent-host.md` are the Update counterparts. No
accepted gap, TODO.md entry or BUGS.md entry covers Setup.

Location: `crates/farhelm-helm/src/provisioning/service.rs:1360`

"Silent" here means SSH works and no supervisor answers. The probe reports an installed but stopped Farhelm as
`ProbeObservation::Absent`, the same as none. For `Absent`, `probe_owned` inspects the machine and plans a
`ProvisioningOperation::Add`, with no check of the installed version, its database or its owner. At confirmation,
`revalidate` takes its own `Absent` branch (`service.rs:3360`), inspects again only on a Mac, and goes on to install.
The checks that stop a downgrade (`downgrade_refusal`, `schema_refusal`, `upgrade_floor_refusal`) are called only for
Update.

For ownership, `known_owner_refusal` (`service.rs:3666`) refuses only while the host's current state is
`OwnedElsewhere`. A host that doesn't answer is `Unreachable`, so nothing refuses. A supervisor that does answer is
safe: Setup uses it as it is, and refuses if another Farhelm owns it.

The route is narrower than "running setup again" sounds. Hosts offers it only when the host's kept run is a failed setup
(`crates/gui/farhelm-gui/src/hosts/offers.rs`, `offers`), and Add host refuses a destination that is already listed. A
newer Farhelm would have to have been put there some other way, for example by another Farhelm or by hand.

What the rules say: R-QPEP8 (`CONTRACT/hosts-connection.md`) says a listed host owned by another helm refuses Setup,
Update and uninstall until it is taken over, with no accepted gap at this commit. R-V0PFN
(`CONTRACT/hosts-provisioning.md`) promises "never downgrades" for Update only, so I found no rule that Setup breaks on
the version half.

Verify: a provisioning test that reruns a failed Add against a backend that answers `Absent` while a newer version is
installed, and one where the stopped supervisor has another owner.

Fix: read the installed version during inspection, as `host-updates-land-safely` does for Update, and check it both in
the Add plan and at confirmation. For ownership, either find a way to read the owner of a stopped supervisor or say in
R-QPEP8 that Setup's half is accepted too.

Confidence: confirmed from source that neither check is made on this route; not executed. I did not trace what happens
after the install on a host with another owner. I expect the final connection to be refused by the owner check, with the
other Farhelm's programs already replaced by then.

Possible cover: none found.
