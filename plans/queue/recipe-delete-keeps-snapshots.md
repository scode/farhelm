# Keep usable snapshots when recipe deletion stops

## Request and settled scope

- **Keep a Tensorlake recipe's usable snapshots when deletion stops.** Deletion currently sets the working snapshots
  aside before finding out whether the old machines can be cleaned up (R-G6YCY, R-3C4T1).
  - Resolve old build and preparation machines and obsolete leftovers first. Check current snapshots without deleting
    them so one **Delete recipe anyway?** question covers everything in doubt and Cancel keeps usable snapshots intact.
  - On ordinary errors restore every undeleted current snapshot to the recipe. Restore a prepared snapshot only if its
    base still exists. Recheck Tensorlake when a lost reply leaves deletion uncertain.

  From plan `replaced-key-keeps-sandboxes`.

The maintainer adopted Q2 and Q3 in `product-council/decisions/2026-12-26-replaced-key-keeps-sandboxes-review.md`. Limit
this plan to the entry above.

## Proposed implementation and acceptance

Cancel at **Delete recipe anyway?** must leave usable paid snapshots intact. Initial confirmation can still cancel
builds and remove obsolete resources or container images. No cross-provider rollback, credential policy changes, new
cleanup daemon or new persistence format.

1. In `crates/farhelm-helm/src/tensorlake/build.rs` extend `clean_tensorlake` and `sweep_for_delete`. Keep current
   snapshots protected through both machine reconciliations, set-aside retries and cleanup of already retired snapshots.
   Preserve the common sweep deadline. A partial Podman failure still requires attempting Tensorlake cleanup without
   forget consent. In `environment/mod.rs` and `environment/build.rs` let Tensorlake distinguish an earlier provider
   failure from a request with no forget answer. While Podman blocks deletion, retain unconfirmed Tensorlake records and
   keep current snapshots. Preserve the existing two-question sequence. When the same cleanup pass first discovers both
   consent needs, ask about Tensorlake first. Preserve the early capture question in `environment/recipes.rs` when a
   previous Delete already recorded an absent capture, even after its reply timed out. A confirmed retry rechecks
   absence before forgetting the tag and rechecks Tensorlake before acting on its consent. Carry both answers through
   the sequence without repeating either unchanged question solely because the other remains open.
2. Before deleting either current snapshot check both non-destructively with the existing `get_snapshot` and
   `reach::settle`. Keep successful lookup evidence for deletion and follow-up checks. Distinguish authoritative
   absence, no key, rejected key, foreign or unknown-key 404 and ordinary errors. Include only unresolved entries in one
   offer, never reachable snapshots merely held back. Keep the recent-create guard and let ordinary failures take
   precedence. No destructive current step while outstanding doubts lack exact consent. Recheck on confirmation,
   deleting reachable resources normally. Obtain fresh consent for new doubts. Compare the actual remaining identities
   in the final write before dropping records.
3. Reuse retirement and source exclusion. Delete prepared before built where possible. Stop on ordinary failure. Restore
   untouched and surviving current records with all metadata and fingerprints, removing restored IDs from retirement in
   the same write. Never revive a confirmed deletion or attach a prepared snapshot without its matching surviving
   source. In `Retired::put_back` compare `source_snapshot` with the actual surviving built ID. A rebuild can leave a
   prepared snapshot from an older base. Retain ownership of leftovers. On a lost DELETE response recheck Tensorlake. If
   still uncertain preserve retry evidence, surface uncertainty and recheck before assuming loss or usability. A crash
   or failed state write can still require reconciliation. Don't infer survival solely from a failed write. No rollback
   of snapshots already deleted before a later failure.
