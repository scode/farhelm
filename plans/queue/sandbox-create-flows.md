# Add host and New sandbox

## Request

**Wave 2: unify standalone (`Add host`) and per-session (`New sandbox`) creation flows.** Order after creation consent
projection and the per-place recipe read model. Reconcile auto-build vs. refuse-if-unbuilt, disconnected timeouts, rail
presence, and creation-plan vs. inline confirmation while preserving intentional ownership differences (cleanup, trust,
agent access, last-session deletion), and decouple `AddHostDialog` and `hosts/setup.rs` from hardcoded
`SSH | Tensorlake`. Effort: `efforts/disposable-environments-and-tensorlake-v1.md`.

Wait for `environment-create-consent.md` and `recipe-place-readiness.md` to land.

## Maintainer decisions

Share the summary and keep separate controls. Keep the two lifetimes, rail behavior and disconnected limits. Disclose
generation before both probes, superseding the December 8 accepted omission. The connected default is 30 minutes,
adjustable or off in Settings → Hosts. Say that suspended storage still bills and a standalone host stays until manually
deleted.

## Implementation outline and acceptance

After both foundations. Reuse the same proposed work, readiness, and provider-specific wording in Add host and New
sandbox. A common summary shows recipe, applicable size, work including possible billed preparation, pricing, connected
and disconnected suspension and who owns deletion. Keep numbered setup steps, Copy plan, Back and one-use cancellation
in Add. Use an inline question with Cancel focused for sessions. Keep the host's build-if-missing and session's explicit
build requirement. The separate launcher plan supplies the Build button. Keep 24 h on Usage Credits versus 30 min
disconnected, standalone rail only, both in Hosts, distinct cleanup, workspace trust, agent visibility, reruns and
last-session behavior. Preserve ordinary SSH. Use exhaustive host-kind/provider choices and setup rendering rather than
hardcoded SSH versus Tensorlake in shared Add and setup logic. No standalone Podman.

Before a probe can generate a missing SSH key, explain this in Add and on rerun, including skipped confirmation. Remove
the documented Add disclosure gap with explicit approval, without extending key generation. Test both forms, skip and
back, stale plan, keyboard focus, missing keys, setup recovery on session-owned hosts, copy and display at small sizes.
Update confirmation and key-disclosure rules with UI. Keep Create focus on Add, rerun without Back and agent host add
restricted to SSH. Rerun uses stored ownership. Share presentation data without combining dialog implementations.

Use hosts/add.rs and hosts/setup.rs. Show one billing callout and a centered confirmation replacing Add. Keep the
moved-on guard and Cancel for unexpected questions. Update website/CONTRACT.md mappings for start-a-session.mdx
(environments-sandbox-sessions and environments-containers) and manage-hosts.mdx (environments-sandbox-sessions),
leaving prose alone.

## Execution

First confirm the nearest Git worktree or jj workspace containing the session directory has a remote for scode/farhelm.
A Git file counts. If it fails, stop before writing anything, including the log. Require a session in the right
checkout, never fall through to an enclosing one.

Follow plans/AGENTS.md and the executor reading list. After claiming and fetching the goal and Decisions per
plans/.agents/executing.md step 5, resolve the working log as log.md in the directory printed by
`cargo xtask records path plan/sandbox-create-flows`. Invoke agent-resumeable with its resolved absolute path. Missing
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
`farhelm-plan-sandbox-create-flows-watchdog.json` in the executing checkout’s parent outside records. Reconcile a fresh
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
`plan/sandbox-create-flows/<nn>-<short-name>` bookmarks. Restructure corrections into their owning commits including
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
- R-KTTYS R-7FTA7 R-YPTV5 R-K4QZE R-VC2HW preserve agent restrictions and SSH setup. R-YNKQ8 R-4PAGG R-9K1CK R-R6TZG
  R-FSJA7 retain deliberate focus, accessibility and keyboard safety.
- Tensorlake hosts R-Q7DTF R-Y8MF7 R-KVEEM R-QRKZW, settings/recipes R-TTVXZ — “Preserve ordinary SSH” and “No
  standalone Podman” keep choices, recipe summary, Settings link, inline editor controls and leave handling.
