# Confirm billed work

## Request

**Wave 2: provider-neutral creation consent and proposed-work projection.** Move billed-create consent and proposed-work
projection ahead of Wave 2 UX changes. Project proposed work for `(recipe, place, ownership)` (prerequisites, needed
build or prepare, billing, applicable resources, confirmation), keep account reads and skip authorization with the
provider rather than passing `tensorlake::Settings` through shared signatures, bind consent to the disclosed work at
admission, and preserve the launcher's stale-skip guard and separate agent approvals. Effort:
`efforts/disposable-environments-and-tensorlake-v1.md`.

Wait for `recipe-place-readiness.md` to land.

## Maintainer decisions

Use the displayed resource limits, including a ceiling on preparation disk, and recheck skips. The estimate can change.
A 20 GB source becoming 30 GB fits a 40 GB offer. A 50 GB source does not. This is not a cap on elapsed time or dollars.
Show the limit and possible charges before acceptance. Preserve the December 13 stale-skip protection.

## Implementation outline and acceptance

After recipe-place-readiness. Extend the shared recipe/place view with a provider-owned projection for each supported
ownership mode. Use local facts only. Separate prerequisites, current build and preparation estimates from what the user
authorizes (recipe key, place, ownership, billed work including conditional preparation, applicable CPU, memory and
disk, whether a missing build is permitted). Do not expose secrets. Keep settings reads and skip decisions in provider
code. Reuse the existing creation question and one-use Add offers. Tell users about possible billed preparation even
when a fresh snapshot may avoid it. No change to who can approve.

Carry the answered facts on confirmed session creation, retaining confirmed size. At admission check the definition used
for registration and provider work, refuse missing or mismatched scope before registration or charges, preserve the
draft and ask afresh. An unconfirmed skip sends no size. Recheck skip against current provider policy before accepting
skipped session, Add or setup rerun. Distinguish answered versus skipped offers explicitly at start_add. Keep the
one-use launcher skip bound to its attempt and preserve both rerun checks. Keep Add's frozen recipe, generated name,
recovery facts and plan expiry. Revalidate eligibility, not equality with later catalog edits. Preparation becoming
necessary inside the disclosed scope remains allowed. Never widen a build permission on a cache miss. Keep arbitrary
agent requests out of the user route, maintaining the distinct internal approved origin and existing approval card,
place pin and checks. Preserve Podman's unbilled path. Test stale, missing, replayed and forged answers, skip
revocation, changed catalog, expiring preparation and concurrent registration/deletion with no unauthorized effects.
Co-change approval and admission rules and API fixtures with each path. Reuse provider-wide availability even for zero
recipes. No catalog refresh replenishes a spent skip. Keep scope fixed through use and recheck actual prerequisites,
retain conditional preparation if freshness expires.

In sessions/sandbox.rs and provisioning/tensorlake_add.rs check the real source before each billed preparation, even
after joins and replacements. Keep the attempt bound through use. Separate stale or malformed scope tests from
authentication. No exactly-once session guarantee or new token service. Add the surviving launcher/launch dependency on
GUI store.

## Execution

First confirm the nearest Git worktree or jj workspace containing the session directory has a remote for scode/farhelm.
A Git file counts. If it fails, stop before writing anything, including the log. Require a session in the right
checkout, never fall through to an enclosing one.

Follow plans/AGENTS.md and the executor reading list. After claiming and fetching the goal and Decisions per
plans/.agents/executing.md step 5, resolve the working log as log.md in the directory printed by
`cargo xtask records path plan/environment-create-consent`. Invoke agent-resumeable with its resolved absolute path.
Missing means fresh. Otherwise read all of it, reconcile with actual history, open PRs and Decisions and resume via
steps 6–7. Follow plans/.agents/outside-files.md for record pushes. Keep a scannable DECISION entry for each
consequential choice, alternatives and reason.

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. Block on an existing
conflicting mode. No weaker model or lower effort for implementation. Consider native agents at your own model and
effort where useful, isolating concurrent writers in separate workspaces. You own integration and the stack. Use
scode-harness-shellout for unavailable native models. The reviews required by plans/AGENTS.md (resume check, cold reads,
spec and final user-facing text reviews) and the pinned PR reviewer are exempt and keep their own requirements.

### Watchdog