4. In the same PR make the rule edits below. Extend `build_key_tests.rs` and existing fake-provider cleanup tests
   including `environment/podman/failure_tests.rs`. Update the retirement comment in `sweep_for_delete`. Test a failed
   Rebuild after a failed Delete and verify later cleanup cannot sweep a restored or unresolved current snapshot. Update
   `a_deleted_snapshot_does_not_come_back_with_the_question` under R-2665F. Prove orphan handling with a built snapshot
   known absent under a reaching key. In the original mixed-access case the reachable base stays current with no DELETE.
   Cover the two-provider confirmation sequence through completion and Cancel. Assert API order and persisted records
   after Cancel, including a reachable pair alongside an inaccessible machine, mixed snapshot doubts, changed consent,
   no key, recent create and outage. Exercise ordinary failure before and between deletes, lost reply with both outcomes
   and continued outage, storage failure, retry and reuse without paid rebuild. Check base protection, shared cleanup
   and successful final deletion. Run the focused recipe and Tensorlake suites.

## Running the goal

First verify the nearest Git worktree or jj workspace containing the session (a .git file counts) has a remote for
`scode/farhelm` on GitHub. On mismatch stop before resume, write nothing, and report that the goal needs a Farhelm
checkout. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claim resolve record
`plan/recipe-delete-keeps-snapshots` with `cargo xtask records path plan/recipe-delete-keeps-snapshots` per
`plans/.agents/outside-files.md`, "Files outside the repository". Invoke `agent-resumeable` on the resolved absolute
path of its `log.md`. An absent prior log means a fresh start. Otherwise read it all and resume, reconciling the current
goal and Decisions, working copy and actual open PRs per steps 5–7. GitHub settles what was pushed. Keep handoff
material in the record's notes and follow "When records are pushed".

No-workhorse mode is required. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Send no implementation work to weaker models or lower effort. Consider bounded same-model,
same-effort parallel work when it saves time without costing quality, in separate checkouts or jj workspaces. Integrate
it yourself. Use native agents where available and `scode-harness-shellout` otherwise. The independent reviews below and
all checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt and retain their prescribed routing,
including resume verification, cold reads of blocks and reports, spec review and applicable wording review.

### Resource watchdog

Immediately after resume setup and before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with `realpath`. Use `farhelm-plan-recipe-delete-keeps-snapshots-watchdog.json` in the parent directory of the
executing checkout, outside the record. Reconcile prior monitors from the log and heartbeat. Stop an earlier live
sampler for this plan by its handles or verified status PID before starting your own. Log handles, paths, delivery and
state at every handoff. Ignore other runs' callbacks. Without Deno pause launches until it is available.

Use `sample --status <file>` every 60 seconds with one `--path` each for checkout, home, system temporary directory,
status directory and session scratch. Restart with any worktree or build on another filesystem added. Use default alerts
(disk below 5 GiB or a quarter on volumes under 20 GiB, or below both 10% and 20 GiB, memory including cgroups below
both 10% and 4 GiB). Expect the initial shortage, each further quarter lost and recovery.

In each session verify delivery first on disposable scratch statuses with `--interval 5`. Require ALERT from
`--synthetic-alert`, exit on killing a test sampler by its status PID, and STALE within two intervals of a missed sample
with `--stall-after 2` and observer armed first. Stop test runs. In Claude Code run `observe --status <file>` then
sample under separate maximum-duration Monitors. Act on every line. On expiry rearm both observer first and check. Exit
is failure. In interactive Codex use skillette's `skillette-codex-wake-on-exit` for two runs, observer first with
`--exit-on-event`, then sampler. Acknowledge exit 10 at turn end and rearm the observer. On STALE stop the hung sampler
by handle, attend to its stdout log alerts and restart it. Check after arming. In exec, with no mechanism or failed
verification, log why and sample in the background with mandatory checks. Never poll.

Run `check --status <file>` after startup or recovery, before every workload and at returns, PR boundaries and handoffs.
ALERT, WORSE, stale heartbeat, exit, ERROR or failed check pauses launches until healthy. Free owned gated worktrees and
caches or wait for or stop the responsible delegate. Stop a hung sampler before replacing it. Log an unresolved shortage
or repeated startup or source failure as a blocker and retry no sooner than the next natural boundary. Check on
RECOVERED or FRESH. Stop owned monitors at step 12 using TaskStop, wake-on-exit stop or the owned fallback PID.