- Tensorlake hosts R-AFB81 R-2BNDN R-7QNC4 R-198J4, provisioning R-JG3W4 R-0GMZM R-GR876 — “Keep numbered setup steps,
  Copy plan, Back and one-use cancellation” keeps exact helm plan, skip policy and early progress.
- Tensorlake hosts R-5NZCP R-VPE1W R-B2292 R-Q9K79 R-DMMTA R-RHMWC, tensorlake R-A55N7 R-38S1R R-VH3G7 R-BKJ85 — “Rerun
  uses stored ownership” and distinct recovery preserve boot, copied-state refusal, late Prepare insertion and unsettled
  creates.
- Sandbox sessions R-QNERE R-E8CPJ R-PKRT6 R-9V9W1 R-21Z2X, Tensorlake hosts R-48K13 R-8ZHNE R-7S8S4, environment
  R-F9GHF R-T7Y68 R-6A9D5 — “standalone rail only, both in Hosts ... agent visibility ... last-session behavior” keeps
  ownership independent of membership.
- Sandbox sessions R-X40DV R-DHHS2 R-8N38Y R-HD03Q R-CTE70 R-G5A4N R-H5QV0 R-708AY R-KGN2Y R-NV79D, Tensorlake hosts
  R-V9CHH — “session's explicit build requirement” and “24 h on Usage Credits versus 30 min” retain prerequisites,
  destination, key note, confirmation, registration and timeout distinctions.
- Sandbox sessions R-EDWSR R-5J4XP R-DS5H8 R-F4YP1 R-7EY82 R-QXVS1 R-5TXJT — “distinct cleanup” preserves helm-owned
  launch, lost-reply cleanup, registration remedy, visible leftovers and no startup recovery.
- tensorlake R-31RCP R-6NSQC, Tensorlake hosts R-KXZ37 R-DG6BQ — “without extending key generation” keeps missing
  distinct from damaged and avoids claiming registration.

- Keep remote text escaped and raw identities intact. Preserve host trust, copied-state checks and credential delivery
  order. (R-DMAPJ, R-07RYQ, R-4MRGE, R-3BGMC, R-X6A8E, R-69MR9)
- Keep agent SSH setup gated by a receipted Allow even across reopen. (R-PF3M9, R-PEB3G, R-EK3W9)
- Retain rail and grouped action distinctions, destination trust, Custom overrides and ordinary Stop behavior. (R-PQK43,
  R-4YDQ4, R-ZTZX0, R-3WWNF, R-WCNA4, R-DAWVX, R-6CA7Y, R-HBHEW, R-KS7NC, R-RY01J)
- Keep SSH discovery and routes, frozen setup, Copy plan, focus, Back and host-local waits. (R-X1JQC, R-S5M76, R-7NBWR,
  R-52NYZ, R-DZNEH, R-9242Z, R-F2SRF, R-6CE4M, R-N7GHQ, R-SP12P, R-F21VA, R-PW287, R-J583P, R-HRGRZ, R-4C4KA, R-KVBRQ,
  R-88MK0, R-EZSBF, R-HXPNJ)
- Retain ownership-specific recovery, fresh input, setup origin, conditional work and embedded editing. (R-39AY2,
  R-NBDPZ, R-3YMM2, R-45V35, R-WZERZ, R-ADKGZ, R-R6CE3, R-W4PPP, R-DK175, R-J71VR, R-895Y0, R-2JEE1, R-4S1GB, R-RAYAX,
  R-4F46F, R-KB8RG, R-CYFE7, R-75P3H, R-FY4NE, R-E4J94, R-428V4, R-YKTFS, R-45WQF, R-6ECXQ, R-FPR86, R-RF83A, R-945YG,
  R-H5QMQ, R-BQNDA, R-DMA03, R-0YV8G, R-17BB3, R-Y7AMH, R-11H1F)
- Keep warnings accessible, raw clipboard text exact, registry exclusion and centered versus inline focus handling.
  (R-E05H7, R-K8ZS0, R-6V03Q, R-NCQ3X, R-7PNC1, R-HDW0V, R-C4QBW, R-WP8W5, R-KB6F9, R-04C7G, R-0762X, R-6E7NY, R-V608W,
  R-XTSRJ, R-DJG9G, R-8E0C9, R-V4P1S, R-ZQNZD, R-A06TZ, R-1Q5TH, R-KNSJK, R-V4D20, R-JJ9F1, R-4V48E, R-AHDMD)
