# History: crates/farhelm-helm/src/credentials

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-26 (R-VFXDK) The maintainer's decision to ask before every Take over (R-T95MM) puts confirmation before
  recording cleanup. Cancelling the question must leave no cleanup due from that attempt, since a later connection would
  act on it. Source is the triage outcome `take-over-deletes-delivered-credentials.md`.

- 2026-12-19 (R-TD045, R-M6FBY) The maintainer confirmed during planning of `redaction-audit` that the helm may log
  local SQLite and OS errors while keeping stored secrets, secret-bearing JSON errors and imported database errors
  private. Host credential choices carry names and URLs, so a malformed save can report its decoder error.

- 2026-12-13 (R-ZB1PF): confirmed that ordinary credential reads stay metadata only and that the explicit opt-in
  configuration export bundle is the one place a stored secret is returned to a client (delivery to hosts, R-52Y2H, is
  unchanged); source: planning questions page of the `config-export-import` plan
- 2026-12-19 (R-JS8RW, R-4TX2C): The maintainer approved showing bounded, escaped stderr and exit status for non-secret
  commands and structural settings parse errors with line and column in host details and credential replacement replies.
  File contents and secret values stay private. Source is decision 3 of the redaction-audit plan.
- 2026-12-22 (R-5QXB1): The maintainer decided that the warning names the agent also when the launch credentials file
  can't be written after a failed legacy cleanup. Source is the second planning page of the clear-withheld-credentials
  plan.

- 2026-12-24 (R-GEKT5, R-0FYHC): the maintainer decided to close the rare gaps that leave a secret in place ("Close them
  all"), here by marking the GitHub token's state unknown before every send. Until then an environment host kept its
  earlier stamp until gh's setup had succeeded, so a token whose setup failed stayed on the host after None was chosen
  again. Source: triage outcome `withdrawn-github-token-stays-after-failed-gh-setup.md`.

- 2026-12-24 (R-0FYHC): the maintainer decided on "the same change" for the launch credentials of environment hosts, so
  that a delivery whose reply was lost is sent again when the earlier choice returns. This replaces the exception that
  kept those stamps until success because setup reads them: only Claude's stamp is cleared, and setup reads Codex's.
  Source: triage outcome `lost-delivery-reply-keeps-withdrawn-credential.md`.

- 2026-12-24 (R-FZTH7, R-GEKT5): the maintainer adopted a one-time check for credentials that earlier releases left on
  sandboxes and containers. Schema 115 makes it by forgetting what those hosts were delivered. That gh's Git setup can
  run once more there follows from it, and is the plan's choice: preventing it would need a new marker. Source: planning
  page of `removed-credentials-stay-removed`.

- 2026-12-26 (R-GEKT5, R-0FYHC): the maintainer chose to defer gh's Git setup until old copies of the token are gone.
  This delays setup even for a first token, but keeps it out of repeated cleanup attempts. Source is decision 3 in
  `credential-delivery-follow-ups`.

- 2026-12-26 (R-0FYHC, R-T15QW, R-RACCN, R-5QXB1): the same plan separates the two files' failures. The maintainer chose
  to give launch at most half the remaining time when GitHub might need work. A slow upload can time out sooner so a
  GitHub token can still be withdrawn. Host details keep both results, including a stalled cleanup's agent, and a
  credential replacement reports only the failures that affected it.

- 2026-12-26 (R-FZTH7, R-HK5RP): the `credential-delivery-follow-ups` plan extended the one-time check to ordinary SSH
  hosts. A host with nothing selected gets both removals once more because its record cannot tell us whether a temporary
  copy survived. As with the first delivery, no host setup or gh setup runs there.

- 2026-12-24 (R-VFXDK): the maintainer decided "Record that cleanup is due before taking over". Until then the helm
  remembered the cleanup in memory after a successful hello, so quitting or crashing at that moment lost it. Source:
  triage outcome `take-over-credential-cleanup-lost-on-restart.md`. The plan `removed-credentials-stay-removed` chose
  the rest: no take-over is sent when the record cannot be written, where a failed reset used to be a warning on a
  connected host, and the local host's row carries a mark (R-FZTH7, R-HR7TV, R-Q6YPE).

- 2026-12-26 (R-VFXDK): preparing a take-over used to clear all three state-file stamps, as identity adoption still
  does. That let a Setup rerun after a failed take-over overwrite the combined file with Claude's credentials alone. The
  plan `credential-delivery-follow-ups` keeps Codex's stamp for Setup (R-WPGZ2). Clearing Claude's still forces the next
  connection to reconcile both agents (R-0FYHC).

- 2026-12-26 (R-VFXDK, R-D77PC): the maintainer chose to record cleanup before opening the supervisor connection so
  Hosts can distinguish a failed local save from an SSH failure. A host that turns out to be unreachable can now cost
  one repeated delivery. SSH may already have run for sign-in or a status check. Source: planning of
  `credential-delivery-follow-ups`.

- 2026-12-24 (R-S8F1D): the maintainer accepted that containers dropped by **Forget this host** keep their delivered
  credentials, perhaps for good. Farhelm cannot reach a machine that is gone, and the question says to revoke them where
  they came from. Source: planning of `containers-leave-nothing-behind`.
- 2026-12-25 (R-S8F1D): a sandbox the user forgets without a confirmed deletion (R-ZSN74) keeps its delivered
  credentials too. This follows from the decision to offer that; the wording was not submitted to the maintainer.
  Source: triage outcome `replaced-tensorlake-key-forgets-live-sandboxes.md`, plan `replaced-key-keeps-sandboxes`.

- 2026-12-28 (R-0FYHC): the maintainer chose to remove a withdrawn credential before looking for leftover copies, and
  again after. Until then a look that stalled used up the time and the credential stayed on the host. Source: triage
  outcome `trailing-stalled-sweep-delays-removal.md`, plan `credential-copy-cleanup`.

## Protocol and schema changes

- undated (R-XSVRY, R-ZVWEX): protocol 85 moved Claude recipe credentials from settings-file keys to injection from the
  supervisor's private state file on every spawn, terminal tabs and Restart included; since the hello refuses older
  supervisors, a helm may retire the old settings keys during delivery; source: I0820.3
- undated (R-7H2CQ, R-2SZX8): schema 75 added the strict `credentials` table; source: I0573.1
- undated (R-FZTH7): schema 77 added the nullable `hosts.tensorlake_credential_delivery` column; source: I0576.1
- 2026-12-08 (R-2V369, R-D8H7Z, R-45Z5G, R-GHMD9, R-EPBZ0, R-FPK9Y, R-3W8WF, R-NKVFJ, R-RACCN, R-Q15H7, R-Q6YPE,
  R-FXK33, R-Z6EBN): schema 107 removed subscription logins (R-RCF9H, R-VRQS8): the catalog's Claude and Codex login
  rows and recipe login names were deleted, `codex_auth` stamps dropped, Claude Subscription launch stamps reset and
  Claude Subscription legacy stamps rewritten to Absent so the one-time legacy settings cleanup still runs; the recipe
  login names (R-2V369) and the Codex auth slot with its lookup, seeding, read and exactly-once rules (R-D8H7Z, R-45Z5G,
  R-GHMD9, R-EPBZ0) went, the slot order and record lost the Codex auth slot, the 64 KiB Codex login bound left R-FPK9Y,
  and R-Q15H7 now says which Claude stamps authorize the legacy cleanup; source: maintainer decision 2026-12-08,
  planning of remove-oauth-credential-shipping

retired: R-2V369

retired: R-D8H7Z

retired: R-45Z5G

retired: R-GHMD9

retired: R-EPBZ0
