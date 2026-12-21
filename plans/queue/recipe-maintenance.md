# Maintain saved recipes

## Request

**Wave 2: reduce recipe maintenance friction.** Address immutable recipe names (display label or explicit retirement
before changing keys referenced by hosts/templates/credentials), deletion blocked by referencing or suspended sandboxes
(preserving transactional credential safety on Resume), and disk shrinks below an existing snapshot size failing until a
manual snapshot rebuild. Effort: `efforts/disposable-environments-and-tensorlake-v1.md`.

Wait for `recipe-place-readiness.md` and `launcher-recipe-build.md` to land.

## Maintainer decisions

Use editable labels beside fixed names. Show known hosts before Delete and every referencing host on refusal. The
preview helps before a click but can lag. Save first and reveal Rebuild separately so Save never spends money.

## Implementation outline and acceptance

After recipe-place-readiness and launcher-recipe-build. Add an optional editable display label in the shared recipe
editor and list and recipe choices in Add host and New sandbox. Keep immutable name visible beside it and use only the
name for identity, references, commands and approvals. Blank clears. Support duplicate labels and old rows, validate
bounded single-line display text and preserve it through config export/import. Keep live resources, build identity,
credentials and template keys unaffected by cosmetic edits.

Keep deletion refused for any referencing host, including suspended and session-owned. Show the known hosts in advance
and every blocking host on refusal and how to find them in Hosts, never delete them from the recipe or detach
credentials. Preserve the transaction check and race safety on Resume. When reducing disk below a recorded snapshot,
explain before save that new creations need a rebuild. After save offer explicit billed Rebuild snapshot from the
existing row, with retry and progress. Preserve larger snapshot until successful replacement and existing host disks,
keep refusal until compatible. No automatic rebuild or change to current hosts. Test labels, old bundles, suspended and
racing deletes, missing API key, failure and successful smaller rebuild. Update catalog/editor and disk warning rules
with each behavior. Use existing pushed host targets as advisory before Delete, guide to Hosts and show the complete
list on refusal. Show actual disk sizes before save, reveal the existing remedy after normal save and surface mismatch
before creation in Add, launcher and shortcuts. Recheck compatibility after joined builds. Keep immutable keys on
templates, host labels and approval surfaces. Reuse defaulted spec_json and strict request decoder, reject control
characters, cap label at 64 Unicode scalar values.

Reuse EnvironmentHostView.target for the preview. Extend hosts_using_recipe with the same predicate at early admission
and in the final transaction. Return identities and safe names from the refusing read, including offline, suspended and
unfinished hosts. Show all of them even if the preview was empty. Keep early refusal ahead of cancellation and cleanup.
Test both checks with a racing registration, long lists, stale previews and unknown hosts. Keep HTTP refusal distinct
from capture consent and late cleanup errors. No cascade. Reject line and paragraph separators, safely render
bidirectional labels and test exact targeting. Pin label rules in applicable settings and launcher manifests.

## Execution

First confirm the nearest Git worktree or jj workspace containing the session directory has a remote for scode/farhelm.
A Git file counts. If it fails, stop before writing anything, including the log. Require a session in the right
checkout, never fall through to an enclosing one.

Follow plans/AGENTS.md and the executor reading list. After claiming and fetching the goal and Decisions per
plans/.agents/executing.md step 5, resolve the working log as log.md in the directory printed by
`cargo xtask records path plan/recipe-maintenance`. Invoke agent-resumeable with its resolved absolute path. Missing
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
`farhelm-plan-recipe-maintenance-watchdog.json` in the executing checkout’s parent outside records. Reconcile a fresh
predecessor by logged handles or its recorded sampler pid before starting yours. Log handles, delivery method, paths and
state at handoff. Watch checkout, home, system temp, status directory and session scratch with repeated --path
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
stack. Never build on another plan, rebase mid-run, mark ready or merge. Use `plan/recipe-maintenance/<nn>-<short-name>`
bookmarks. Restructure corrections into their owning commits including earlier open PRs. Follow root AGENTS.md for
commit messages, changelog fragments, documentation and validation. Remove the covered TODO in the last code PR. Never
edit plans/ or website docs pages or screenshot specs. Check the claim and push records before every bookmark push per
step 9.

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
- R-CXHEN R-99W16 R-ZQ3JT R-2665F R-DKE2D R-V9QJ4 R-8G4EZ R-7VEFW protect deletion and source identity. R-K187S R-CZ971
  R-JABXZ R-4Z3DG R-XT92Q R-42X20 keep secret resolution and transactional checks. R-TCEW9 R-KZRQX R-4PAYJ preserve
  capture confirmation and late refusals.
