# Recipe readiness by destination

## Request

**Wave 2: unified per-place recipe read model and registry cleanup.** Key recipe readiness by `(recipe, Place)` with
typed provider details so non-host-backed places render alongside host-backed places in recipe settings, remove the
`Place::TensorlakeAccount` special case in recipe settings, move `RecipeBuilds` and shared recipe/build helpers out of
`src/tensorlake/` (fixing Podman deletion misattribution), make recipe sizing optional/provider-scoped, and verify
port-22 bind constraints before relaxing them. Effort: `efforts/disposable-environments-and-tensorlake-v1.md`.

Independent of the other Wave 2 plans.

## Maintainer decisions

Show the account and each eligible container destination as distinct rows under the recipe with readiness, reason and
relevant action. Hide irrelevant sizing. A base supporting both providers still needs a size.

## Implementation outline and acceptance

Extend RecipePlaceView keyed by immutable recipe and Place, and recipe_places plus build registry projections with typed
provider details. Keep one source per fact. Existing catalog fields needed by current clients may be derived from that
source. Preserve saved spec and state, ownership, failures, cleanup, interrupted jobs, old stored rows and scrubbed
config round trips. Move RecipeBuilds and provider-independent helpers to environment, keeping provider I/O in adapters.
Preserve join, delete exclusion, source protection through first Running, preparation and failure behavior. Attribute
deletion failures to the actual remaining provider(s). Test races and mixed-provider cleanup.

Route Settings through the same projection and exhaustive UI dispatch, with a distinct account line beside eligible
container rows. Preserve prerequisites, unavailable and unsupported explanations even without an account key, cleanup,
retry, freshness and all existing action distinctions. Never require a host ID for the account. Make size optional on
container-only recipes, hide its card there, require valid size on Tensorlake-capable saves and uses, preserve
historical values and existing hosts when switching bases, and restore a valid editable size when returning to a capable
base. Audit strict decoding, save/read, config bundles, launch and agent paths. Keep port 22 reserved, verifying both
protocol validation and supervisor binding. Update per-place, sizing, editor, registry ownership and wire rules with
each change. Test visibility matrix, round trips and base transitions. Keep existing CRUD replies with their build and
preparation fields derived from the projection and no second UI read path. Preserve dormant sizes. Keep existing
visibility rules for places, unavailable account guidance and unsupported-base text independently of missing account
rows.

Use environment/recipes.rs and settings/recipes/places.rs. Check recipe_without_token_names and decode_recipes. Retire
move claims when moving recipes.rs and recipes_tests.rs home. Keep adapter claims for remaining build code. Update the
environment module map. Pin R-BDE4P in helm store and applicable GUI settings and R-7Y32C in ui_channel where narrower
than whole-part coverage. Declare surviving settings/recipes dependencies on settings/containers and
settings/tensorlake.

## Execution

First confirm the nearest Git worktree or jj workspace containing the session directory has a remote for scode/farhelm.
A Git file counts. If it fails, stop before writing anything, including the log. Require a session in the right
checkout, never fall through to an enclosing one.

Follow plans/AGENTS.md and the executor reading list. After claiming and fetching the goal and Decisions per
plans/.agents/executing.md step 5, resolve the working log as log.md in the directory printed by
`cargo xtask records path plan/recipe-place-readiness`. Invoke agent-resumeable with its resolved absolute path. Missing
means fresh. Otherwise read all of it, reconcile with actual history, open PRs and Decisions and resume via steps 6–7.
Follow plans/.agents/outside-files.md for record pushes. Keep a scannable DECISION entry for each consequential choice,
alternatives and reason.

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. Block on an existing
conflicting mode. No weaker model or lower effort for implementation. Consider native agents at your own model and
effort where useful, isolating concurrent writers in separate workspaces. You own integration and the stack. Use
scode-harness-shellout for unavailable native models. The reviews required by plans/AGENTS.md (resume check, cold reads,
spec and final user-facing text reviews) and the pinned PR reviewer are exempt and keep their own requirements.

