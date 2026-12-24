# Setup or Update of a Tailscale host can finish on a different machine than the one confirmed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user confirms setting up or updating a Tailscale host. If that node name starts meaning another machine before the run
ends, the remaining steps are carried out on that other machine: Farhelm is installed there and its background service
is enabled, though the user was shown and approved a different one.

## Details

Bucket: `high`. A confirmed setup or Update can run on a machine the user was not shown. No loss of sessions or data on
that machine was established, so it stays below `highest`; evidence that a step can destroy work there would move it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-1/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-MXNY1` lets confirmed operations follow an entry whose destination or identity changes,
and `R-HG9BC` says its own Uninstall check 'narrows R-MXNY1'. That could be read as leaving setup and Update out on
purpose. The rule's text speaks of the entry being edited or a new identity being adopted, and here neither happens, so
it is not clearly accepted.

Location: `crates/farhelm-helm/src/provisioning/backend.rs:1090`

`ProvisioningTarget::remote` carries prepared: None, and only Uninstall fills it. `SystemBackend::remote_command`
(`backend.rs:1090-1113`) passes it to `crates/farhelm-helm/src/access.rs` `command_with_access`, whose None arm calls
`SshAccess::prepare` for every command (`access.rs:299`); `remote_put` passes a literal None (`backend.rs:1802`). Each
prepare runs tailscale status and resolves the name afresh (`crates/farhelm-helm/src/ssh/tailscale.rs`,
`Status::resolve`). The shared connection does not hold the run on the first machine: the control socket name includes
the peer's keys and network path (`tailscale.rs`, `socket_scope`), so a changed peer opens a new connection. An ordinary
SSH host reuses one master with a 60 second `ControlPersist`, so it tends to stay where it started.

What catches it: a switch between upload and install fails on the missing temporary. A switch before the upload is not
caught, and the payload download (`prepare_payloads`, `crates/farhelm-helm/src/provisioning/service.rs`) sits between
the final probe and the first step. A switch while the setup question is open is caught only if a supervisor answers on
the new machine, or on a Mac by `matches_mac_reach` (a Linux host gets no such recheck). At Attach, an Update whose
recorded identity differs is frozen as a mismatch, after the install; a first setup has no recorded identity, so the
wrong machine is adopted.

Limits: the new machine must be in the user's tailnet under that name, advertise its own SSH host keys and accept the
user's SSH credentials. No session or data loss was established: existing sessions there survive a supervisor restart.

How to verify: a tailscale stand-in that answers one peer for the first commands and another afterwards; compare the
`HostName` options passed to ssh across one Update.

Fix: prepare access once at confirmation, after checking it against the planned peer, and carry it in the plan's target
as Uninstall does.

Confidence: confirmed that each command resolves again and nothing pins the peer; the name changing hands during a run
is a user or tailnet event, not something Farhelm triggers.

Possible cover: R-4B4CD (each SSH boundary prepares its access), R-HG9BC (pins Uninstall only, 'the same name can come
to resolve to another machine'), R-MXNY1.

Case for dropping: `R-MXNY1` (`CONTRACT/hosts-connection.md`) says: "A host entry is one logical host: approvals,
settings changes and confirmed operations follow the entry when its destination or identity changes, with no
installation check". Its exceptions list only Uninstall for Tailscale hosts. Against dropping: the rule speaks of the
entry's destination or identity changing, and here neither is edited. The maintainer should decide.
