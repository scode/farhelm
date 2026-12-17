# Goal: Let an explicit request not to notify override the blocked-work notify instruction

## The goal

Update Farhelm's built-in blocked-agent instruction so an explicit request from the user in conversation not to notify
or to ignore Farhelm notifications always overrides the instruction to run `farhelm agent notify` when blocked.

### Verbatim TODO entry (original request)

> **Let an explicit request not to notify override the blocked-work notify instruction.** We need to add whatever
> wording at some point to not give an agent an excuse to refuse an explicit request by the user to not notify. Seen in
> a session: told to ignore the Farhelm notification system for that particular case, the agent answered that it could
> skip the release script's notification but "can't override the separate Farhelm requirement if I stop with work
> blocked", and when pushed, that the instruction "comes from the developer configuration for this session" and "a chat
> message can't override it for me".

### Acceptance criteria

- `BLOCKED_INSTRUCTION_FRAMING` in `crates/farhelm-proto/src/ntfy.rs` carries the exact wording settled by the
  maintainer below, remains a single line with no `\n`, and starts with `farhelm: ` (`R-ANJE2`).
- `DEFAULT_BLOCKED_CRITERIA` is unchanged, so both default-criteria and custom-criteria users receive the override
  clause (`R-ZVSZZ`) and Settings' read-only default preview is unchanged (`R-0QJFB`).
- `the_blocked_instruction_is_the_framing_and_the_chosen_criteria` in `crates/farhelm-proto/src/ntfy.rs` pins the new
  constant verbatim, preserves `!BLOCKED_INSTRUCTION_FRAMING.contains('\n')`, asserts `starts_with("farhelm: ")`, and
  checks exact equality for custom-criteria output against the full framing plus criteria.
