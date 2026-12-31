# History: crates/farhelm-helm/src/manager

History behind the rules of the host registry and the connection manager. Read before changing or removing a cited rule;
nothing here is a current rule.

## Decisions

- 2026-12-30 (R-AGKEP, R-DG7E9) The maintainer confirmed that Retry on a connected host gets the same quick attempts as
  any other loss of a live connection. The small extra load buys faster recovery. A host that was already unreachable
  gets one immediate attempt. See plan `host-identity-and-retry-guidance`.

- 2026-12-26 (R-Q0EWA) The latest attempt owns the host row's result across both actions. After a retry, a delayed
  answer from earlier work could otherwise hide the result the user was waiting for. The maintainer adopted Q2 and Q3 in
  `product-council/decisions/2026-12-26-host-commands-do-not-wait-review.md`.

- 2026-08-04 (R-542A7): the user chose the retry ladder and the 45-second re-probe cadence ("snappy"); source: I0527.1.
- 2026-10-11 (R-ZHA8A, R-S4PS3): the maintainer confirmed that denial of service by a hostile host is accepted while the
  existing mitigations remain, among them the helm spacing hint-triggered host refreshes by the supervisor's minimum
  hint gap with at most one more pending; source: P0676.2.
- 2026-11-26 (R-7P9NS, R-9HWHF, R-611TM): a connected host's session list used to refresh every 3 seconds, matching the
  old Dioxus GUI's own poll, while a dropped change hint was only caught by that poll. Since hints are retried rather
  than dropped, the maintainer chose a 30-second backstop poll instead, because each poll re-reads and re-decodes the
  host's whole session list, which at fleet scale was a large share of an idle helm's CPU; the 3-second pace survives
  only for retrying a failed hinted refresh; source: I0527.2, I0338.9 (the decision and its date are in the
  `REFRESH_INTERVAL` doc comment in `crates/farhelm-helm/src/manager.rs`; C20).
- 2026-11-26 (R-68S0P): the maintainer accepted that a connected supervisor that stops answering is caught only when a
  refresh runs, up to about a minute on a quiet host instead of about half of one; source: I0338.12.
- 2026-12-24 (R-4QT1V): the maintainer decided that every ordinary SSH supervisor connection has the watchdog, which
  supersedes the choice of 2026-12-19 to use it only with outbound tunnels. A connection can then no longer lack it when
  tunnels are saved, so the reconnect for that case was removed. Source: the triage outcome of
  `agent-command-hangs-on-dead-link.md`, plan `hosts-reconnect-with-reasons`.
- 2026-12-08 (R-9HWHF, R-7P9NS, R-611TM): the maintainer accepted, as a known limitation with no code change, that a
  hint held owed behind a saturated connection (R-B18YY) leaves a host's session list, and a waiting alert, to the
  30-second backstop poll, up to about 30 seconds late, although the 2026-11-26 move to that poll assumed hints always
  arrive promptly; source: maintainer decision 2026-12-08
- undated (R-611TM) #7274 extends the failed-refresh cadence to outstanding Rename checks. The ordinary backstop and
  hint pacing stay as decided in 2026.

## Registry

- 2026-12-30 (R-SKZ9H, R-K156Q) The maintainer confirmed that a duplicate records a match at the time of the check. The
  other entry can adopt another ID while the refusal stays on screen. The guidance therefore needs a current match
  (R-JWFRY). See plan `host-identity-and-retry-guidance`.

- undated (R-FMHRZ, R-R1B7Z, R-Y5ZYK): the first draft of the multi-host registry (PLAN_M6.md item 3, archived under
  lore/) made the local registry row optional; review caught that a row-less local host would have nowhere to cache
  into, breaking the promise that stale sessions survive a down host; source: I0514.2.
- undated (R-46YC8, R-NCM7A): helm schema 62 added `hosts.entry_uuid`. The migration backfilled existing entries in the
  same transaction as the schema change, added a unique index, and appended the column without rebuilding `hosts`,
  because deleting that table would cascade into host-owned state; source: I0515.3.
- undated (R-PHTF0): the migration that added the identity-claim constraint resolved existing databases: the lowest host
  ID kept the claim, and later rows were demoted to unclaimed and lost the cache that was only meaningful under it, so
  they re-learn at next contact and freeze as duplicates properly; source: I0520.2.
- undated (R-NV97H, R-P7EN8): the `hosts.icon` and `hosts.color` columns came in helm schema 44 with SSH-only checks
  (`CHECK (kind = 'ssh' OR icon IS NULL)`); schema 58 removed those checks, rebuilding the columns, which let the local
  and other host kinds store a choice; source: I0912.2.
- 2026-12-24 (R-DRFP1): the maintainer approved naming the ways out of identity-unverified by kind of host: retargeting,
  removing or deleting the entry only where its kind allows that. No kind gained a way out. Source: plan
  `host-settings-keep-edits` (triage outcome `sandbox-identity-advice-names-ssh-settings.md`).

## Diagnostics

- 2026-12-29 (R-NH767): Update replaced the start command where available because a hand-started supervisor occupies a
  terminal and blocks Uninstall. Update starts the installed service. Source: plan `host-ssh-error-clarity`.
- undated (R-2PEHE, R-57E84, R-AXV8P, R-BZN5Z, R-MTDDE): build-order attribution: milestone M1 introduced the structured
  lifecycle and failure events, and M6's connection manager added the host spans; the session half and resume's own
  trail were scheduled for later milestones (the PLAN_M* documents, archived under lore/); source: I0699.6.
- undated (R-57E84, R-BZN5Z): the host's destination used to be a span field fixed when the actor was created, so every
  line about a retargeted host named the address it no longer used; the old text still said the span carried the
  destination after that changed; source: I0699.1.

## Outbound tunnels

- 2026-12-19 (R-4QT1V, R-D2FPQ): A successful claim has no release message. The maintainer chose to reconnect a
  connected SSH host on a changed save, keeping the shared SSH master and running sessions, in the
  `ssh-host-outbound-tunnels` plan. Saving on a disconnected host leaves its retry and sign-in state alone.
