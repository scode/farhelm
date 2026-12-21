# Build from the launcher

## Request

**Wave 2: handle unbuilt recipes and surface Prepare progress in the session launcher.** Stop disabling newly saved
unbuilt recipes in the session launcher with no inline Build action or link to Recipes, and eliminate or surface the
two-stage Build plus hidden ~1-minute Prepare stall (on first launch, after >24 h, or after a Farhelm update) while
keeping Prepare provider-internal in the shared model. Effort: `efforts/disposable-environments-and-tensorlake-v1.md`.

Wait for `sandbox-create-flows.md` to land.

## Maintainer decisions

Allow explicit billed Build and Retry in New sandbox. Preserve the draft throughout. Show a separate step and elapsed
time for setup, explaining why another wait can follow a successful build.

## Implementation outline and acceptance

After sandbox-create-flows. Keep a missing snapshot unlaunchable and offer a separate Build snapshot action by the
disabled recipe in New sandbox, with a billing warning, saved API and readable SSH key requirements, registration
guidance and a path to Recipes if blocked. Explicit click starts or joins the existing Settings build using the same
operation, errors, Retry and status. Never auto-launch or auto-select a different target. Preserve the draft, refresh
readiness on completion, guard stale or late replies and let the user choose and launch with ordinary fresh
confirmation. Leaving the dialog does not cancel work. No automatic build from Enter on Launch, templates, Clone or
agent requests.

Explain the possible extra billed wait before launch, using projected work. Verify actual Tensorlake progress reaches
the existing pill with step, elapsed time and readable, accessible explanation for first use, over 24 hours or an
update. Fix any clipping or missing propagation there. Keep Prepare provider-internal, no new action, transport or
timer. Update recipe row and progress rules alongside changes. Test missing, running, failed, blocked, ready, stale and
dismissed cases including concurrent Settings work and keyboard navigation. Show the active preparation step's escaped
message alongside the reason through ProgressPill, including when no place host is present. Correct stale Settings
navigation guidance. Keep Build separate from recipe selection and never invoke it on implicit submit.

Share billing warning, saved API and readable SSH key checks, registration guidance, operation key, busy state, failure,
progress and Retry in Settings and the launcher. No key creation or registration probe. Check missing-only intent and
shown recipe at helm admission so a stale press never buys Rebuild. Test against Settings finishing first. Keep template
authoring free of Build. Pin R-VBYPY and R-045QW in launcher and R-07RYQ and applicable R-R541Y in launcher/launch where
needed. Declare dependencies on the actual common owner.

## Execution

First confirm the nearest Git worktree or jj workspace containing the session directory has a remote for scode/farhelm.
A Git file counts. If it fails, stop before writing anything, including the log. Require a session in the right
checkout, never fall through to an enclosing one.

Follow plans/AGENTS.md and the executor reading list. After claiming and fetching the goal and Decisions per
plans/.agents/executing.md step 5, resolve the working log as log.md in the directory printed by
`cargo xtask records path plan/launcher-recipe-build`. Invoke agent-resumeable with its resolved absolute path. Missing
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
`farhelm-plan-launcher-recipe-build-watchdog.json` in the executing checkout’s parent outside records. Reconcile a fresh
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
stack. Never build on another plan, rebase mid-run, mark ready or merge. Use
`plan/launcher-recipe-build/<nn>-<short-name>` bookmarks. Restructure corrections into their owning commits including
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
- R-YNKQ8 R-G9KB0 R-9K1CK R-R6TZG R-FSJA7 preserve keyboard access and progress without stealing focus. R-H5J19 R-PXP5W
  R-0KZF5 R-4GSEC R-BB9ZC keep billing and build ownership.
- Sandbox sessions R-8N38Y R-DHHS2 R-H5QV0 R-EDWSR, environment R-428V4 R-HMWNP — “No automatic build ... templates,
  Clone or agent requests” keeps the SSH note, separate Build, independent launch approval and server ownership.
- Sandbox sessions R-43XN2 R-QFTN1 R-9Y3T0 R-SM6K2 — “Never auto-launch or auto-select a different target” keeps
  remembered intent.
- Tensorlake hosts R-J3KXK, tensorlake R-327ED R-JKZ38 R-E7GT6, environment R-R00XY — “existing Settings build ... Retry
  and status” preserves join, failures, interruption and strict age/version/source rules.
- GUI store R-1ASHS R-6HJWY R-51X61, components R-1A6DV R-EC8PY R-PPBCM R-NJES0 R-7KPFS — “guard stale or late replies”
  and “Keep Build separate” require an independently focusable control, shared operation, escaped progress and no
  implicit billing.