### Scope and review

Use `jjstack` for a linear stack of small draft PRs. Expect one coherent PR with tests. Use
`plan/recipe-delete-keeps-snapshots/<nn>-<short-name>` from step 6's `main@origin` or this plan's own resumed stack
only. Stay on that base through delivery. Restructure corrections into their owning PRs including earlier runs. Verify
the claim and push records before each bookmark per step 9. Never mark ready or merge. Only queue commands move state.
Never edit `plans/`, `website/src/content/docs/` or `scripts/docs-shots/`. Remove the named TODO in the last code PR.
Remove or narrow any covered `review_feedback_queue/` item in the fixing PR.

Apply `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Code rules" and "Tests and validation", including the
documentation pass and test evidence requirements. Follow step 8 for worker settings and release notes. Route actual
paths with `scripts/spec-for` before editing. Keep rule summaries conservative, check history, update enforcement
references, and check manifests and mapped pages without editing docs prose.

Before finishing each PR launch one independent fresh-context **opus high** reviewer. Supply this goal, runtime checkout
root, exact range or bookmark, named private findings file, and `.agents/test-authoring.md` verbatim for test changes.
Review correctness against acceptance criteria, bugs, missed cases and invariants, design fit and simpler alternatives,
and language idioms. Report most severe first with file, quoted code, fault and smallest fix. Edit nothing else and
touch no VCS state. Resolve findings before proceeding.

Before substantial departures or another round of repeated repairs, get a fresh review at your model and effort. Reuse a
suitable independent checkpoint. Supply the original request, decisions, outline, diff, proposed departure, why needed,
simpler option ruled out and private findings file.

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Keep delegates within the outline. Have them report unsupported dependencies, checks and unfinished work at handoff.
Drop needless machinery. Log consequential choices and alternatives as DECISION as they arise. Never ask or offer
anything in conversation. Decide routine forks and log them. Put things to know and possible follow-ups in the report.
Without a settled fallback for expanded scope, weakened guarantees, omitted requirements or missing authorization,
continue independent work and block dependent work per step 10. A review or log cannot grant approval. Remove excluded
work and gates if scope is reduced.

Done when all acceptance criteria and the latest `## Decisions` are satisfied and all draft PRs exist and have passed
review. Decisions override this body. Report delivery and close follow separately.

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for one whole-stack spec review and applicable final
text review. Apply `.agents/spec-compliance-review.md`, "Repeating a review". Verified local wording and spec
corrections do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 on an unlisted
rule change needing maintainer approval unless Decisions cover it.

### Must honor

- R-STXSN, R-SMCM7, R-F64VS, R-4DGJ9 — Reconcile the confirmed decisions and their dependent contracts.
- R-48XTJ, R-C01GH, R-YVY2M, R-0GR9Q, R-H9ZJQ — Keep provider decisions in their existing exhaustive homes.
- R-S6GA7, R-97TAW, R-JC44E, R-4PAYJ, R-KF51V — Preserve server-owned completion, the 20-second reply and late-failure
  behavior.
- R-0GZCQ, R-DCCV6, R-R73TB — Report ordinary failures accurately and preserve the accepted local-storage limits.
- R-7NVTN, R-X654M, R-QC2AG, R-XYM7C, R-RDVMT, R-1T7K3, R-BXTG1, R-CMWQX — Keep existing network, key, retry, error and
  startup boundaries.
- R-M101V, R-5ZPB9, R-S8BCN, R-469ZQ, R-DRTZS, R-6ZTX0, R-327ED — Retain admission, registration, import and in-use
  checks.
- R-3C4T1, R-TBEXT, R-A4JWA, R-7VB51, R-301NF, R-YT976, R-YYTZ3, R-EGJ9Q — Cancel and await both roles without
  interrupting creates or durable writes.
