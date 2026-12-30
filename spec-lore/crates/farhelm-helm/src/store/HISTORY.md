# History: crates/farhelm-helm/src/store

History behind the rules of the helm store. Read before changing or removing a cited rule; nothing here is a current
rule.

## Schema changes

- 2026-12-30 (R-7D4YH, R-YDKKK, R-YQD2C): The maintainer chose to keep Claude (Farhelm) consent on the helm where the
  user gave it. Schema 121 starts disabled, imports preserve the destination choice and revocations use FULL sync.

- undated (R-4VQPH, R-6F4V1, R-7TNHT, R-BE3BQ, R-JDHR5, R-M1HSH, R-P46SB, R-XH3G1): helm schema 30 added the nullable
  `remembered_workspace_trust` preference column, later retired from use; source: I0503.9
- undated (R-F9K19, R-28TJF): helm.db schema 35 rewrites cached `fresh_only` to `not_captured` and `fallback_template`
  to `no_conversation_reporting`, because the helm caches each host's last listing; without it the cache reader would
  skip those rows and a down host's sessions would drop out of the list; source: I0841.2
- undated (R-0FPGP, R-BP4V9): helm schema 37 rewrote each cached session row by the same rule as supervisor schema 26's
  conversion to launch kinds (`SessionLaunch::from_pre_launch_kinds`), adding `launch` and dropping `resume_template`,
  so a host that was down at the upgrade kept its sessions listed until it returned; a cached row with no string
  `invocation` was left for the reader's skip-and-log policy; source: I0856.4
- 2026-12-08 (R-KYHFQ, R-WK3VG): helm schema 108 appended the nullable `hosts.credentials_json` column for ordinary SSH
  hosts' own credential choices, every existing host upgrading with nothing selected; source: maintainer decision
  2026-12-08, planning of ssh-host-credentials
- 2026-12-19 (R-GRY51, R-7D4YH, R-YDKKK, R-YQD2C): the maintainer confirmed per-installation outbound tunnels on
  ordinary SSH hosts in the `ssh-host-outbound-tunnels` plan. Existing hosts gained no tunnels on upgrade. A save,
  adoption or import can revoke access to local services, so each commits at FULL. Export requires its own opt-in.

- 2026-12-20 (R-563PC, R-XQSR9, R-VX6TW): helm schema 113 renamed `hosts.tensorlake_suspended_at` to
  `environment_suspended_at` in place so existing times survive. It added `environment_suspend_cause` (NULL for old
  rows, whose cause is unknown) and the nullable `preferences.idle_auto_suspend_minutes`. Only the preference travels in
  a configuration bundle.

- 2026-12-24 (R-D550Q): helm schema 115 forgot every environment host's Claude launch and GitHub delivery stamps, the
  one-time check for leftover credentials that the maintainer adopted at planning of `removed-credentials-stay-removed`.

- 2026-12-26 (R-D550Q): helm schema 119 forgot the same two stamps on ordinary SSH hosts so their next connection clears
  temporary copies too. The Codex stamp stays because an unknown Claude stamp already forces a refresh of the shared
  file. Source is the `credential-delivery-follow-ups` plan.

## Decisions

- 2026-12-26 (R-YQD2C) The maintainer chose to disclose the loss of remote session organization and recent folders on
  import and keep replacing SSH entries even for the same machines. This leaves local session organization intact.
  Source is the triage outcome for `import-erases-remote-session-groups.md` in plan `import-losses`.

- 2026-12-26 (R-YQD2C) The maintainer approved disabling container templates on an imported SSH host whose identity
  matches this computer's. Hosts that never had a recorded identity keep their templates. Source: plan
  `container-host-and-lifecycle-follow-ups`.
- 2026-12-26 (R-7D4YH) The maintainer approved FULL sync when a check moves an unused SSH host's claim and revokes its
  container choices. An address edit still releases an unused claim at ordinary sync because it keeps those choices.
  Source: plan `container-host-and-lifecycle-follow-ups`.