- Keep ordered SSH setup, ordinary preferences, agent receipt and no-replay guarantees. (R-TVFTQ, R-5JEKM, R-B0KKN,
  R-QS055, R-Y3802, R-R7GRE, R-CTVMY, R-ZCG2R, R-2S9FC, R-9W7KC, R-4V8Y6, R-1NQV8, R-GK76R, R-M0M1Z, R-P4Z9C, R-G4PW5,
  R-DJJX6, R-B5TAA, R-BMVF5, R-5VGK6, R-V2D3B, R-GAN9M, R-P0GA9, R-3YG60, R-V116B, R-DS99D, R-H4KCC, R-WBKFM, R-1PKY9,
  R-XVDJH)
- Preserve environment isolation on rerun and accessible controls at small sizes. (R-53E06, R-JGA9J, R-8WQ9G, R-2YMN1,
  R-J62NK, R-Y6BQB, R-CPHK4, R-P0J9P, R-J23JK, R-24Q9F, R-NJES0, R-GN61V, R-PPBCM, R-FD7CR, R-YPT41)
- R-H6N07 R-XRPMG R-NFSX3 R-3SH20 R-N4FQN R-R541Y retain embedded editor footer, tab order, scrolling and lazy
  preparation.
- R-KT45S R-BN9KY R-569FE R-RCF9H R-X654M R-9TEP1 preserve agent authority, secret handling and outbound boundaries.
- R-SHJD9 R-7RSVJ R-FV7FT R-6XCCZ R-G39MG R-K9Q1A R-6667Z R-Y967T R-N7GHQ R-T7TZV preserve pushed state, refusals and
  responsive unrelated operations.
- R-DEQC2 R-5BEXS R-VQ08N R-XC261 R-8X4TX preserve resolved intent and origin through dispatch.

### Must change

The maintainer approved the following wording on 2026-12-21. Preserve unchanged clauses and enforcement. The baseline
precedes dependent plans. Compose later additions with earlier edits.

#### R-XJC7V

Current

> Summary: Farhelm stores no SSH credentials except one ed25519 key pair for Tensorlake, generated when the user asks
> for it in Settings, or by an explicit Tensorlake Add probe provided the UI says so, never replaced while it exists and
> never offered to other hosts (accepted gap in detail).
>
> ### R-XJC7V: Farhelm's one SSH key
>
> Farhelm stores no SSH credentials of its own, with one exception for Tensorlake sandboxes. For those hosts alone the
> helm keeps an ed25519 key pair of its own in its state directory (private key mode 0600, no passphrase), generated
> with `ssh-keygen` and never replaced while it exists; Settings then shows the command that registers it. Farhelm never
> offers this key to any other host. The key is generated only when the user asks for it. Settings' **Create SSH key**
> asks for it. An explicit Tensorlake setup probe (pressing **Continue** in **Add host**, or running setup again on a
> sandbox host; R-E9DEE) may also create a missing key, provided the UI tells the user that it does. Nothing else
> generates it: starting a sandbox session without the key is refused. Why: Tensorlake's SSH gateway admits only keys
> registered with the user's Tensorlake account, and only a user login, not an API key, can register one. Accepted gap:
> the **Add host** dialog creates a missing key without saying so; no change to the dialog is planned for this alone.

Approved

> Summary: Farhelm stores no SSH credentials except one ed25519 key pair for Tensorlake. Only Settings’ Create SSH key
> or an explicit Tensorlake Add or setup rerun probe can generate a missing key. Before either probe, tell the user it
> can create the key, even when creation confirmation is skipped. Never replace an existing key or offer it to other
> hosts.
>
> ### R-XJC7V: Farhelm's one SSH key
>
> Farhelm stores no SSH credentials of its own, with one exception for Tensorlake sandboxes. For those hosts alone the
> helm keeps an ed25519 key pair of its own in its state directory (private key mode 0600, no passphrase), generated
> with `ssh-keygen` and never replaced while it exists; Settings then shows the command that registers it. Farhelm never
> offers this key to any other host. The key is generated only when the user asks for it. Settings' **Create SSH key**
> asks for it. An explicit Tensorlake setup probe (pressing **Continue** in **Add host**, or running setup again on a
> sandbox host; R-E9DEE) may also create a missing key, provided the UI says before the user starts the probe that it
> can create a missing key, even if setup confirmation is skipped. Nothing else generates it: starting a sandbox session
> without the key is refused. Why: Tensorlake's SSH gateway admits only keys registered with the user's Tensorlake
> account, and only a user login, not an API key, can register one.