Immediately after the resume protocol, before delegation, resolve the installed scode-build-goal skill’s
scripts/watchdog with realpath. Follow its Resource watchdog instructions in full. Keep
`farhelm-plan-environment-create-consent-watchdog.json` in the executing checkout’s parent outside records. Reconcile a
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
`plan/environment-create-consent/<nn>-<short-name>` bookmarks. Restructure corrections into their owning commits
including earlier open PRs. Follow root AGENTS.md for commit messages, changelog fragments, documentation and
validation. Remove the covered TODO in the last code PR. Never edit plans/ or website docs pages or screenshot specs.
Check the claim and push records before every bookmark push per step 9.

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
- R-KT45S R-KC3RE R-716X2 R-4DZPF R-GHTWC R-VC2HW R-003Z9 R-KEW1Q R-9C0RS R-4M20R R-DYWG3 R-YQABS R-RQJ4A preserve
  agent-only approval provenance and checks. R-4XR99 R-GD1VE R-AM4NQ keep admission independent of projection.
- Sandbox sessions R-8N38Y, Tensorlake hosts R-5NZCP — “Never widen a build permission” preserves Add build/join and no
  automatic session build.
- Sandbox sessions R-H5QV0, agent_requests R-5A0QJ R-TQM8X R-XRQAT — “distinct internal approved origin” keeps
  preflight, separate direct Allow and placement.
- Sandbox sessions R-708AY, tensorlake R-DMA03 — “before registration or charges” keeps ownership ahead of billing.
- Sandbox sessions R-KGN2Y, environment R-428V4, Tensorlake hosts R-RAVMJ — “recheck actual prerequisites” and “Do not
  expose secrets” preserve keys, snapshot and connection requirements.
- Tensorlake hosts R-7QNC4 R-Q9K79 R-TCJM8, provisioning R-FPR86, tensorlake R-E9DEE R-A55N7 R-VH3G7 — “Keep Add's
  frozen recipe, generated name, recovery facts and plan expiry” and both checks preserve one-use admission, saved skip
  only, lifecycle and lazy refresh.
- launcher/launch R-G1BPM R-EPZTY R-RH01T — “retaining confirmed size” and “skip sends no size” keep displayed facts and
  quick-launch path.
- environment R-74FT7 R-55JHY R-HGDWZ R-VMK55 — “refuse missing or mismatched scope before registration” keeps dedicated
  create, ordinary preflight refusal, 202 only on admission. Testing replay does not grant exactly-once session
  creation.
- environment R-0GR9Q R-H9ZJQ R-C2J4H, ui_channel R-HV1DK R-W1BBG — “Use local facts only” and provider-owned decisions.
  Never start work on read or rely on a time-stale projection.

- Keep approved checkout trust and raw targets. Resolve credentials by name at delivery. Keep secrets off preparers and
  out of diagnostics. (R-F2SRF, R-B9RH8, R-CZ971, R-JABXZ, R-52Y2H, R-4Z3DG)
- Enforce YOLO consent at the helm with no CLI bypass. (R-NDFEJ, R-YA7TT, R-B42JS, R-XJ5AA, R-BN9KY)
- Keep projections local and advisory. Recheck origin and trust, reconcile retries and preserve responsive preflight.
  (R-9V3WW, R-ZE775, R-XC261, R-6CE4M, R-5V5T8, R-58387, R-DZJJT, R-8X4TX, R-WN0VK, R-VQ08N, R-2DHS2, R-N7GHQ, R-AHFM9)
- Use the acknowledged provider setting and the displayed action. Preserve shortcut recovery, separate approvals and
  conditional renewal. (R-PW287, R-HRGRZ, R-4C4KA, R-CYFE7, R-DT3YT, R-TS3VJ, R-2TZ5M, R-G9KB0, R-YT23K, R-8BYNK,
  R-QH0VN, R-04C7G, R-1ZYR9, R-G2CDR, R-80E9X, R-12PKE, R-K1GXQ, R-0BJ2W, R-D11RG, R-B3VGA, R-17BB3, R-B47CD, R-R541Y,
  R-N4FQN, R-6ECXQ, R-EC0HD, R-A0W0N)
- Keep provider-specific admission, registry exclusion, registration before billing and moved-on notices. (R-0762X,
  R-V608W, R-XTSRJ, R-A4RH6, R-F9GHF, R-6A9D5, R-HMWNP, R-Y8CT1, R-ZK4YA, R-0YV8G, R-BKJ85, R-ADKGZ, R-YKTFS, R-VJVZW,
  R-0QNVS, R-S5F31, R-4K56R)
- Never retarget a stale press. Preserve focus, draft recovery and reset behavior. (R-W2PMD, R-NX2GG, R-45WFZ, R-JAC03,
  R-ATB8Q, R-PTJQY, R-8E0C9, R-V4P1S, R-JEQ5E, R-DJG9G, R-R6TZG, R-51X61, R-KD04V, R-2N7QS, R-YDC47)