### Watchdog

Immediately after the resume protocol, before delegation, resolve the installed scode-build-goal skill’s
scripts/watchdog with realpath. Follow its Resource watchdog instructions in full. Keep
`farhelm-plan-recipe-place-readiness-watchdog.json` in the executing checkout’s parent outside records. Reconcile a
fresh predecessor by logged handles or its recorded sampler pid before starting yours. Log handles, delivery method,
paths and state at handoff. Watch checkout, home, system temp, status directory and session scratch with repeated --path
arguments. Restart to cover additional worktree or build filesystems. Sample every 60 seconds. Retain defaults (disk
below 5 GiB or a quarter on volumes under 20 GiB, or under both 10% and 20 GiB, memory including cgroup under both 10%
and 4 GiB).

Prove delivery on separate throwaway scratch files each session at --interval 5. Verify --synthetic-alert, a killed
sampler’s exit, and --stall-after 2 with observer first detecting STALE within two missed intervals. Stop the trials.
Run observe then sample with --status on both. In Codex use separate skillette-codex-wake-on-exit runs, observe
--exit-on-event first. Acknowledge owned callbacks, replace an exited observer (10 on event), check the sampler log and
stop and replace a stalled sampler, then check again. In Claude Code use two 30-minute Monitors and rearm both together
on expiry. Without verified delivery run a background sampler with explicit checks. Never poll on a timer.

Run check --status before each workload launch and at natural boundaries, including startup. Pause launches on shortage,
missing Deno or monitoring failure. Act on alerts, reclaim only owned disposable work, stop responsible delegates if
needed and restore failed monitoring. On repeated failure before first sample or persistent read failure log the blocker
and wait for the next natural boundary to retry. Resume launches only after a passing check. Stop owned monitors at
close.

### Scope and review

Before a substantial departure, or another repair round after repeated corrective reviews, have a fresh independent
agent at your model and effort review the request, answers, outline, diff and proposed change, necessity and rejected
simpler alternative. Use this charter.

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

Bound delegates to the agreed outline. Leave unapproved mechanisms out and report dependencies. Decide routine forks
within scope after reassessment. Never log your way into a scope change, weaker guarantee or omission. Continue
independent authorized work. If an unresolved choice needs the maintainer, block per step 10. Never ask anything in
conversation, even optional questions. Put things to know and possible follow-ups in the report.

Use jjstack for a linear stack of small coherent draft PRs from the step-6 main@origin base or this plan’s resumed
stack. Never build on another plan, rebase mid-run, mark ready or merge. Use
`plan/recipe-place-readiness/<nn>-<short-name>` bookmarks. Restructure corrections into their owning commits including
earlier open PRs. Follow root AGENTS.md for commit messages, changelog fragments, documentation and validation. Remove
the covered TODO in the last code PR. Never edit plans/ or website docs pages or screenshot specs. Check the claim and
push records before every bookmark push per step 9.

For every PR require one fresh-context **Opus 5.5 at high effort**. Give it the resolved checkout root, exact range or
bookmark, acceptance criteria and private findings file. Review for general correctness (bugs, unhandled cases, broken
invariants, behavior against this goal), design fit and simpler alternatives, and idiomatic code. Report most severe
first with file, quoted code, defect and smallest fix. Edit nothing and touch no VCS state. Resolve findings before
moving on.

Done when the open stack achieves this goal, every PR has passed its gates and the latest Decisions are satisfied.
Deliver and close separately under steps 11–12. Leave the effort brief, status, direction, decisions, review section and
new TODOs to plan review. In the delivery report reassess what this increment taught us about per-place readiness,
creation and launcher behavior, outstanding agent selection questions and whether to plan Wave 3 alone, include Settings
work or stop.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

