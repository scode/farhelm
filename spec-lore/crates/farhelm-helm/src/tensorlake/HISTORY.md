# History: crates/farhelm-helm/src/tensorlake

Read before changing or removing a cited rule; nothing here is a current rule.

## Schema

- 2026-12-20 (R-J5KTT, R-64JQC) Schema 113 renamed `tensorlake_suspended_at` to `environment_suspended_at` and added
  `environment_suspend_cause`. The old time alone cannot establish who requested the suspension.

- undated (R-J5KTT, R-9D0C6, R-PDTPC, R-CFBYM): schema 72 added the `tensorlake_sandbox` column and four more: the
  sandbox's id once a create answers, the recipe's name, the size as recipe-size JSON, and the time Farhelm's own
  Suspend finished; source: I0668.2.

## Vendor observations

- 2026-11-03 (R-SD2SR): the Tensorlake gateway dropped ssh connections that carried no traffic for 300 to 400 seconds,
  and every sandbox name presented the gateway's one host key; the keepalive and the single host key alias rest on these
  measurements; source: I0652.2 (the date is the one the code comments in `crates/farhelm-helm/src/tensorlake/ssh.rs`
  give).

## Decisions

- 2026-12-28 (R-GHBEP): the maintainer chose to widen the random suffix from four to twelve hex digits and trim the
  readable slug from 40 to 32 bytes. Recovering an unanswered create by name could otherwise pick a forgotten sandbox in
  another project. Requiring the original key would also prevent recovery after rotation in the same project. Source:
  triage outcome `cross-project-pending-host-name.md`.

- 2026-12-28 (R-PEHDG) The maintainer chose to go by what recipes use when a snapshot's turn comes, not when the user
  confirmed the deletion. Source: triage outcome `trailing-sandbox-delete-late-base-change.md`.

- 2026-12-26 (R-2665F) The maintainer adopted Q2 and Q3 in
  `product-council/decisions/2026-12-26-replaced-key-keeps-sandboxes-review.md`. Retiring both snapshots before cleaning
  old machines let cleanup delete a usable snapshot even on Cancel. An ordinary failure could leave it retired for the
  next build to delete. Keep current snapshots protected until cleanup and consent allow deletion. Restore survivors
  together with their key evidence, matching the prepared snapshot to its actual source, and check with Tensorlake when
  a deletion reply is lost.

- 2026-12-26 (R-7X291) The maintainer approved dropping the 2026-12-24 key requirement when the row has neither a
  sandbox ID nor an outstanding create (`delete-empty-tensorlake-without-key`). A key cannot establish ownership by name
  alone. Removal makes no Tensorlake call and leaves any same-name sandbox and its snapshots alone. Even an old
  outstanding create still requires a key for deletion.

- 2026-12-26 (R-PEHDG, R-BY75T, R-6982A, R-D6B9J, R-CBBM5) The plan `deletes-spare-what-you-use` accepted that a recipe
  saved after cleanup read the recipes could lose its base. In `tensorlake-snapshot-and-setup-follow-ups`, the
  maintainer chose to close that gap for recipe creation and edits and to spare recipe bases during builder and preparer
  cleanup too. A configuration import during a leftover's cleanup remains outside that guarantee.