- R-KHSX4, R-GR406, R-CXHEN, R-25N6W, R-ST7V9, R-APDPJ, R-5TAAM, R-FXS85, R-KZRQX — Keep every provider accountable,
  preserve independent Podman consent and remove the row last.
- R-A9HEB, R-MRC22, R-TR650, R-1XNN0, R-BXWM2, R-HEJ53, R-YY269, R-YTTP7, R-EVWJS — Preserve key evidence, ownership and
  the recent-create guard.
- R-MSEN9, R-V61JM, R-TCEW9, R-4PAGG — Preserve exact consent, the existing marked response, billing warning and Cancel
  focus.
- R-D6B9J, R-CBBM5, R-NX86K, R-0EC3Q, R-REK0H, R-F9EQ8, R-6982A, R-NEGBF, R-9ANMT — Preserve machine sweep bounds,
  current snapshots, base protection and deletion claims.
- R-2AHN9, R-7VEFW, R-37YQ5, R-N7GHQ — Preserve source-use exclusion without serializing unrelated work.
- R-9JRSS, R-ZT96Z, R-8T4SM, R-AM4NQ, R-QHE1M, R-8N38Y, R-B0KFE, R-428V4 — Reuse surviving builds under existing billing
  and launch requirements.
- R-511R5, R-YTD20, R-9GKG8, R-R00XY, R-R541Y, R-VY8PB, R-B47CD, R-1Q83D — Preserve lineage, metadata, disk checks and
  freshness.
- R-WNNMX, R-3DFT8, R-7Y32C, R-M56KF, R-P2A7C, R-Y8CT1, R-WVPRC — Keep catalog and place readiness consistent.
- R-3FF5Q, R-5S7YT, R-K9Q1A, R-6XCCZ, R-W1BBG, R-4NHYT, R-B403W — Preserve pushed updates, refusal markers and existing
  GUI responsibilities.
- R-RVEBF, R-WK3VG, R-ZVRRD, R-YQD2C, R-CC2S1, R-9C2HG, R-7Y3AQ, R-ZQ3JT, R-MB4R4 — Preserve transactional state, other
  providers’ records, import blockers and persisted meanings.
- R-D3VYB, R-5NZCP and R-QAZZH preserve leftover ownership, replacement key checks and setup.

- R-07KG1 — Preserve the API boundary, marked refusals and helm-side reconciliation.
- R-CYFE7 — Authorize only the entries shown.
- R-YNKQ8, R-8E0C9, R-DJG9G, R-9K1CK, R-51X61, R-4F46F — Preserve safe inline confirmation focus and input handling.
- R-HXMHF — Preserve both cleanup roles, ownership and discovery exclusions.
- R-TE2SD — Preserve safe replacement and old snapshot retention.
- R-3SH20 — Preserve lineage, freshness and disk requirements.
- R-T3ZJC — Keep displayed state consistent with surviving records.
- R-VBYPY, R-BVTTT — Preserve explicit billed build and launch prerequisites.
- R-VT9RJ — A pre-deletion lookup must not change what is remembered about a typed replacement key.
- R-DKE2D — A subsequent failed build keeps the surviving previous snapshot.
- R-99W16 — A recipe edit or unsuccessful replacement must not retire that surviving snapshot.
- R-4XR99 — Cleanup derives ownership from its records independently of the Settings projection.
- R-14XRN — Mixed-provider cleanup retains non-forcing, label-checked image removal.
- R-8HBF7 — Preserve provider boundaries and exhaustive dispatch.
- R-FECK4, R-17MA0 — Preserve server ownership, ordering, bounded replies and late-failure handling.
- R-765KA — Keep the ordinary case and its narrow exceptions consistent.
- R-7JSJ7, R-EE48X — Preserve cancellation, ownership evidence, the recent-create window and unrelated sandboxes.
- R-RAVMJ — Preserve key evidence, replacement checks and confidentiality.
- R-17BB3, R-MAV0X — Preserve surviving artifacts, matching lineage, freshness and launch requirements.
- R-E7GT6 — Preserve interrupted-build reporting without startup cleanup.
- R-YFS7C — Preserve pushed updates and typed refusal handling. Keep provider reconciliation in the helm.