Read the linked brief’s Constraints and Wave 2 boundaries, root AGENTS.md and the spec-for results for actual paths and
affected parts. Keep Podman experimental. No later waves, agent installation, new credentials, migration of host
identity or existing CRUD routes, real provider spend or live install work. Update the owning product and module rules,
manifests, enforcement and affected fixtures **in the same PR as each behavior**. Keep shared obligations in the helm
environment contract. Preserve prior history, append confirmed decisions with source and date per R-SMCM7, retire
removed IDs in their owning histories.

Run the step 8 and 11 spec reviews per plans/.agents/executing.md and .agents/spec-compliance-review.md, “Repeating a
review”. Block on any unlisted change needing the maintainer. Verified local text and spec corrections do not restart
ordinary review, scope reassessment or unaffected runtime checks.

### Must honor

- R-48XTJ R-0GR9Q R-H9ZJQ R-C2J4H R-YVY2M keep provider policy exhaustive, wording in environment and environment_ui and
  lifecycle out of the supervisor.
- R-0GZCQ R-KJ5VF R-S6GA7 R-CWTPV R-PPPBX R-3FF5Q keep shared operations consistent, admitted work owned and errors
  visible.
- R-M6SGN R-TPV1Z R-4XR99 R-MB4R4 R-ZFHX4 R-077A8 R-BHGWH R-9C2HG R-ZQ3JT keep independent writers, freshness and direct
  admission. R-1GZ1N R-YYTZ3 R-EGJ9Q R-CXHEN R-25N6W R-DRTZS keep cleanup and import exclusion. R-0KZF5 R-PXP5W R-2AHN9
  R-7VEFW R-TBEXT R-9GKG8 keep build ownership and protection.
- environment R-MAV0X R-R00XY R-XG86S R-8N111, tensorlake R-WNNMX R-3DFT8 R-X4QRJ R-WEF8J R-E7GT6 — “Preserve join ...
  preparation and failure behavior” and “Keep existing CRUD replies” maintain artifact, job, age, provenance and
  interruption semantics.
- environment R-469ZQ R-5ZPB9 R-ST7V9, tensorlake R-4PAYJ R-YY269 — “mixed-provider cleanup” preserves transactional
  exclusion, local refusals, bounded replies, pending-create window and keyless deletion where permitted.
- proto R-MV2BV R-W991D R-NKEZ1 R-H8X3D, supervisor/service R-W6A8Z — “Audit strict decoding” and “Keep port 22
  reserved” retain shared checks, diagnostics, payload limits and bind constraints.
- store R-YDKKK, credentials R-3W8WF, Tensorlake hosts R-CVCVV R-Q9K79 — “scrubbed config round trips” and “preserve ...
  existing hosts” keep installation state out, credential checks in transactions and allocated host recovery intact.
- Tensorlake hosts R-198J4 R-Y8MF7 R-KVEEM R-J3KXK, S R-X40DV, settings/recipes R-TTVXZ — “require valid size on
  Tensorlake-capable saves and uses” keeps size on sandbox surfaces and full embedded editor.
- environment R-8HBF7 R-C01GH R-0GR9Q R-H9ZJQ R-C2J4H, ui_channel R-HV1DK R-W1BBG — “provider I/O in adapters”,
  “exhaustive UI dispatch”, no extra reads or refresh side effects.

- Preserve import opt-ins and live validation. Keep credential metadata separate from values. (R-GTD84, R-XQSR9,
  R-YQD2C, R-ZB1PF, R-TD045, R-K187S, R-C5M7F, R-T1DS6, R-4NBG4)
- Retain transactional reads, provider routes and keyed pushes without implicit work. (R-ZE775, R-RVEBF, R-231M2,
  R-3GXKQ, R-SHJD9, R-EH422, R-YAEY1, R-9V3WW, R-7RSVJ, R-FV7FT)
- Keep old rows readable and configuration transfer atomic and scrubbed. (R-D550Q, R-3F6RH, R-7D4YH, R-CC2S1, R-FZ8NX,
  R-7J8AC)
