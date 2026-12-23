# Show Bound Machine Size and Conditional Preparation on Agent Sandbox Approval Cards

Carry CreationScope on ApprovalAction::LaunchEnvironment under a new fail-closed wire kind tag for all new-environment
cards, render size and conditional billed preparation via ProviderUi/CreationSummary (Option A), and update R-GHTWC,
R-YKJJ5, and R-XRQAT.

## Goal

Execute the recorded triage outcome `## trailing-agent-launch-env-card-omits-size-and-prepare.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/agent-launch-env-card-size-prepare/01-agent-env-card-size-prepare`, and draft PR on
`scode/farhelm`.

`ApprovalAction::LaunchEnvironment` omits the bound Tensorlake sandbox CPU/memory/disk size and conditional billed
snapshot preparation that `Allow` authorizes as the user's sole confirmation (`R-VC2HW`). Per Q10 and the maintainer's
planning-page confirmations (Option A + single new wire tag for all new-environment cards): carry the
already-constructed `CreationScope` directly on `ApprovalAction::LaunchEnvironment` under the new wire `kind` tag
`#[serde(rename = "launch_environment_v2")]` (so older UIs fail closed under `R-YKJJ5`), render bound size and
conditional billed preparation via exhaustive `ProviderUi` / `CreationSummary::new(&scope)` in
`crates/gui/farhelm-gui/src/environment_ui.rs` (leaving unbilled Podman cards free of size/billing wording and keeping
`approvals/model.rs` and `agent_requests.rs` provider-agnostic under `R-48XTJ`), update `R-GHTWC`, `R-YKJJ5`, and
`R-XRQAT` (`R-623VR` unchanged under Option A), and run the step-11 user-facing text review.

### Acceptance criteria