- Preserve grant checks, template and Clone placement, approval deadlines, Copy plan and the distinction between refusal
  and accepted work. (R-HCTK3, R-98CDX, R-YKJJ5, R-J2P84, R-VZRF9, R-V8Z4G, R-NEFS8, R-PQX7A, R-9BKGJ, R-Q83K2, R-1QASV,
  R-GX2TV, R-VG710, R-4NBG4, R-HDW0V, R-C4QBW, R-WP8W5)
- R-JB4S7 preserves separate agent checks for container creation.
- R-KT45S R-BN9KY R-569FE R-RCF9H R-X654M R-9TEP1 preserve agent authority, secret handling and outbound boundaries.
- R-SHJD9 R-7RSVJ R-FV7FT R-6XCCZ R-G39MG R-K9Q1A R-6667Z R-Y967T R-N7GHQ R-T7TZV preserve pushed state, refusals and
  responsive unrelated operations.
- R-DEQC2 R-5BEXS R-VQ08N R-XC261 R-8X4TX preserve resolved intent and origin through dispatch.

### Must change

The maintainer approved the following wording on 2026-12-21. Preserve unchanged clauses and enforcement. The baseline
precedes dependent plans. Compose later additions with earlier edits.

#### New helm environment creation rule

Current

> No current rule in the helm’s environment contract.

Approved

> For each supported recipe, place and ownership, the provider projects local prerequisites, estimated work, applicable
> resources, billing and confirmation policy. The helm admits only the disclosed scope or a currently authorized skip.
> It checks eligibility directly and keeps the scope through execution. Estimates can change within that scope. Only an
> explicit build allowance permits starting a missing build. Agent launches require their separate Allow (R-VC2HW),
> never a client claim or a skip.

#### R-1FQYB

Current

> Summary: Launching asks "Create a sandbox for this session?" with size, pricing, suspension, both idle timeouts and
> deletion warnings. Cancel creates nothing.
>
> ### R-1FQYB: The creation question
>
> The question **Create a sandbox for this session?** names the recipe, CPU, memory and disk, links Tensorlake pricing,
> and explains suspension, both idle timeouts (R-NV79D) and irreversible file deletion. **Create and launch** confirms
> the size shown in the question.

Approved

> Summary: Launching asks "Create a sandbox for this session?" with size, pricing, suspension, both idle timeouts and
> deletion warnings. Cancel creates nothing. The question discloses possible billed preparation even when currently
> unnecessary. Confirmation covers the named recipe, place, session ownership, size and disclosed work, excluding a
> missing software build.
>
> ### R-1FQYB: The creation question
>
> The question **Create a sandbox for this session?** names the recipe, CPU, memory and disk, links Tensorlake pricing,
> and explains suspension, both idle timeouts (R-NV79D) and irreversible file deletion. **Create and launch** confirms
> that scope as displayed.

#### R-NHF77

Current

> Summary: If the size changed since the question, the helm refuses before registering or creating; the launcher keeps
> the draft and re-asks.
>
> ### R-NHF77: A changed size asks again
>
> The next press asks with the updated size.

Approved

> Summary: Missing or mismatched confirmed scope, including size, refuses before registration or billing. The launcher
> keeps the draft and asks again with current facts on the next press.
>
> ### R-NHF77: A changed size asks again
>
> A change in whether disclosed preparation is needed does not itself invalidate confirmation.

#### R-HGDWZ

Current

> Summary: What an environment create refuses before admission is an ordinary reply with nothing registered (list in
> detail).
>
> ### R-HGDWZ: Refusals before admission
>
> They include an unconfirmed billed create, a confirmed create that names no size or a size that differs from the
> recipe definition used for registration and creation (R-G1BPM, R-NHF77), a body the route cannot read, a launch that
> fails validation (including a retired agent selection or declaration), and a recipe or place that is missing or cannot
> run the launch.

Approved

> Summary: What an environment create refuses before admission is an ordinary reply with nothing registered (list in
> detail). For billed user creation the helm checks the answered scope or current skip authorization.
>
> ### R-HGDWZ: Refusals before admission
>
> They include a billed user create without confirmation or a currently authorized skip, a confirmed create missing any
> scope fact or differing from the scope used for registration and creation, including size (R-G1BPM, R-NHF77), a body
> the route cannot read, a launch that fails validation (including a retired agent selection or declaration), and a
> recipe or place that is missing or cannot run the launch.

#### R-G1BPM

Current