- 2026-12-26 (R-WM8R9) In `container-host-and-lifecycle-follow-ups` (#6774), the maintainer approved refusing Suspend
  and Resume before asking Tensorlake once the helm knows of a seal. The 2026-12-24 decision to refuse Resume at once on
  a suspending sandbox still stands.
- 2026-12-24 (R-A9HEB, R-VT9RJ, R-V61JM, R-YY269, R-BXWM2, R-HEJ53, R-301NF, R-689P5, R-TBEXT, R-3C4T1, R-1XNN0,
  R-1R701, R-PEHDG, R-2665F, R-ATE0W, R-MRC22, R-7KD19, R-W601X, R-Z8CBT): the maintainer decided that Farhelm remembers
  which key each sandbox, build and snapshot belongs to, and that "not found" ends a record only under such a key.
  Schema 117 added `hosts.tensorlake_key_fingerprint`, and the recipe state gained the fingerprints and the set-aside
  entries. Entries from before start with an unknown key, because the key saved at the upgrade may already be a
  replacement. What Tensorlake answers for an ID of another project was not established: neither 404 nor 401 nor 403
  ends a record under another key. The maintainer approved the wording of these rules (R-SMCM7). Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md` ("Close them all, and remember which key each sandbox belongs
  to"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-PXP5W, R-E34X2, R-7X291, R-B0VDK, and the details of R-2665F and R-D6B9J): the wording follows from the
  decision above and was not submitted for approval; of R-2665F, only the summary was. Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md`, plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-D6B9J, R-CBBM5): the maintainer decided that the sweep of a recipe's build or preparation machine waits
  for its termination before it lists the machine's snapshots. It used to list them at once, so a snapshot that the
  shutdown was still writing could be left behind, with nothing recorded that led to it. Source: triage outcome
  `recipe-cleanup-misses-late-snapshot.md` ("Close them all, and remember which key each sandbox belongs to"), plan
  `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-WM8R9): the maintainer decided that Resume on a suspending sandbox is refused at once. It used to be
  sent, and could hold the host for the full 120 seconds while the sandbox settled as suspended. Source: triage outcome
  `trailing-tensorlake-resume-on-suspending-stalls-120s.md` (the council decision of 2026-12-23, "refuse at once and say
  why"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-1T7K3): the maintainer decided that one failed status check no longer ends the wait for a host's sandbox
  to start, or for an accepted Suspend or Resume to take effect. It used to delete a new session's sandbox, or to report
  a Resume as failed that then succeeded. Source: triage outcomes `one-failed-poll-aborts-sandbox-start.md` and
  `one-failed-poll-reports-resume-failed.md` ("Fix all"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-37D2V): the maintainer decided that a failed launch tells the user to launch again. Its host is normally
  gone by then, so the advice to delete it pointed at nothing. Source: triage outcome
  `failed-sandbox-launch-names-deleted-host.md` ("Fix them all"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-1T7K3): the maintainer decided that one failed status check no longer ends a wait for a builder, a
  preparer or a snapshot; it used to fail the whole build. The rule now says which waits go on and which failures still
  end them. Source: triage outcome `one-failed-poll-discards-snapshot-build.md` ("Fix all"), plan
  `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-PEHDG, R-BY75T): the maintainer decided that both deletes of a sandbox, a host's and a leftover's, keep
  a snapshot that a recipe uses as its base; they used to delete every snapshot of the sandbox. Source: triage outcome
  `sandbox-delete-removes-recipe-base-snapshot.md` ("Keep snapshots a recipe uses"), plan `deletes-spare-what-you-use`.
- 2026-12-20 (R-43KJ4): The maintainer approved renaming `tensorlake-changing` to `environment-changing`. The rule moved
  to the environment contract since both providers use that phase.
- 2026-12-19 (R-CMWQX, R-XYM7C): the maintainer confirmed showing sanitized transport causes and raising the
  300-character error limit to 512–1024 characters, masking the key before truncation. Source: maintainer decision
  2026-12-19.

- 2026-12-08 (R-E9DEE): the maintainer decided that an explicit Tensorlake Add probe may create Farhelm's missing SSH
  key, provided the UI signals that it does, settling the open question between P0560.2 (the key is generated only when
  the user asks for it in Settings) and I0633.2 (an add probe ensures the key exists); the Add dialog does not signal
  it, a gap the maintainer chose not to close proactively; source: maintainer decision 2026-12-08
- 2026-12-21 (R-E9DEE, R-A55N7) In `environment-create-consent`, the maintainer approved retaining the offered recipe
  across edits while checking eligibility again. A prepared snapshot can expire without another question when the offer
  covered preparation and the source fits the offered disk.
- 2026-12-21 (R-E9DEE) In `sandbox-create-flows`, the maintainer closed the December 8 disclosure gap. The probe can
  create a missing SSH key before any confirmation, so both Add and setup reruns must say so before the probe.
- 2026-12-21 (R-327ED) In `launcher-recipe-build`, the maintainer approved offering Build in the launcher as long as a
  stale press never buys a rebuild. The helm decides that at admission, because the launcher's view can lag a build
  Settings has just finished.
- 2026-12-23 (R-E9DEE, R-DRTZS) In `config-import-remaining-guards`, the maintainer decided that a configuration import
  which commits after Continue began makes a new host's open Add sandbox offer unusable, answered or skipped. Before,
  the offer kept its recipe across an import, so it could build the replaced recipe and record the snapshot on an
  imported one of the same name. The 2026-12-21 decision above still stands: recipe edits do not discard an offer.