- Sandbox sessions R-9V9W1 R-HD03Q R-43XN2 R-SM6K2 R-QFTN1, proto R-8STPK, environment R-1FPMZ — “use only the name for
  identity” preserves labels on hosts, launch action, builder namespace and stored intent.
- environment R-5ZPB9 R-469ZQ R-ST7V9, credentials R-3W8WF, Tensorlake hosts R-CVCVV R-8ZHNE — “complete refusal list”
  keeps transactional protection, delivery on Resume and explicit host deletion.
- Tensorlake hosts R-5NZCP R-Q9K79, tensorlake R-WEF8J R-327ED, proto R-NKEZ1 — “Recheck compatibility after joined
  builds” and “Keep immutable keys” preserve frozen provenance, old installations and explicit Rebuild.
- store R-YDKKK, proto R-W991D R-H8X3D R-5S7YT — “defaulted spec_json and strict request decoder” keep labels portable,
  bounded and pushed without exporting runtime state.

- Retain credential usage guards and import opt-ins. Escape host names and refuse impossible launches before the agent
  card. (R-CQFT2, R-GTD84, R-XQSR9, R-07RYQ, R-TQM8X)
- Keep labels portable without secrets, preserve old rows, push whole entries and keep approved identities stable.
  (R-3F6RH, R-D550Q, R-YQD2C, R-7D4YH, R-CC2S1, R-FZ8NX, R-7J8AC, R-ZE775, R-YAEY1, R-EH422, R-6XCCZ, R-6CE4M)
- Keep editor questions, replacement safety, import validation and exact template references. (R-NHFCJ, R-W34RE,
  R-7Y32C, R-H6N07, R-VZESP, R-Y7AMH, R-XRPMG, R-NFSX3, R-VBYPY, R-M56KF, R-045QW, R-1927H, R-9JRSS, R-ZT96Z, R-8T4SM,
  R-G6YCY, R-KF51V, R-6ZTX0, R-MV2BV, R-T1DS6, R-X423Y, R-5YFKT, R-82KPV, R-RHA5A, R-JWW47, R-3YMM2, R-B9RH8)
- Preserve draft guards, safe host text, early and final checks and independent freshness and disk compatibility.
  (R-TTVXZ, R-A0269, R-4ZHP5, R-2JC9M, R-2743Q, R-7HPJ6, R-T2QB1, R-NR1D5, R-818J3, R-67WK1, R-7P3DR, R-ZTSHZ, R-BHA03,
  R-3K9DF, R-V21EK, R-R6TZG, R-RBT5F, R-MSEN9, R-FXS85, R-APDPJ, R-G5AX6, R-R541Y, R-B47CD, R-VSMGA)
- Direct users to Hosts without opening it automatically. Preserve credentials and recheck the joined artifact.
  (R-TK8NV, R-9H90D, R-2TAVV, R-BB9ZC, R-68T9A, R-XMES4)
- Preserve shared shortcut dispatch, bounded replies, recovery, preflight and accessible long lists. (R-JAC03, R-12PKE,
  R-ATB8Q, R-PTJQY, R-Y78T9, R-ESBSE, R-KANNM, R-DBAH9, R-QR5S8, R-RH01T, R-AZKKN, R-Q9RWS, R-YJGJ9, R-WNTDZ, R-2805S,
  R-G9KB0, R-NX2GG, R-YT23K, R-RY5HT, R-1ASHS, R-JC44E, R-2SENP, R-VZRF9, R-GHTWC, R-V8Z4G, R-PQX7A, R-7KPFS, R-MH2DV,
  R-NJES0)
- R-9E7MH keeps recent setup identity.
- R-KT45S R-BN9KY R-569FE R-RCF9H R-X654M R-9TEP1 preserve agent authority, secret handling and outbound boundaries.
- R-SHJD9 R-7RSVJ R-FV7FT R-6XCCZ R-G39MG R-K9Q1A R-6667Z R-Y967T R-N7GHQ R-T7TZV preserve pushed state, refusals and
  responsive unrelated operations.