> Summary: Create and launch carries the sandbox size the question displayed; the helm refuses a size that differs from
> the recipe, or no size, before registering a host or calling the provider.
>
> ### R-G1BPM: The confirmed sandbox size
>
> Beyond R-NHF77 (the helm refuses a changed size before registering or creating), the size is the displayed CPU, memory
> and disk from the answered question, a confirmed request to `POST /api/environment-sessions` requires it, the helm
> compares it against the recipe definition used for registration and creation, and a confirmation that names no size is
> refused too.

Approved

> Summary: Create and launch carries the answered recipe, place, ownership, billed work and resources, including the
> displayed sandbox CPU, memory and disk. The helm refuses missing or mismatched scope before registration or provider
> work. A session answer permits conditional preparation within the disclosed resources and never a missing software
> build.
>
> ### R-G1BPM: The confirmed sandbox size
>
> Beyond R-NHF77 (the helm refuses a changed size before registering or creating), the size is the displayed CPU, memory
> and disk from the answered question, a confirmed request to `POST /api/environment-sessions` requires it, the helm
> compares it against the recipe definition used for registration and creation, and a confirmation that names no size is
> refused too. A Tensorlake preparer may use the confirmed CPU and memory and up to the confirmed disk size. Say so
> before asking. Check the actual source disk against that limit before use, including after joining a build. A stale
> answer leaves the draft for a fresh press.

#### R-HW2HV

Current

> Summary: Continue opens the setup confirmation **Create Tensorlake sandbox · `<Name>`** with size, numbered steps,
> Copy plan and a billing callout (contents in detail).
>
> ### R-HW2HV: The sandbox setup confirmation
>
> It is the standard setup confirmation, with the size beneath the title and the numbered setup steps and Copy plan in
> the body. One callout says the sandbox bills while running, links to Tensorlake pricing, and explains both idle
> timeouts. Farhelm's timeout while connected can be changed or turned off in Settings → Hosts. After disconnect,
> Tensorlake's limit is 24 hours on Usage Credits for a standalone host and 30 minutes for a session sandbox (R-NV79D).

Approved

> Summary: Continue opens the setup confirmation **Create Tensorlake sandbox · `<Name>`** with size, numbered steps,
> Copy plan and a billing callout (contents in detail). The confirmation and Copy plan name the recipe and disclose
> permitted billed work, including any conditional build or preparation even if the current steps omit it.
>
> ### R-HW2HV: The sandbox setup confirmation
>
> It is the standard setup confirmation, with the size beneath the title and the numbered setup steps and Copy plan in
> the body. One callout says the sandbox bills while running, links to Tensorlake pricing, and explains both idle
> timeouts. Farhelm's timeout while connected can be changed or turned off in Settings → Hosts. After disconnect,
> Tensorlake's limit is 24 hours on Usage Credits for a standalone host and 30 minutes for a session sandbox (R-NV79D).
> The offer binds the recipe, place, ownership, generated or recorded target, resource limits and permitted work. A
> build requires disclosed permission even if the snapshot disappears. Preparation may become necessary after the offer.
> Its source disk must fit the offered disk. Execution keeps the frozen definition and rechecks eligibility.

#### R-E9DEE

Current

> Summary: A Tensorlake probe checks key, recipe and alias locally and freezes recipe, size and sandbox name in a
> bounded one-use plan, with no API call; it may create Farhelm's SSH key when missing, under R-XJC7V's condition that
> the UI says so.
>
> ### R-E9DEE: What a probe does
>
> A probe checks the saved API key, the recipe and the alias locally, and freezes the recipe definition, size and
> generated sandbox name in a bounded, one-use outer plan. It makes no Tensorlake API call, so Continue is free of
> billing. Beyond R-XJC7V (the key is generated only when the user asks for it): an explicit probe counts as asking, so
> it ensures Farhelm's SSH key exists, generating a missing one before any billed work, provided the UI tells the user
> that it does. That condition and its accepted gap are R-XJC7V's. Sandbox session preparation does not generate the
> key: it refuses first when the key is missing.

Approved

> Summary: A Tensorlake probe checks key, recipe and alias locally and freezes recipe, size and sandbox name in a
> bounded one-use plan covering ownership and permitted billed work, with no API call; it may create Farhelm's SSH key
> when missing, under R-XJC7V's condition that the UI says so.
>
> ### R-E9DEE: What a probe does
>
> A probe checks the saved API key, the recipe and the alias locally, and freezes the recipe definition, size and
> generated sandbox name in a bounded, one-use outer plan. Consumption checks eligibility against current facts, keeps
> the frozen definition despite later edits, and honors the recorded host’s recovery facts. It makes no Tensorlake API
> call, so Continue is free of billing. Beyond R-XJC7V (the key is generated only when the user asks for it): an
> explicit probe counts as asking, so it ensures Farhelm's SSH key exists, generating a missing one before any billed
> work, provided the UI tells the user that it does. That condition and its accepted gap are R-XJC7V's. Sandbox session
> preparation does not generate the key: it refuses first when the key is missing.