- R-CWTPV — Keep accepted deletion server-owned.
- R-2N1JJ — Preserve ordinary errors, storage limits and responsiveness.
- R-J4KHV — Keep provider decisions in exhaustive homes.
- R-448M9 — Keep accepted work server-owned and replies bounded.
- R-7JSGJ — Preserve machine ownership, recovery limits and the creation window.
- R-0KZF5, R-PXP5W — Close admission and await both roles without interrupting creates or writes.
- R-67PGC, R-4M6VS — Attempt both providers, preserve independent consent and protect owned resources.
- R-B0VDK, R-RKA57 — Keep replacement publication and subsequent failed-build retention intact.
- R-F9S5B, R-1QVQG, R-AHFM9 — Preserve source exclusion and unrelated work.
- R-8YH0K, R-V9QJ4, R-H5J19 — Preserve reuse, billing and launch prerequisites.
- R-8G4EZ — Preserve source lineage, metadata and freshness.
- R-TPV1Z — Keep readiness and pending cleanup consistent with ownership.
- R-ZFHX4, R-077A8 — Preserve transactional consistency, storage compatibility and import blockers.

### Must change

These changes follow the adopted Q2 and Q3. Consent scope, billing warning and trusted evidence of absence stay
unchanged. Keep protections and update enforcement references for changed tests. Align summary and detail together.
Record Q2 and Q3 in `spec-lore/HISTORY.md` and the Tensorlake module history against the respective rules per R-SMCM7.

- R-G6YCY in `CONTRACT/environments-recipes.md`. Current summary “Deleting a recipe first cancels its build and deletes
  its builder and snapshots, except any snapshot a recipe on this helm uses as its base. If any of that is refused or a
  recent build sandbox may still appear, the recipe stays with the reason. What no saved Tensorlake key can confirm is
  forgotten only if the user agrees after a warning that it may still exist and cost money. Attribute remaining cleanup
  to its provider.” New summary “Recipe deletion cancels builds and preparation, cleans old machines and obsolete
  snapshots first, and checks current Tensorlake snapshots without deleting them. Spare recipe bases under R-NEGBF and
  R-9ANMT. When no ordinary failure or recent create blocks cleanup, one Tensorlake warning names all entries no saved
  key can confirm and explains that they may still exist and cost money. A missing container image can require a
  separate confirmation (R-KZRQX). Recheck on confirmation and ask again about newly unconfirmed entries. Once cleanup
  can proceed and all required consent is present, delete reachable current snapshots other than protected bases before
  removing the recipe. Forget only entries still unconfirmed that the user agreed to forget. Cancel preserves usable
  current snapshots. On ordinary failure restore surviving current snapshots with their matching source, rechecking
  uncertain deletions as described below. Keep the recipe on failure or while a recent create may still appear, and name
  the providers with cleanup left.” Current detail “If the only work left is what no saved Tensorlake key can confirm, a
  second question names it and warns that it may still exist and cost money. The recipe is deleted only if the user then
  agrees to forget it. An outage never leads to that question.” Replace with “Before deleting current Tensorlake
  snapshots, reconcile build and preparation machines, retry obsolete cleanup and check both current snapshots without
  deleting them. When no ordinary failure or recent create blocks cleanup, one question names every Tensorlake entry no
  saved key can confirm and warns that it may still exist and cost money. If the same cleanup first discovers an absent
  container image requiring consent, ask about Tensorlake first. A previously recorded absence can prompt separately
  before cleanup runs again (R-KZRQX). Leave reachable current snapshots out of the question and intact on Cancel.
  Recheck on confirmation and ask again about newly unconfirmed entries. Once cleanup can proceed and all required
  consent is present, delete reachable current snapshots other than protected bases before removing the recipe, whether
  or not another question was needed. Forget only entries still unconfirmed that the user agreed to forget. An outage
  never leads to that question. On ordinary failure, restore each undeleted current snapshot, restoring a prepared
  snapshot only with its surviving built source. Recheck Tensorlake after a lost deletion reply. While the outcome
  remains unknown, retain the evidence needed to settle it and report the uncertainty. A confirmed deletion cannot be
  undone. A crash or failed local write can still leave reconciliation pending. The initial confirmation can already
  have cancelled work or removed obsolete resources or container images.” Keep exact consent, provider attribution,
  recent-create and late-failure limits. Align the opening sentence with the new summary. A separate Podman consent
  question can remain pending, as in step 1.