- Carry `scope: CreationScope` (from the exact `CreationScope` built in `crates/farhelm-helm/src/agent_requests.rs:4844`
  and passed to `EnvironmentConsent::AgentAllowed`, never re-read separately, `R-6CE4M`) on
  `ApprovalAction::LaunchEnvironment` in `crates/farhelm-proto/src/approvals.rs` under the wire `kind` tag
  `#[serde(rename = "launch_environment_v2")]` (used for all new-environment cards — Tensorlake and Podman alike, with
  no dead legacy tag, per the maintainer's single-tag decision and `R-T9M0P`) so older UIs decoding
  `"launch_environment"` fail closed (`R-YKJJ5`).
- Render the bound machine size (`summary.size`) and conditional billed snapshot preparation (`summary.work`) via
  exhaustive `ProviderUi` / `CreationSummary::new(&scope)` in `crates/gui/farhelm-gui/src/environment_ui.rs` (Option A:
  alongside the card's existing recipe, place, and billing/Suspend/Delete consequence text, NOT the pricing link or idle
  timeouts; returning nothing for unbilled Podman even though `CreationScope::allow_prepare == true` for Podman!),
  keeping `approvals/model.rs` and `agent_requests.rs` completely provider-agnostic (`R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`,
  `R-C2J4H`).
- Use `Cow<'static, str>` on `Fact::Words` (or an owned app-wording variant) in
  `crates/gui/farhelm-gui/src/approvals/model.rs` so Farhelm-generated size/preparation wording is never confused with
  agent-controlled `HostText` data (`R-07RYQ`, `R-BHA03`).
- Update `R-GHTWC` and `R-YKJJ5` (`CONTRACT/agent-cli-environments.md`) and `R-XRQAT`
  (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`) — summary, detail, and `enforced_by` — leaving `R-623VR`
  unchanged per Option A, fix under-declared `wire_depends` in `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` to
  include `"crates/farhelm-helm/src/agent_requests"` and `"crates/farhelm-helm/src/approvals"`, and add `R-SMCM7`
  history entries in `spec-lore/HISTORY.md` and `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`.
- Update/add tests: (1) `farhelm-proto` `environment_launch_cards_fail_an_older_decoder_and_force_allow` testing an
  `OlderAction` that knows `"launch_environment"` fails closed; (2) `farhelm-helm` verifying card
  `scope == AgentAllowed.scope` for Tensorlake and Podman; (3) `farhelm-gui` `approvals/model_tests.rs` verifying
  Tensorlake displays bound size + conditional billed preparation and Podman displays neither.
- Run the step-11 user-facing text review per `.agents/user-facing-text-review.md` (`gemini-4-neon`, `high`).
- Remove `review_feedback_queue/trailing-agent-launch-env-card-omits-size-and-prepare.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Remove the TODO.md entry "Show what an environment launch approval covers." in the same PR: this plan does the work it
  describes (2026-12-22, second planning page).
- Move the `## trailing-agent-launch-env-card-omits-size-and-prepare.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-agent-launch-env-card-omits-size-and-prepare.md` (Q10, `fix spec+code`).
- Planning-page decisions (2026-12-22): Maintainer chose (1) **Option A** for `R-GHTWC` (bound machine size +
  conditional billed preparation alongside existing billing/Suspend/Delete text; `R-623VR` unchanged), and (2) emitting
  the single new fail-closed wire tag for **all** new-environment cards (Tensorlake and Podman).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `INTERNALS.md` (`R-48XTJ`) & `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`): ZERO
  `ProviderKind`/`Place` branches in `agent_requests.rs` or `approvals/model.rs`; all per-provider wording lives in
  `environment_ui.rs`.
- `CONTRACT/agent-cli-environments.md` (`R-YKJJ5`, `R-VC2HW`, `R-4DZPF`) &
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (`R-XRQAT`): fail-closed decode on older UIs.
- `CONTRACT/security.md` (`R-07RYQ`) & `approvals/CONTRACT.md` (`R-B9RH8`, `R-4VRJV`, `R-P3E9Z`, `R-83KZX`): keep agent
  strings escaped as `HostText`, app wording as `Fact::Words`, and 700 ms pause / scroll bounds intact.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, carry `CreationScope` directly on `ApprovalAction::LaunchEnvironment` and reuse
  `CreationSummary::new(&scope)` in `environment_ui.rs` with `Cow<'static, str>` on `Fact::Words`, eliminating bespoke
  size/preparation formatting and guaranteeing exact parity with admission.

## Implementation outline

Attach `scope: CreationScope` and `#[serde(rename = "launch_environment_v2")]` to `ApprovalAction::LaunchEnvironment` in
`farhelm-proto/src/approvals.rs`, populate it from `agent_requests.rs`'s existing `scope`, add a `ProviderUi` /
`CreationSummary` approval-fact helper in `environment_ui.rs`, wire it into `approvals/model.rs` using
`Cow<'static, str>` on `Fact::Words`, update `R-GHTWC`, `R-YKJJ5`, `R-XRQAT`, and `HISTORY.md`, and add proto/helm/GUI
tests.

### Planned paths

- `crates/farhelm-proto/src/approvals.rs`
- `crates/farhelm-helm/src/agent_requests.rs`
- `crates/gui/farhelm-gui/src/environment_ui.rs`
- `crates/gui/farhelm-gui/src/approvals/model.rs`
- `crates/gui/farhelm-gui/src/approvals/model_tests.rs`
- `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`
- `CONTRACT/agent-cli-environments.md`
- `crates/farhelm-helm/src/agent_requests/CONTRACT.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`

### Planned PR

1. **`plan/agent-launch-env-card-size-prepare/01-agent-env-card-size-prepare`** — implements
   `## trailing-agent-launch-env-card-omits-size-and-prepare.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted tests in `farhelm-proto` (`approvals`), `farhelm-helm` (`agent_requests`), and `farhelm-gui`
  (`approvals::model_tests`) via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.
- **User-facing text review:** Because this PR adds or changes user-visible in-app wording, run the single holistic
  user-facing text review at step 11 per `.agents/user-facing-text-review.md` (hard-coded to `gemini-4-neon` at `high`
  effort via Antigravity; never substitute another model).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/agent-launch-env-card-size-prepare` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/agent-launch-env-card-size-prepare/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-agent-launch-env-card-size-prepare-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/agent-launch-env-card-size-prepare` record
directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file,
the executing session's scratch directory, and any worktree or build directory created on another filesystem, at a
60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's
Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run
`watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal`
requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/agent-launch-env-card-size-prepare/01-agent-env-card-size-prepare`. Keep
the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/agent-launch-env-card-size-prepare` and `executor` records first (`plans/.agents/outside-files.md`, "When records
are pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/agent-launch-env-card-size-prepare`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/agent-launch-env-card-size-prepare/01-agent-env-card-size-prepare` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-proto/src/approvals.rs crates/farhelm-helm/src/agent_requests.rs crates/gui/farhelm-gui/src/environment_ui.rs crates/gui/farhelm-gui/src/approvals/model.rs crates/gui/farhelm-gui/src/approvals/CONTRACT.md CONTRACT/agent-cli-environments.md crates/farhelm-helm/src/agent_requests/CONTRACT.md
```

### Must honor

- `R-623VR` (`environment/CONTRACT.md`): Unchanged under Option A; admission enforces the exact disclosed
  `CreationScope`.
- `R-48XTJ` (`INTERNALS.md`) & `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H` (`environment/CONTRACT.md`): Exhaustive provider wording
  in `environment_ui.rs`; no provider checks in `approvals/model.rs` or `agent_requests.rs`; unbilled Podman shows no
  size or billed-preparation wording.
- `R-4DZPF`, `R-VC2HW`, `R-9C0RS`, `R-003Z9`, `R-J2P84` (`CONTRACT/agent-cli-environments.md`) & `R-6CE4M`
  (`approvals/CONTRACT.md`): Direct-Allow only; card built from the exact admission `CreationScope`.
- `R-07RYQ` (`CONTRACT/security.md`), `R-BHA03` (`components/CONTRACT.md`), `R-B9RH8`, `R-4VRJV`, `R-P3E9Z`, `R-83KZX`
  (`approvals/CONTRACT.md` & `INTERNALS.md`): Escaped agent data, 700 ms pause, scroll/height bounds.

### Must change

**`R-GHTWC`** (`CONTRACT/agent-cli-environments.md`) — _confirmed with the maintainer on the planning questions page
(Option A, 2026-12-22)_:

- **Current summary:**
  `The new-environment card names the recipe and where the environment is created, and says a Tensorlake sandbox bills while it runs.`
- **Proposed summary:**
  `The new-environment card names the recipe and where the environment is created; for a Tensorlake sandbox it shows the bound machine size (CPU, memory, disk), bills-while-running and Suspend/last-session Delete consequences, and possible billed snapshot preparation (without building a missing snapshot); unbilled container cards omit size, billing, and preparation wording.`
- **Current detail:**
  `The place is Tensorlake or the container host. Otherwise the card shows what any launch card shows (R-PQBQ7).`
- **Proposed detail:**
  `The place is Tensorlake or the container host. Otherwise the card shows what any launch card shows (R-PQBQ7). For a Tensorlake sandbox, the card shows the exact bound machine size (CPU, memory, and disk) enforced at admission, states that the sandbox bills while running and explains Suspend and last-session Delete consequences, and discloses that Farhelm may use a billed temporary sandbox at those limits to prepare a snapshot if needed (without building a missing software snapshot, R-8N38Y). Unbilled container places show neither machine size nor billing/preparation wording.`

**`R-YKJJ5`** (`CONTRACT/agent-cli-environments.md`) — _confirmed with the maintainer on Q10 and the planning questions
page (2026-12-22)_:

- **Current summary:** `The new-environment card is a card kind an older UI cannot decode.`
- **Proposed summary:**
  `The new-environment card uses a card kind an older UI cannot decode, including UIs predating bound size and conditional billed preparation disclosure.`
- **Current detail:** `The card is a distinct kind.`
- **Proposed detail:**
  `Every new-environment launch (Tensorlake sandbox or container) uses a distinct card kind that windows from before bound machine size and conditional billed preparation disclosure cannot decode, so an older UI fails closed rather than offering Allow without showing them.`

**`R-XRQAT`** (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`) — _follows directly from Q10 + planning
confirmation (2026-12-22)_:

- **Current summary:**
  `An environment launch's card is ApprovalAction::LaunchEnvironment, which requires_direct_allow and which an older UI fails to decode.`
- **Proposed summary:**
  `An environment launch's card is ApprovalAction::LaunchEnvironment, carrying the admission CreationScope under the launch_environment_v2 wire kind tag for all new-environment cards, which requires_direct_allow and which an older UI fails to decode.`
- **Current detail:**
  `Beyond R-YKJJ5 (the new-environment card is a kind an older UI cannot decode): the older UI fails to decode it with the rest of its approval list.`
- **Proposed detail:**
  `Beyond R-YKJJ5 (the new-environment card uses a kind an older UI cannot decode): ApprovalAction::LaunchEnvironment carries the exact CreationScope passed to admission (R-6CE4M) under the single wire kind tag launch_environment_v2 for both Tensorlake sandboxes and Podman containers, so an older UI decoding launch_environment fails to decode the approval list rather than offering Allow without showing bound machine size and conditional billed preparation.`

**Manifest fix (`crates/gui/farhelm-gui/src/approvals/CONTRACT.md`)**: Update `wire_depends` to
`["crates/farhelm-helm/src/agent_requests", "crates/farhelm-helm/src/approvals", "crates/farhelm-helm/src/ui_channel"]`.

### Concern answers

- Root triggers: `R-3BX7G` **Yes** (changes UI-channel `ApprovalAction::LaunchEnvironment` wire tag in
  `farhelm-proto/src/approvals.rs`; helm–supervisor protocol unchanged; opened `CONTRACT/agent-cli-environments.md`,
  `agent_requests/CONTRACT.md`, `farhelm-proto/CONTRACT.md`); `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`
  **No**.
- Path-independent checklist: wire message compatibility **Yes** (new fail-closed card `kind` tag per `R-YKJJ5`);
  trust/destructive action **Yes** (billing approval card disclosure); per-provider dispatch **No** (kept exhaustive in
  `environment_ui.rs`); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.

## Decisions

### 2026-12-23: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-23 (claim 8b4151).
>
> ### The problem being fixed
>
> When an agent asks Farhelm to start a session in a new Tensorlake sandbox, you get an approval card, and Allow on it
> is the only confirmation. The card says that the sandbox bills while it runs. It doesn't say how big the sandbox is,
> or that Farhelm may first pay for a temporary sandbox to prepare a snapshot. At triage and on the planning page you
> decided that the card should show both. Until this lands, Allow still covers that size and that possible charge
> without the card saying so.
>
> ### Where it stands
>
> That is built, reviewed and pushed as a draft PR (#5993), and nothing about the behavior is open. The code review and
> the check against the product rules are done, and their findings are fixed. One required step is missing: the review
> of wording that users see. It may only run on Gemini 4 Neon through the Antigravity tool, and that tool is not signed
> in on the machine this executor runs on. The review's rules forbid using another model instead.
>
> The card for a new sandbox gains two rows. For a sandbox with 2 CPUs, they read:
>
>> **Machine size:** 2 CPUs · 4 GB memory · 20 GB disk
>>
>> **Preparation:** If Farhelm needs to prepare a snapshot, Tensorlake bills for a temporary sandbox using 2 CPUs, 4 GB
>> memory and up to 20 GB disk. Farhelm won't build a missing snapshot.
>
> The two sentences in the second row are about different steps. Building a snapshot installs the recipe's software, and
> an agent's request never starts that. Preparing makes an already built snapshot ready for sessions. Farhelm does that
> when there is no prepared snapshot yet or the last one is out of date, for example more than 24 hours old.
>
> Only the two labels are new words. The rest is what the session launcher already says when you create a sandbox
> yourself. The card for a new container reads as before.
>
> ### The question
>
> How should this plan get past the missing wording review?
>
> - **Run the review where Antigravity is signed in (recommended).** The landing monitor did this for another plan that
>   stopped at the same point (`guarded-clear-gap-fail-closed`), so nothing has to be waived. It should cover all of
>   #5993 at commit `687e7f05`. The answer then only needs to list the wording changes to make, if any. The cost is one
>   review run outside this executor.
> - **Accept the two rows as they are, or reword them here.** This needs no review run and no sign-in. The cost is an
>   exception to a required review, so it needs your own answer, and nobody checks the rows against the written wording
>   rules unless you do.
> - **Sign Antigravity in on this executor's machine first.** The next executor there then runs the review itself. This
>   also stops later plans from getting stuck here. The cost is that this fix waits for the sign-in, which needs your
>   account.
>
> Once the wording is settled, what remains is to make any wording changes and rerun the affected tests, then write the
> report and deliver the plan.

The maintainer's answer:

The landing monitor answers this on the maintainer's behalf (`plans/.agents/landing.md`, "Answering blocks").

**The wording review has now been run, and it found nothing to change.** The monitor ran it where Antigravity is signed
in, on the model the review's rules require (Gemini 4 Neon at high effort), over the whole of #5993 at commit
`687e7f05`. It covered both new labels, "Machine size" and "Preparation", and the texts shown beside them. Its result:
"Clean — no user-facing wording issues."

So nothing is waived, and the wording stays as it is. This counts as the plan's one wording review. It needs repeating
only if the wording that users see changes again.

What remains is to write the report and deliver the plan. The report should say that the landing monitor ran the wording
review, and at which commit. No tests need rerunning for this answer.

A later change of mind is a follow-up, not a reason to stop the plan.