#### R-A55N7

Current

> Summary: The free probe omits Prepare snapshot when the prepared record is fresh; execution re-inserts it if needed,
> keeping completed steps, with no new approval.
>
> ### R-A55N7: Prepare snapshot appears when needed
>
> Beyond R-B2292 (Prepare snapshot appears only when needed): the free probe decides from the local prepared record, and
> execution rechecks and inserts the step if preparation became necessary, keeping completed common steps.

Approved

> Summary: The free probe omits Prepare snapshot when the prepared record is fresh; execution re-inserts it if needed,
> keeping completed steps, without asking again only within the disclosed scope.
>
> ### R-A55N7: Prepare snapshot appears when needed
>
> Beyond R-B2292 (Prepare snapshot appears only when needed): the free probe decides from the local prepared record, and
> execution rechecks and inserts the step if preparation became necessary, keeping completed common steps.

#### R-H5QV0

Current

> Summary: On user launcher paths, only "Create Tensorlake sandboxes without asking" skips the sandbox question
> (templates, quick launches and GUI Clone use the same path); agent new-environment launches use their approval card
> instead (R-VC2HW).
>
> ### R-H5QV0: Only one setting skips the question
>
> For user-initiated launches — the launcher, recipe templates, their quick launches and GUI Clone — only "Create
> Tensorlake sandboxes without asking" skips the sandbox creation question. Agent-requested new-environment launches
> (`create --recipe`, recipe templates, and agent Clone of a sandbox session) instead use the new-environment Allow/Deny
> approval card as the creation confirmation (R-4DZPF, R-VC2HW).

Approved

> Summary: On user launcher paths, only "Create Tensorlake sandboxes without asking" skips the sandbox question
> (templates, quick launches and GUI Clone use the same path); agent new-environment launches use their approval card
> instead (R-VC2HW). A launcher skip sends no confirmed size, applies to one attempt only, survives no reuse through
> refresh and requires the provider's current authorization at admission.
>
> ### R-H5QV0: Only one setting skips the question
>
> For user-initiated launches — the launcher, recipe templates, their quick launches and GUI Clone — only "Create
> Tensorlake sandboxes without asking" skips the sandbox creation question. Agent-requested new-environment launches
> (`create --recipe`, recipe templates, and agent Clone of a sandbox session) instead use the new-environment Allow/Deny
> approval card as the creation confirmation (R-4DZPF, R-VC2HW).

#### R-2BNDN

Current

> Summary: Only **Create Tensorlake sandboxes without asking** skips the sandbox confirmation (setup reruns too); the
> ordinary host-setup preference neither skips it nor is changed by it.
>
> ### R-2BNDN: Only the sandbox switch skips the confirmation

Approved

> Summary: Only **Create Tensorlake sandboxes without asking** skips the sandbox confirmation (setup reruns too); the
> ordinary host-setup preference neither skips it nor is changed by it. The helm distinguishes an answer from a skip
> when consuming the offer and rechecks the provider's current skip authorization on Add and rerun.
>
> ### R-2BNDN: Only the sandbox switch skips the confirmation

#### Edits following from settled behavior

Apply each edit with the corresponding implementation step. Current summaries identify the baseline. Keep inherited
edits from prerequisite plans and align details and enforcement.

- R-F21VA currently “Add host decides whether to ask before creating a sandbox only from Tensorlake's acknowledged
  `create_without_asking` setting, never the general setup preference, and refreshes the host list after an accepted or
  ambiguous submission.” Replace “this names the setting the dialog reads and adds the host-list refresh” with “the
  dialog uses the provider’s acknowledged skip decision and refreshes the host list after accepted or ambiguous
  submission.”

### Concern checks

- R-3BX7G no supervisor protocol change. The GUI and helm creation request changes together.
- R-ZM4W8 no new persistent state or restart dependency. Retain current recovery and import checks.
- R-6D400 and R-QMPWJ no. No terminal host handshake, stream, adoption, retained executable or conversation change.
  R-RDJKN and R-C5698 no installer, updater, packaging, feedback or release changes. No CLI or agent terminal interface
  changes.
- Yes to billing approval scope. Keep separate agent authority. See security R-XJC7V R-QC2AG R-XYM7C and
  environments-credentials. No new destination, credential flow or branch outside the provider or harness maps.

## Release note

No release note needed.