- R-W79B6 R-SQ5AE keep configuration portable and imports exclusive.

### Must change

#### Edits following from settled behavior

Apply each edit with the corresponding implementation step. Current summaries identify the baseline. Keep inherited
edits from prerequisite plans and align details and enforcement.

- New environments-recipes and helm environment rules (no current rule). An optional editable display label appears
  beside the immutable name in the editor, recipe list and Add host and New sandbox choices. Labels may repeat. Blank
  clears the label. Only the name identifies the recipe, including in references and approvals. Labels survive
  configuration transfer and do not affect artifacts or existing hosts.
- New proto rule (no current rule). Labels are single-line text of at most 64 Unicode scalar values without control
  characters or line or paragraph separators. Omission on old rows means no label.
- R-M101V currently “Recipe names are lowercase letters, digits and hyphens (start with a letter, no trailing hyphen,
  ≤32 chars) and never change; duplicates and deleting in-use recipes are refused.” Append “Before Delete, show known
  referencing hosts and how to find them in Hosts. This preview is advisory. Any host reference blocks deletion,
  including suspended and session-owned hosts. On an in-use refusal show every blocking host from that check.”
- New helm environment refusal contract (no current rule). At either in-use check, a timely refusal returns HTTP 409
  with every referencing host from that read. After the 20-second reply bound, retain the recipe and log the failure
  under R-4PAYJ and R-KF51V. A retry checks references afresh.
- Pin the new label rule in helm store for configuration transfer and R-1Q83D in launcher and launcher/launch wherever
  new creation and shortcuts evaluate the disk blocker.
- R-1Q83D currently “The recipe row warns when the base or packages changed since the build, and when the disk is now
  smaller than the snapshot's.” Append “Before saving a smaller disk than the built snapshot needs, show both sizes and
  explain that new sandboxes require a compatible snapshot or a larger disk. After save, offer the explicit billed
  rebuild or retry in the recipe list. Surface the mismatch before new creation, including shortcuts, and check again
  after joining a build.”
- R-P2A7C currently “The recipe row shows preparation status below built-snapshot status: Ready (with age, version,
  24-hour policy), preparing, stale reason, or failure/interruption with retry explanation.” Append “If the built
  snapshot exceeds the selected disk, show the disk blocker instead of promising readiness or automatic retry on the
  next creation.” Qualify Ready and next-use detail with “when the snapshot fits”.
- R-Y8CT1 currently “The recipe-place projection qualifies provider availability with recipe state and active jobs,
  keeping a refusal apart from build failure and freshness.” Append after readiness changes “Report a snapshot larger
  than the proposed disk as incompatible for new creations, independently of freshness.”
- R-QRKZW currently “Help under Name distinguishes the host name from the generated `farhelm-host-…` sandbox name;
  Recipe shows the recipe's size, base, package and tunnel counts.” Append after prior plans “Recipe choices show the
  optional display label alongside the immutable name. Before new creation, flag a disk smaller than the snapshot and
  point to Rebuild snapshot.”
- R-X40DV currently “After New sandbox, Recipe lists options with cube mark and size; no snapshot, no API key or no
  readable SSH key disables a recipe.” Append after prior plans “Recipe choices show the optional display label
  alongside the immutable name. Before new creation, flag a disk smaller than the snapshot and point to Rebuild
  snapshot.”

### Concern checks

- R-3BX7G no supervisor protocol change. Co-change the GUI and helm label and in-use HTTP reply fixtures.
- R-ZM4W8 yes. Both store contracts, settings-and-preferences and durability-and-upgrades govern compatible reads,
  scrubbed transfers and restart behavior. Default missing labels.
- R-6D400 and R-QMPWJ no. No terminal host handshake, stream, adoption, retained executable or conversation change.
  R-RDJKN and R-C5698 no installer, updater, packaging, feedback or release changes. No CLI or agent terminal interface
  changes.
- No new authority. Preserve deletion and Resume credential checks. See security R-XJC7V R-QC2AG R-XYM7C and
  environments-credentials. No new destination, credential flow or branch outside the provider or harness maps.

## Release note

No release note needed.