- Keep unavailable, unsupported and cleanup-only rows, last-checked facts, Retry loading and applicable size units.
  (R-X0WAW, R-88WM4, R-JGP9G, R-S3PE0, R-T3ZJC, R-S2K5X, R-M56KF, R-P2A7C, R-VSMGA, R-B47CD, R-W34RE, R-Q2B1R, R-D499R,
  R-FY4NE, R-8T4SM, R-KRYVV, R-S9FHB)
- Preserve ownership, interrupted jobs, late failures, clean snapshots, lazy preparation, joins and user bases.
  (R-045QW, R-ZK4YA, R-1927H, R-9JRSS, R-ZT96Z, R-0JKHE, R-9ANMT, R-YTTP7, R-EVWJS, R-JDKE0, R-6ZTX0, R-KZRQX, R-E4J94,
  R-11K9E, R-FBT5C, R-R541Y, R-17BB3, R-N4FQN, R-TE2SD, R-YT976, R-VY8PB, R-CWJ7Q, R-H69T6, R-6ECXQ, R-CNX5B, R-Y88XN,
  R-0YRVA, R-APDPJ)
- Keep template authoring distinct from launch, retain strict saves and compatible reads, and preserve embedded editor
  focus. (R-W2PMD, R-2D97P, R-B0KFE, R-RHA5A, R-JWW47, R-FDPRD, R-XD598, R-VF8M8, R-5MTN3, R-59V36, R-X423Y, R-PQZHY,
  R-H800G, R-51HMW, R-5YFKT, R-818J3, R-80DKA, R-JS8ZS)
- Keep legacy conversions, job exclusions, both editor hosts and the separation of stored ownership from availability.
  (R-A4RH6, R-SJ36M, R-BXNWF, R-NHFCJ, R-4H0W7, R-H6N07, R-VZESP, R-Y7AMH, R-XRPMG, R-NFSX3, R-VBYPY, R-1Q83D, R-3SH20,
  R-B3VGA, R-BB9ZC, R-1FPMZ, R-88QNM, R-FXS85, R-TXBF3)
- Preserve provenance, the previous usable artifact pair, modal focus and preflight before agent approval. (R-327ED,
  R-REK0H, R-JKZ38, R-CFVNN, R-31EF2, R-EC0HD, R-S6JK2, R-RBT5F, R-WNTDZ, R-KR9GC, R-R6TZG, R-97RYH, R-64YSH, R-TQM8X)
- R-7Y32C R-KF51V R-2XF7D R-8A4M7 R-CNTV1 R-EKE6Y keep keyed visibility, existing probes, capture consent and late
  failure reporting.
- R-KT45S R-BN9KY R-569FE R-RCF9H R-X654M R-9TEP1 preserve agent authority, secret handling and outbound boundaries.
- R-SHJD9 R-7RSVJ R-FV7FT R-6XCCZ R-G39MG R-K9Q1A R-6667Z R-Y967T R-N7GHQ R-T7TZV preserve pushed state, refusals and
  responsive unrelated operations.
- R-W79B6 R-SQ5AE keep configuration portable and imports exclusive.

### Must change

#### Edits following from settled behavior

Apply each edit with the corresponding implementation step. Current summaries identify the baseline. Keep inherited
edits from prerequisite plans and align details and enforcement.

- R-Y8CT1 currently “The recipe-place projection qualifies provider availability with recipe state and active jobs,
  keeping a refusal apart from build failure and freshness.” Append “The helm pushes typed details keyed by immutable
  recipe name and place, including places without a host. Catalog replies derive the same facts from that projection.”
- R-KHSX4 currently “Recipe deletion attempts every installed provider; failures keep their records.” Append “A cleanup
  refusal names the providers whose resources remain.”