- Quote the key safely, keep secrets off preparers, preserve custom authentication, the display-only pill and shortcut
  path. (R-V15DJ, R-JABXZ, R-DADGY, R-38S1R, R-S3PJN, R-FQ0R9, R-RH01T)
- Use keyed pushes, never infer readiness from acceptance and keep other work responsive. (R-BN9KY, R-G39MG, R-ZE775,
  R-7RSVJ, R-HV1DK, R-W1BBG, R-6XCCZ, R-898GY, R-FV7FT, R-6667Z, R-5BEXS, R-VQ08N, R-8X4TX, R-N7GHQ, R-T7TZV)
- Preserve prerequisites, lazy renewal, deliberate activation and shared operation state. Local key presence proves no
  registration. (R-M56KF, R-1927H, R-ZK4YA, R-XSY62, R-C9QCN, R-6ZTX0, R-N4FQN, R-75P3H, R-W2PMD, R-RHA5A, R-JWW47,
  R-S5F31, R-RJXW9, R-89C82, R-GRJYD, R-A646P, R-E3V4R, R-169ME, R-YPHS5, R-9RDJC, R-12PKE, R-NX2GG, R-YDC47, R-J5DDH,
  R-DT3YT, R-TS3VJ, R-2TZ5M, R-1ZM6T, R-RY5HT, R-H800G, R-818J3, R-NR1D5)
- Keep the action accessible and separate, preserve Podman progress and leave launch history unchanged. (R-T05PQ,
  R-43P5B, R-SCPF4, R-BHA03, R-V21EK, R-N9C6S, R-95RYK, R-4J7VJ, R-SWD0C, R-RBT5F, R-WNTDZ, R-D499R, R-88WM4, R-0JKHE,
  R-17BB3, R-B47CD, R-6ECXQ, R-QXVGM, R-ZVB57, R-WF938, R-0S4WZ, R-DA72H)
- Carry accepted work through dismissal, reject stale callbacks and preserve draft focus, caret and ordinary Enter
  behavior. (R-74FT7, R-JXQ38, R-TP5EW, R-E2H8W, R-E830M, R-97RYH, R-KD04V, R-2N7QS, R-JC44E, R-2SENP, R-97TAW, R-PFA82,
  R-P2EH0, R-QH32R, R-JM7S7, R-KR9GC, R-DK175, R-FD7CR, R-YPT41)
- Keep shortcut recovery, pill placement, preflight before agent approval and provider boot checks. (R-Y78T9, R-ESBSE,
  R-JAC03, R-PTJQY, R-KANNM, R-DBAH9, R-9H90D, R-QR5S8, R-V4P1S, R-JEQ5E, R-8WQ97, R-003Z9, R-4DZPF, R-TQM8X, R-G5B1P,
  R-4ABD7, R-VVXMD, R-1QQ4J, R-J8T4P, R-GWV9V, R-3GXKQ)
- R-VBYPY R-045QW R-3SH20 R-778KG R-0QNVS R-6JJR1 keep explicit supported builds, joining, Podman progress and shared
  clocks.
- R-KT45S R-BN9KY R-569FE R-RCF9H R-X654M R-9TEP1 preserve agent authority, secret handling and outbound boundaries.
- R-SHJD9 R-7RSVJ R-FV7FT R-6XCCZ R-G39MG R-K9Q1A R-6667Z R-Y967T R-N7GHQ R-T7TZV preserve pushed state, refusals and
  responsive unrelated operations.

### Must change

The maintainer approved the following wording on 2026-12-21. Preserve unchanged clauses and enforcement. The baseline
precedes dependent plans. Compose later additions with earlier edits.

#### R-X40DV

Current

> Summary: After New sandbox, Recipe lists options with cube mark and size; no snapshot, no API key or no readable SSH
> key disables a recipe.
>
> ### R-X40DV: Choosing a recipe
>
> After **New sandbox** is chosen in the host picker, Recipe lists its options with a cube mark and CPU and memory size.
> A recipe without a built snapshot is disabled with **No snapshot yet**. A missing API key, or an absent or unreadable
> local Farhelm SSH key, also disables it.

Approved