#### R-E9DEE disclosure clause

Current

> That condition and its accepted gap are R-XJC7V's.

Approved

> Before Continue or a setup rerun, the UI explains that the probe can generate a missing key, even if the creation
> question will be skipped (R-XJC7V).

#### R-Y8MF7

Current

> Summary: A sandbox needs a Name and a saved recipe; **New recipe…** edits and saves a recipe inside the dialog;
> without an API key the form points to Settings → Tensorlake.
>
> ### R-Y8MF7: The sandbox form
>
> **New recipe…** opens the full recipe editor inside the dialog and saves the recipe under its name. The pointer to
> Settings is an inline entry point that opens Settings at its Tensorlake section.

Approved

> Summary: A sandbox needs a Name and a saved recipe; **New recipe…** edits and saves a recipe inside the dialog;
> without an API key the form points to Settings → Tensorlake. Add and setup rerun disclose possible generation of a
> missing SSH key before the probe, even when confirmation is skipped.
>
> ### R-Y8MF7: The sandbox form
>
> **New recipe…** opens the full recipe editor inside the dialog and saves the recipe under its name. The pointer to
> Settings is an inline entry point that opens Settings at its Tensorlake section.

#### Edits following from settled behavior

Apply each edit with the corresponding implementation step. Current summaries identify the baseline. Keep inherited
edits from prerequisite plans and align details and enforcement.

- R-J6JKN currently “A Tensorlake creation offer renders the setup confirmation as the add dialog's own header, body and
  footer, carrying the confirmed size as its summary.” Replace summary with “The centered setup confirmation replaces
  Add, with the confirmed size below its title and a summary of the recipe, applicable work and resources, billing,
  pricing, both idle policies and deletion responsibility shared with New sandbox.” Align the heading. Keep the
  no-nesting detail.
- R-A4B89 currently “When a creation offer appears in the open add dialog, focus moves to Create once; ordinary field
  and busy redraws do not repeat it.” Replace “When a creation offer appears in the open add dialog” with “When the
  requested creation offer opens in the centered setup prompt after Add closes”. Preserve the moved-on guard.
- R-HW2HV currently “Continue opens the setup confirmation **Create Tensorlake sandbox · `<Name>`** with size, numbered
  steps, Copy plan and a billing callout (contents in detail).” Append after consent changes “The summary names the
  recipe, who deletes the sandbox and which disconnected timeout applies, using recorded ownership on a rerun. Create
  has initial focus for the requested plan. Only Add offers Back.”
- R-1FQYB currently “Launching asks "Create a sandbox for this session?" with size, pricing, suspension, both idle
  timeouts and deletion warnings. Cancel creates nothing.” Append after consent changes “Cancel has focus. The summary
  says deleting the last session deletes the sandbox and identifies the disconnected timeout.”
- R-B2292 currently “**Prepare snapshot** appears only when needed, with a fixed explanation that stays visible while
  waiting, including in folded progress.” Replace “Only the first time, and then at most once every 24 hours or after
  Farhelm updates.” with “Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, or when the
  prepared snapshot is more than 24 hours old.” Update the actual message and test.

### Concern checks

- R-3BX7G no supervisor protocol change. Reuse existing creation and setup requests.
- R-ZM4W8 no new persistent state or restart dependency. Retain current recovery and import checks.
- R-6D400 and R-QMPWJ no. No terminal host handshake, stream, adoption, retained executable or conversation change.
  R-RDJKN and R-C5698 no installer, updater, packaging, feedback or release changes. No CLI or agent terminal interface
  changes.
- Yes to key disclosure. Generation authority stays fixed. See security R-XJC7V R-QC2AG R-XYM7C and
  environments-credentials. No new destination, credential flow or branch outside the provider or harness maps.

## Release note

No release note needed.