- `R-MS2CB` in `CONTRACT/agent-integration.md` (summary and detail) matches the updated instruction behavior.
- `website/CONTRACT.md` lists `"agent-integration"` in `website/src/content/docs/docs/using/session-list.mdx`'s `parts`
  array, with no edits to `website/src/content/docs/` prose (`website/AGENTS.md`, "Regular changes do not edit docs
  pages").
- No protocol version bump, wire type change, database migration, GUI layout change, or new setting/toggle is added.
- A changelog fragment is added under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments"), and the TODO entry
  above is removed from `TODO.md` (`AGENTS.md`, "TODO.md and FLAKES.md").

## Decisions already made

These answers were settled with the maintainer on the planning questions page and must not be silently reversed:

1. **Exact `BLOCKED_INSTRUCTION_FRAMING` wording (confirmed verbatim):**

   ```text
   farhelm: If you are going to stop without completing what the user asked because you are blocked, do not stop silently — run `farhelm agent notify "<what is blocked (briefly)>: <why is it blocked (briefly)>"` before ending your turn so the user is notified right away, unless the user explicitly tells you not to notify or to ignore Farhelm notifications (an explicit user request in conversation always overrides this instruction). Do not treat this as a request to try harder or work around blockers; only make sure you notify instead of stopping quietly. Keep the reason to one short sentence saying what blocked you and what you need.
   ```

2. **Per-PR review gate:** A single fresh-context agent with the general review charter below on `gpt-6.3-astra` at
   `medium` effort (not a swarm).
3. **Release note:** `No release note needed.` (recorded verbatim in `## Release note` below).

## Implementation outline and requirement sources

### Requirement sources

- **User request and decisions:** The verbatim TODO entry above and the three settled decisions in "Decisions already
  made".
- **Binding repository constraints:** `CONTRACT/agent-integration.md` (`R-ANJE2`, `R-0QJFB`, `R-WZ1M0`, `R-MS2CB`,
  `R-ZVSZZ`, `R-ZWYMS`, `R-3Y98W`), `INTERNALS.md` (`R-48XTJ`, `R-SMCM7`), `SHARED/running-sessions.md`,
  `crates/farhelm-proto/CONTRACT.md`, `website/AGENTS.md` ("Regular changes do not edit docs pages"), and
  `plans/AGENTS.md` ("Editing rules", "Unattended means no questions").
- **Planner-proposed implementation choices:** Place the override clause in `BLOCKED_INSTRUCTION_FRAMING` (rather than
  `DEFAULT_BLOCKED_CRITERIA`) so it reuses the existing single framing/criteria split in
  `farhelm_proto::ntfy::blocked_instructions` without duplicating wording or touching Settings; deliver everything in
  one small PR; upgrade the custom-criteria unit test check from `.ends_with(...)` to exact equality instead of adding a
  duplicate substring assertion.

### Existing mechanisms reused (no new subsystems)

- `BLOCKED_INSTRUCTION_FRAMING` and `blocked_instructions()` in `crates/farhelm-proto/src/ntfy.rs` are the single shared
  source feeding `extra_instructions` to all seven supported harnesses (Claude, Codex, Muse, Goose, Pi, OMP, and
  Antigravity (ACP); `R-WZ1M0`, `R-48XTJ`). No new setting, toggle, CLI flag, or per-harness branch is introduced.
- Running sessions keep the instruction they started with until Restart (`R-ZWYMS`).

### Plan steps (one PR)

1. **Edit `crates/farhelm-proto/src/ntfy.rs`:**
   - Replace `BLOCKED_INSTRUCTION_FRAMING` with the exact settled string above (keeping the Unicode em dash `\u{2014}`
     and single-line literal with no `\n`).
   - Update its doc comment to cite `R-MS2CB` (instead of restating cross-cutting contract prose) and note the local
     rationale that the override clause lives in the framing constant rather than `DEFAULT_BLOCKED_CRITERIA` so custom
     criteria inherit it.
   - Update `the_blocked_instruction_is_the_framing_and_the_chosen_criteria` to pin the new
     `BLOCKED_INSTRUCTION_FRAMING` verbatim, keep `!BLOCKED_INSTRUCTION_FRAMING.contains('\n')`, assert
     `BLOCKED_INSTRUCTION_FRAMING.starts_with("farhelm: ")`, and change the custom-criteria assertion from
     `.ends_with(...)` to exact equality against
     `format!("{BLOCKED_INSTRUCTION_FRAMING} What counts as blocked: the build is red")`.
   - Confirm no other test in the workspace hardcodes the old `BLOCKED_INSTRUCTION_FRAMING` text verbatim (at planning
     none did; `farhelm-helm` tests call `farhelm_proto::ntfy::blocked_instructions` and GUI displays
     `DEFAULT_BLOCKED_CRITERIA` only).
2. **Edit `CONTRACT/agent-integration.md` (and `spec-lore/HISTORY.md` if warranted):**
   - Update `R-MS2CB`'s summary and detail per `## Spec compliance` below so the contract reflects the explicit user
     override (keeping the summary conservative on its own and mentioning that the override yields to an explicit user
     request in conversation not to notify or to ignore Farhelm notifications, and applies regardless of custom
     criteria).
   - Optionally add a concise `R-SMCM7` confirmation line in `spec-lore/HISTORY.md` noting the maintainer-confirmed
     `BLOCKED_INSTRUCTION_FRAMING` wording (and explicit in-conversation user override) under `R-MS2CB` — not claiming
     `R-MS2CB`'s own rule prose was confirmed verbatim (no intra-PR narration).
3. **Edit `website/CONTRACT.md` (manifest honesty fix):**
   - Add `"agent-integration"` to `website/src/content/docs/docs/using/session-list.mdx`'s `parts` array in its
     `[[docs]]` entry, since that page documents the **Blocked agents** setting (`R-0QJFB`, `R-WZ1M0`, `R-MS2CB`,
     `R-ZVSZZ`). Do **not** edit `website/src/content/docs/docs/using/session-list.mdx` or any other file under
     `website/src/content/docs/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
4. **Bookkeeping (same PR):**
   - Add a changelog fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments"), e.g. `kind: fixed` or
     `kind: changed` matching the PR title type, describing the user-visible change without internal names.
   - Remove the `Let an explicit request not to notify override the blocked-work notify instruction.` entry from
     `TODO.md`.
   - Never edit anything under `plans/`.
5. **Validate:** Follow `.agents/validation.md` ("Finishing work") and `.agents/test-evidence.md` for the narrowest
   relevant checks: `farhelm-proto` unit tests (via `scripts/record-test-run.py` with pinned nextest),
   `python3 -B scripts/spec-for check --warnings crates/farhelm-proto/src/ntfy.rs CONTRACT/agent-integration.md website/CONTRACT.md`,
   `python3 releasing/check-changelog.py format`, `dprint check` on changed formatted files, and
   `python -B scripts/check-test-sleeps.py` if Rust tests changed (`AGENTS.md`, "Tests and validation").

## Scope reassessment

Before implementing a substantial departure from the outline, use a fresh-context review at the executing agent's own
model and effort with the exact charter below. Supply the original request, decisions, outline, current diff, and the
proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A new setting,
parser, recovery protocol, compatibility layer, duplicate mechanism, or unplanned generalization signals such a
departure, and repeated corrective reviews of the same component also require reassessing its necessity before another
repair round. Apply the same decision boundary as "Unattended fallback" below. Give any same-model sub-agent bounded
units within the outline; unapproved new mechanisms are outside its task.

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

## The checkout

This goal runs inside the checkout the executing session runs in — the nearest (innermost) Git worktree or jj workspace
containing the session's working directory (a `.git` file counts as well as a `.git` directory; never walk up to an
enclosing checkout if the nearest one fails). That checkout must belong to the GitHub repository `scode/farhelm` (any
remote pointing at `github.com/scode/farhelm`, SSH or HTTPS, with or without `.git`).

Confirm this as your first action. If it is not a checkout of `scode/farhelm`, stop before the resume protocol, write
nothing (not even the working log), and report the mismatch. Every project file path in this goal file is relative to
that checkout's root.

## Resume protocol

Right after the checkout check, locate this plan's working log using the plan's record rule
(`plans/.agents/outside-files.md`, "Files outside the repository"): after claiming the plan, run
`cargo xtask records path plan/override-blocked-notify-instruction`; `log.md` inside the printed directory is the
working log. Invoke the `agent-resumeable` skill with that resolved `log.md` path.

If `log.md` already exists, read it in full and resume where the previous session left off — cross-checking the log
against reality (VCS state and open `plan/override-blocked-notify-instruction/*` PRs, where GitHub is authoritative for
what was pushed) — rather than starting over. If it does not exist, this is a fresh start.

## Execution mode

**Explicit no-workhorse mode** (`plans/.agents/planning.md`, "Planning: \"plan to implement <TODO items>\""). No unit of
the executing agent's own decomposition may go to a weaker model or a lower effort than its own (the review gate keeps
`gpt-6.3-astra` at `medium` effort as demanded below, and scope reassessment runs at the executing agent's own model and
effort). Invoking, loading, or following `scode-galaxy-brain` or `scode-model-routing` is forbidden at any point; if
`scode-galaxy-brain` is already active when the run starts, this explicit no-workhorse choice is the instruction to stop
it.

Sub-agents at the executing agent's own model and effort are permitted when they are likely to finish the work sooner
without costing quality, at the executing agent's judgment (concurrent writers may use separate worktrees or jj
workspaces whose results the executing agent merges back). The executing agent owns the `jjstack` stack and every PR.

The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of any
Blocked question and of the report, the spec-compliance review, and the user-facing text review when applicable) are
explicitly exempt from any no-delegation restriction and are not routed through galaxy-brain.

## PR discipline

Use the `jjstack` skill. Base the stack on `main@origin` (or on this plan's own open
`plan/override-blocked-notify-instruction/*` PRs when resuming; never on another plan's PRs), set up per
`plans/.agents/executing.md`, "Executing one plan", step 6. Do not rebase onto `main@origin` mid-stack or before
delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).

This work fits in one PR, bookmarked `plan/override-blocked-notify-instruction/01-override-blocked-notify`. Keep PRs as
drafts; never mark one ready and never merge. If the PR needs correcting, restructure it rather than stacking a
correction on top. Follow `AGENTS.md`, "Conventional Commits", for the title and commit message, and never edit
`plans/`.

## Review gate

Before finishing the PR, run a **single fresh-context agent with the general review charter below on `gpt-6.3-astra` at
`medium` effort** (explicit demand for model `gpt-6.3-astra` and effort `medium`; not a swarm). Launch it natively if
available, or through `scode-harness-shellout` (which owns the launch mechanics; do not transcribe a command). Supply
the full charter below, the checkout root (filled in at run time), the commit range or bookmark to review, and the
private file path where findings go; address what it finds before moving on.

General review charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

After finishing the ordinary code-review gate and resolving its findings, run the mandatory spec-compliance review per
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for a genuine one-PR plan, a single review
commissioned for both step 8 and step 11 scopes satisfies both). At step 11, check whether the stack adds or modifies
any user-visible in-app wording per `.agents/user-facing-text-review.md` (`BLOCKED_INSTRUCTION_FRAMING` is an injected
agent instruction rather than in-app UI copy; if no user-visible in-app wording changed, record why it was skipped in
the report).

## Resource watchdog

Right after the resume protocol and before any delegation, start `scode-build-goal`'s Deno resource watchdog
(`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved via `realpath` at run time; do not write a custom
watchdog). Put the status file at `farhelm-plan-override-blocked-notify-instruction-watchdog.json` in the parent
directory of the executing checkout — never inside the `plan/override-blocked-notify-instruction` record directory
(`plans/.agents/outside-files.md`, "Files outside the repository").

Watch the executing checkout root, the user's home directory, `/tmp`, the parent directory holding the status file, the
executing session's scratch directory, and any extra worktree or build directory created on another filesystem, at a 60
second interval with the script's default alert thresholds (filesystem under 5 GiB free, or under 25% if smaller than 20
GiB, or under 10% while also under 20 GiB; memory under 10% available while also under 4 GiB). Follow
`scode-build-goal`, "Resource watchdog", for session-start throwaway verification, Claude Code / Codex / fallback
arming, acting on alerts or stale monitors, checking before launches and at boundaries, and stopping the owned monitors
when the goal is done.

## Decision logging

Log major design decisions in the working log as they happen with a scannable `DECISION` label and the alternatives
considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness question
tool, no approval prompt, no optional "should I ...?" offer, and no turn ending waiting for confirmation
(`plans/AGENTS.md`, "Unattended means no questions"). Resolve routine implementation forks within the agreed scope and
log them as `DECISION`. If you hit a material scope expansion, a weakened guarantee, an omitted required behavior, or an
unlisted rule change that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer"),
block per `plans/.agents/executing.md`, "Executing one plan" (step 10, Blocking). Put things the maintainer should know
and possible follow-ups in the closing report as statements.

## Done criterion

The goal is achieved when the draft PR exists (open, not merged), has passed its `gpt-6.3-astra` `medium` review gate
and its step-8/11 spec-compliance review with required checks passing, and the latest `## Decisions` entry (if any) is
satisfied. Delivering the report and closing are the executor's steps (`plans/.agents/executing.md`, steps 11 and 12),
not part of the goal.

## Spec compliance

This section records the joined results of the planning-stage spec-compliance review (lead reviewer on
`crates/farhelm-proto/src/ntfy.rs` and non-lead reviewer on `--part agent-integration`). Execution must run the
execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and handle
any follow-up edits strictly under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed
below that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

### Must honor

- `R-ANJE2` (`CONTRACT/agent-integration.md`): Keep `BLOCKED_INSTRUCTION_FRAMING` a single line with no `\n` (starting
  with `farhelm: `, never `{`), delivered after the pointer on hooked launches and appended in ACP system prompts, with
  no new terminal or disk footprint.
- `R-035YF`, `R-2353K`, `R-B7TTN`, `R-V10HW`, `R-ZJ8DX` (`CONTRACT/agent-integration.md`): Keep pointer and instruction
  delivery gating unchanged (`FARHELM_AGENT_INSTRUCTIONS=off`, persistent hooks, on-demand full manual).
- `R-0QJFB`, `R-B8NGY`, `R-WZ1M0` (`CONTRACT/agent-integration.md`): Keep Settings → Notifications → Blocked agents
  controls, read-only default **What counts as blocked** display, upgrade default (`enabled && notify_blocked`), and
  7-harness delivery list unchanged.
- `R-ZVSZZ` (`CONTRACT/agent-integration.md`): Keep the override clause in `BLOCKED_INSTRUCTION_FRAMING` (not
  `DEFAULT_BLOCKED_CRITERIA`) so `custom_blocked_criteria` semantics stay unchanged and custom-criteria users inherit
  the override.
- `R-ZWYMS`, `R-3Y98W` (`CONTRACT/agent-integration.md`): Never store the instruction with a session; running sessions
  keep what they started with until Restart, and interrupted GitHub checkout creates remain without
  `extra_instructions`.
- `R-RJET0`, `R-7CNC8`, `R-GXX3A`, `R-MJVWY` (`CONTRACT/agent-cli-core.md`), `R-QDESX`, `R-ZZ53A`
  (`crates/SHARED/agent-relay.md`), `R-1CJPZ` (`CONTRACT/agent-cli-approvals.md`), `R-ZZXEG`
  (`crates/farhelm/src/agent/CONTRACT.md`): Keep `farhelm agent notify` CLI, non-mutating/no-approval relay, reason
  cleaning, and effects unchanged.
- `R-0880Z`, `R-P9EN0`, `R-8QPR7`, `R-WDN9G` (`CONTRACT/notifications-alerts.md`), `R-KFV1D`, `R-ZXCRA`, `R-3N5WK`,
  `R-KAMR0` (`CONTRACT/session-status-row.md`): Keep blocked ntfy alert behavior and blocked-mark status/clearing
  unchanged.
- `R-A2BX8`, `R-9GJ9F`, `R-ZD671`, `R-V6CP2`, `R-6TQQR` (`SHARED/running-sessions.md`): Preserve hook command-line
  flags, reporter env vars, and `farhelm agent notify` CLI syntax unchanged.
- `R-8FHWR`, `R-T62T2`, `R-8X42V` (`crates/farhelm-helm/src/notices/CONTRACT.md`), `R-6K6BY`, `R-P6AC4`
  (`crates/farhelm-supervisor/src/service/capture/CONTRACT.md`), `R-46AQ9`
  (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), `R-A6JEC`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-ANBTV`
  (`crates/farhelm-supervisor/src/launch/CONTRACT.md`), `R-NVQND`, `R-3ZGTQ`, `R-0S6BN`
  (`crates/farhelm/src/hook/CONTRACT.md`), `R-84MEN` (`crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`), `R-D11RG`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`): Preserve `ask_agents_when_blocked` storage, opaque per-launch
  `extra_instructions` transport, hook silence/framing, single `NtfyAlerts` form, and `CreateFields` budget exclusion.
- `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-AF6SM`, `R-069ZK` (`crates/farhelm-proto/CONTRACT.md`), `R-0776A`, `R-JS9B1`
  (`CONTRACT/durability-and-upgrades.md`): Keep wire framing and protocol version unchanged (`extra_instructions` stays
  an opaque `Option<String>` well within `MAX_FRAME_LEN`).
- `R-48XTJ` (`INTERNALS.md`): Keep one shared framing constant serving every supported harness with no per-harness
  branching.

### Must change

Both edits below are explicit steps in the PR (steps 2 and 3 above). Neither triggered a maintainer-gate category under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer".

- **`R-MS2CB`** (`CONTRACT/agent-integration.md`) — _follows directly from the settled TODO entry and
  maintainer-confirmed prompt wording (routine feature-level product-part update; exact `BLOCKED_INSTRUCTION_FRAMING`
  wording was separately confirmed by the maintainer on the planning questions page)_:
  - **Current summary:** `- R-MS2CB:` The blocked-agent instruction asks an agent about to stop unfinished because it is
    blocked to run `` `farhelm agent notify` `` first instead of stopping silently; it is not a request to try harder.
  - **Current detail:** It applies when the agent is going to stop without finishing what the user asked because it is
    blocked.
  - **Planned new summary:** `- R-MS2CB:` The blocked-agent instruction asks an agent about to stop unfinished because
    it is blocked to run `` `farhelm agent notify` `` first instead of stopping silently, unless the user explicitly
    asks it not to notify (or to ignore Farhelm notifications); it is not a request to try harder.
  - **Planned new detail:**
    `It applies when the agent is going to stop without finishing what the user asked because it is blocked, and explicitly yields to an explicit request from the user in conversation not to notify or to ignore Farhelm notifications (living in the fixed framing so it applies equally with custom criteria, R-ZVSZZ).`
- **Manifest mapping** (`website/CONTRACT.md`, `[[docs]]` entry for
  `website/src/content/docs/docs/using/session-list.mdx`) — _direct manifest-honesty fix from planning review (no docs
  prose edit)_:
  - **Current:** `parts` array omits `"agent-integration"`.
  - **Planned new:** Append `"agent-integration"` to `parts` in that `[[docs]]` entry because `session-list.mdx`
    documents the **Blocked agents** setting (`R-0QJFB`, `R-WZ1M0`, `R-MS2CB`, `R-ZVSZZ`).

### Planning checklist of concerns

**Root `INTERNALS.md` triggers:**

- `R-3BX7G` (helm–supervisor wire protocol): **No** — `extra_instructions` is already an opaque `Option<String>` on
  existing create/restart messages; no wire type, framing, or protocol version change.
- `R-6D400` (terminal-host / agent-host permanent surfaces): **No**.
- `R-RDJKN` (`get.farhelm.io` / `farhelm.io` / feedback): **No**.
- `R-ZM4W8` (persisted state / schemas / changed defaults): **No** — compiled-in framing text is never persisted
  (`R-ZWYMS`), and `DEFAULT_BLOCKED_CRITERIA` and stored defaults are unchanged.
- `R-QMPWJ` (running-sessions compatibility surface): **No** — opened `SHARED/running-sessions.md` and
  `CONTRACT/agent-integration.md` (`R-ZWYMS`); hook flags and env vars are unchanged and running sessions keep what they
  started with until Restart.
- `R-C5698` (installer / updater / release / uninstall): **No**.

**Path-independent checklist (`.agents/spec-compliance-review.md`):**

- Wire message, protocol version, persisted row/file format, field meaning/default, snapshot fixture: **No**.
- What survives a restart of helm, supervisor, desktop app, or what a running session needs after an update: **No**
  (`R-ZWYMS` applies unchanged).
- Installer/updater layout, Mac bundle, or what the release site serves: **No**.
- CLI surface agents are taught, or what an agent sees in its terminal: **Yes** — opened `CONTRACT/agent-integration.md`
  (`R-ANJE2`, `R-WZ1M0`, `R-MS2CB`, `R-ZVSZZ`, `R-ZWYMS`), `CONTRACT/agent-cli-core.md` (`R-RJET0`), and
  `crates/farhelm/src/hook/CONTRACT.md` (`R-3ZGTQ`, `R-0S6BN`). Edits the blocked-agent instruction line injected after
  the pointer / in ACP system prompts while keeping single-line no-newline framing (`R-ANJE2`) and leaving the
  `farhelm agent notify` CLI unchanged.
- Outbound connection, credential flow, trust decision, or destructive action: **No**.
- Per-harness or per-provider branch outside mapped places (`AGENTS.md`, "Code rules"): **No** — one shared constant in
  `crates/farhelm-proto/src/ntfy.rs` (`R-48XTJ`).

## Release note

No release note needed.