> Summary: After New sandbox, Recipe lists options with cube mark and size; no snapshot, no API key or no readable SSH
> key disables a recipe. For a missing snapshot, a separate Build snapshot or Retry action warns about billing, requires
> the saved API key and readable SSH key, and starts or joins the Settings operation only on explicit activation. Show
> the same progress, failure and Retry, with a path to Recipes when blocked. Never build on implicit submission, change
> the target or launch on completion.
>
> ### R-X40DV: Choosing a recipe
>
> After **New sandbox** is chosen in the host picker, Recipe lists its options with a cube mark and CPU and memory size.
> A recipe without a built snapshot is disabled with **No snapshot yet**. A missing API key, or an absent or unreadable
> local Farhelm SSH key, also disables it. Leaving the dialog keeps the work running. Refresh readiness without
> replacing the draft. If another build finished first, refresh instead of rebuilding. Check this at admission.

#### R-327ED

Current

> Summary: `POST /api/tensorlake/recipes/{name}/build` starts or joins a build and answers 202 with the view; 400
> without API key or ssh key, 409 while deleting or while a configuration import holds recipe admission closed
> (R-DRTZS).
>
> ### R-327ED: The build route
>
> `crates/farhelm-helm/src/tensorlake/build.rs` builds every recipe's snapshot.

Approved

> Summary: `POST /api/tensorlake/recipes/{name}/build` starts or joins a build and answers 202 with the view; 400
> without API key or ssh key, 409 while deleting or while a configuration import holds recipe admission closed
> (R-DRTZS). A build requested only for a missing snapshot may join an active build. If the snapshot is already built at
> admission, return current state without starting another build. Explicit Rebuild remains separate.
>
> ### R-327ED: The build route
>
> `crates/farhelm-helm/src/tensorlake/build.rs` builds every recipe's snapshot.

#### Edits following from settled behavior

Apply each edit with the corresponding implementation step. Current summaries identify the baseline. Keep inherited
edits from prerequisite plans and align details and enforcement.

- R-B0KFE currently “New sandbox shows Recipe with its built-snapshot and account prerequisites below; recipes the
  selected provider cannot support are disabled with a reason.” Append “Beside a supported recipe missing its snapshot,
  offer a separate billed Build snapshot or Retry action with Settings’ prerequisites, shared progress, refusal and
  route to Recipes. Keep launch unavailable. Building never selects or launches a recipe.” Detail addition “Join
  matching ongoing work and refresh when it finishes. Never turn a stale Build into Rebuild. Keep the draft and let
  accepted work finish if the launcher closes.”
- R-E733N currently “After about two seconds pending, a non-interactive pill shows Launching/Restarting/Replacing, host,
  elapsed seconds and session name.” Append “For a new environment with live provisioning progress, show its step,
  elapsed seconds and any waiting explanation instead, including places without a host.” Add detail “Use the accepted
  run’s progress (R-XVXMX, R-778KG). Expose the escaped step and explanation to assistive technology without announcing
  every tick.”
- R-XVXMX currently “Sandbox launch progress names Preparing, Creating a sandbox, Starting Farhelm in the sandbox, then
  session launch, each with elapsed time; no placeholder session is shown.” Append “The active preparation step shows
  its message and reason accessibly even without a place host.” Replace “with the first-launch, 24-hour or update
  explanation” with “with the escaped step message and the first-use, rebuild, age over 24 hours or version-change
  explanation”.
- New environments-recipes rule beside R-VBYPY (no current rule). For a supported recipe missing its snapshot, New
  sandbox keeps selection disabled and offers a separate, explicitly invoked billed Build snapshot or Retry with the
  same checks, operation and status as Settings. Show the remedy when blocked. A build neither selects a target nor
  launches.

- In the approved R-327ED detail, correct the inherited phrase “builds every recipe's snapshot” to “builds snapshots
  only for Tensorlake-capable bases (R-M56KF).” Keep the prior R-X40DV qualification for inapplicable size. Pin the new
  environments-recipes Build rule alongside R-VBYPY and R-045QW in launcher.

### Concern checks

- R-3BX7G no supervisor protocol change. Carry missing-only intent on the GUI and helm build route.
- R-ZM4W8 no new persistent state or restart dependency. Retain current recovery and import checks.
- R-6D400 and R-QMPWJ no. No terminal host handshake, stream, adoption, retained executable or conversation change.
  R-RDJKN and R-C5698 no installer, updater, packaging, feedback or release changes. No CLI or agent terminal interface
  changes.
- Yes to explicit spending from a new control. See security R-XJC7V R-QC2AG R-XYM7C and environments-credentials. No new
  destination, credential flow or branch outside the provider or harness maps.

## Release note

No release note needed.