- R-2665F in `crates/farhelm-helm/src/tensorlake/INTERNALS.md`. Current summary “A new snapshot ID is written in the
  same write that retires the old one; a builder ID or retired snapshot is dropped only after Tensorlake confirms
  deletion, or answers 404 under a key known to reach it, or the user chooses to forget it with the recipe.” New summary
  “Publishing a snapshot retires its predecessor in the same write. Recipe deletion protects current snapshots through
  preliminary cleanup and the consent check. On refusal or ordinary failure restore surviving current records and remove
  their retirement entries together, with a prepared record only alongside its matching surviving source. Recheck
  uncertain deletions and retain unresolved ownership. Drop ownership only on confirmed deletion, a 404 under a key
  known to reach the entry, or the user's consent to forget it with the recipe.” Current detail “A recipe's deletion
  moves both current snapshots there. If it ends in the question whether to forget entries, the write that finds this
  out makes those it did not delete current again, so that Cancel does not give up a snapshot that is still of use. A
  prepared snapshot whose built snapshot is gone stays retired.” Replace with “Keep both current snapshots protected
  while cleaning machines and obsolete resources and checking whether consent is needed. If deletion stops, restore the
  surviving current records with their original metadata and key evidence in the same write that removes their IDs from
  retirement. A prepared snapshot whose matching built source is gone stays retired. After a lost deletion reply, check
  Tensorlake before deciding whether the snapshot is gone or usable. An inconclusive check must preserve enough evidence
  to settle the outcome later.” Keep the existing publication sentence.
- R-0JKHE in `CONTRACT/environments-recipes.md`. Current “Whatever a failed deletion or a helm stopping mid-build leaves
  behind is therefore deleted by the next build or by deleting the recipe, as long as the saved Tensorlake key can
  confirm it, except a snapshot that a recipe on this helm uses as its base.” Replace with “The next build or recipe
  deletion retries cleanup of recorded leftover machines and retired snapshots that the saved Tensorlake key can
  confirm, sparing snapshots a recipe on this helm uses as its base. A current snapshot kept or restored after a stopped
  deletion remains in use under R-G6YCY.” This aligns the detail with the existing summary.

### Concerns

R-ZM4W8 yes. Changed recipe state after failure survives helm restart. Inspect both store CONTRACTs,
durability-and-upgrades and settings-and-preferences. Keep the same serialized fields, meanings, defaults and fixtures.
R-QMPWJ no. Running hosts and resumed conversations need nothing new. Existing Tensorlake API and deletion authority
only. Recheck environment and Tensorlake consumers and Settings projection. No new public API.

R-3BX7G and R-6D400 are no. Supervisor and long-lived host wire formats and handovers stay unchanged. R-RDJKN and
R-C5698 are no. No site, installer, updater, or Mac bundle changes. No new agent CLI or terminal behavior, connections,
credentials, trust decisions, destructive actions or shared harness or provider branches. No new file claims or docs
mappings expected. Verify against the actual diff.

## Release note

No release note now; ask during the release.