- R-QHE1M currently “`ensure_prepared_snapshot` is the one entry point for consumers: it ensures the built layer, joins
  a running preparation and rechecks freshness after it.” Replace the summary with “Add may ensure a missing built
  layer. A session launch requires it already built. Both join an active preparation and recheck freshness afterward.”
  Replace “The consumers are Add and later ones.” with “Losing the source during a session launch does not authorize a
  build (R-8N38Y).”
- R-BDE4P currently “A recipe has a base, optional Ubuntu packages, Claude Code and Codex auth choices, an optional
  named GitHub token and outbound tunnels; its size applies only to Tensorlake.” Replace “its size applies only to
  Tensorlake” with “Tensorlake-capable bases require a valid size. A container-only recipe may omit size or keep a valid
  dormant size, which Podman ignores.”
- R-RK2HF currently “The recipe editor keeps Name, Size, Software, Tunnels, GitHub and Agents in separate cards; Size is
  for Tensorlake sandboxes (layout in detail).” Replace the summary with “The editor keeps Name, Software, Tunnels,
  GitHub and Agents in separate cards. Show the separate Size card only for Tensorlake-capable bases. Restore the saved
  size or editable defaults when switching back.” Keep grid and units where applicable.
- R-5S7YT currently “Successful recipe writes bump the invalidation feed, and the Settings list re-reads on each
  notice.” Replace the invalidation sentence with “Successful recipe writes bump the invalidation feed. Settings reads
  the updated catalog and place state from the UI channel’s pushed collections.”
- R-G6YCY currently “Deleting a recipe first cancels its build and deletes its builder and snapshots; if any of that is
  refused or a recent build sandbox may still appear, the recipe stays with the reason.” Append “Attribute remaining
  cleanup to its provider.” Replace the detail sentence starting “If Tensorlake refuses any of that” with “If cleanup
  fails, name the provider or providers with work left and keep the recipe with the reason for retry. Keep it too if a
  build sandbox requested within the last 15 minutes may still appear.”
- New helm environment contract (no current rule). Only bases supporting Tensorlake require a valid size. Container-only
  recipes may omit it. Preserve dormant values and existing host allocations across base changes. A cleanup refusal
  identifies all providers with unresolved resources, including at the final deletion check. Late failures follow
  R-KF51V.
- New proto contract (no current rule). Save, read and bundle validation agree on size applicability. Any supplied size
  meets existing bounds. A missing size is valid only for a container-only base. The helm publishes readiness per
  immutable recipe name and place, including places without a host. Provider details drive the same status and actions
  wherever shown. Retained catalog build and preparation fields derive from this projection.

- R-X40DV currently “After New sandbox, Recipe lists options with cube mark and size; no snapshot, no API key or no
  readable SSH key disables a recipe.” Append “Size is shown only for Tensorlake-capable bases. A container-only recipe
  stays unavailable with its reason and no size.” Qualify any corresponding size detail and carry this through later
  Build and label edits.
- R-QRKZW currently “Help under Name distinguishes the host name from the generated `farhelm-host-…` sandbox name;
  Recipe shows the recipe's size, base, package and tunnel counts.” Append “Size is shown only for Tensorlake-capable
  bases. A container-only recipe stays unavailable with its reason and no size.” Qualify any corresponding size detail
  and carry this through later Build and label edits.

### Concern checks

- R-3BX7G no supervisor protocol change. Update GUI and helm recipe types and fixtures together.
- R-ZM4W8 yes. Both store contracts, settings-and-preferences and durability-and-upgrades govern compatible reads,
  scrubbed transfers and restart behavior. Keep dormant sizes.
- R-6D400 and R-QMPWJ no. No terminal host handshake, stream, adoption, retained executable or conversation change.
  R-RDJKN and R-C5698 no installer, updater, packaging, feedback or release changes. No CLI or agent terminal interface
  changes.
- No new authority. Preserve cleanup and import guards. See security R-XJC7V R-QC2AG R-XYM7C and
  environments-credentials. No new destination, credential flow or branch outside the provider or harness maps.

## Release note

No release note needed.