- 2026-12-26 (R-YQD2C): The import refusal over this machine's changed or duplicate identity now outlasts a failed Retry
  and ends only when the host connects or its new identity is adopted. It does not outlast a restart. A report from a
  host on another protocol version does not start it (R-NEN0F). The maintainer authorized the change with the plan.
  Source: plan `config-transfer-follow-ups`.

- 2026-12-24 (R-SQ5AE, R-7D4YH): the maintainer approved a second way for an environment row to leave the store, for a
  container host whose machine is gone (R-S6JK2). It is one transaction that rechecks what the user was shown; source:
  the `containers-leave-nothing-behind` plan.
- 2026-12-24 (R-SQ5AE): the maintainer decided that the user may forget a Tensorlake sandbox that no saved key can
  confirm. That choice is another way past the store's check, beside the proof of a deletion. The maintainer approved
  the wording of these rules (R-SMCM7). Source: triage outcome `replaced-tensorlake-key-forgets-live-sandboxes.md`
  ("Close them all, and remember which key each sandbox belongs to"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-22 (R-XQSR9): the maintainer confirmed new limits on a configuration bundle, on export as well as import: 32
  MiB for everything it would push to the app, 4 KiB for each SSH host's destination, `remote_farhelm` and
  `remote_state_dir`, and 16 KiB and 256 words for a wrapper prefix. The 32 MiB is measured as the JSON the app is sent,
  not as stored text. The app's own 64 MiB limit applies to that JSON, a control character takes six bytes in it, and
  the helm adds to what is stored: above all, one recipe place for each recipe at each host that can run it. The other
  half of the app's limit is left for text a running helm adds. In the same planning the maintainer approved refusing a
  host ID below 1, because the import parks places without a host on host 0 (R-YQD2C). The rule text now also says what
  plan `config-bundle-unpack-oom-cap` built on 2026-12-22: the unpacked size of the whole archive is capped, and an
  archive repacked by a tool that adds PAX or GNU extended headers is refused; source: triage outcome
  `trailing-config-bundle-unbounded-snapshot-brick.md` and the maintainer's answers while planning
  `config-bundle-snapshot-cap-invariants`
- 2026-12-22 (R-YQD2C): the maintainer chose "Fix both trust boundaries": when an import drops an SSH host's identity
  because it matches this machine's, it also clears the row's five permission grants, credential choices and outbound
  tunnels. An import used to keep them all. For the tunnels, that was on the reasoning that they apply to the first
  installation accepted for the entry, as on a host configured before first contact; source: triage outcome
  `trailing-import-colliding-ssh-host-keeps-grants-and-creds.md`
- 2026-12-24 (R-7D4YH): the maintainer decided that automatic folder trust is saved the way other trust revocations are
  ("Save it the same way"), so it joins the writes made at FULL. The list had left it out; source: triage outcome
  `folder-trust-off-lost-on-power-loss.md`
- 2026-12-24 (R-YQD2C): an import is refused while this machine's own row has no recorded identity, or while the helm
  knows that its supervisor reports another one, because an SSH host in the bundle that is this machine would keep its
  trust. Until then an import ran without an identity and bound the templates of the exporting machine's own host to the
  fixed value `unidentified-local-host`. An import no longer binds a template to that value, but templates that already
  hold it, a file's included, stay inapplicable until they are edited. The maintainer approved the rule's new wording
  the same day; source: triage outcome `import-before-takeover-keeps-remote-entry-trust.md`, plan
  `config-transfer-is-safe`
- 2026-12-26 (R-WK3VG, R-3Y1Y9, R-YDKKK, R-YQD2C): the maintainer authorized saving setup and Update warnings and their
  dismissal in `host-setup-update-and-uninstall-follow-ups`. Existing hosts gained no warnings when the column was
  added. The warnings describe work this helm did, so an export leaves them out and an import ignores any the file
  contains.

## Leftover tables

- undated (R-WK3VG): the `web_token` and `device_sessions` tables belonged to the old browser sign-in; older helms left
  them in helm.db; source: I0511.1
