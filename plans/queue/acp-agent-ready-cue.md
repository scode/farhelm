# Goal: Give a clear visual signal when an ACP agent has started

## The goal

Make the startup-to-ready (and failed-start) lifecycle of a directly integrated agent (ACP) unmistakably clear in the
session view, hide pre-start output once the agent reaches `Ready`, silence quiet startup protocol noise, queue
type-ahead prompts locally while starting, and replace the prompt editor with a calm status line if the agent fails to
open or keep its protocol session.

### Acceptance criteria

1. **Truthful protocol-neutral phase on the direct-agent wire (`farhelm-proto`, `farhelm-supervisor`):**
   - Add fieldless `DirectAgentPhase` (`Starting`, `Ready`, `Failed`, `SessionLost`) as a required field on
     `DirectAgentSnapshot` (no `#[serde(default)]`, per `R-5V0X2`) and live-only
     `DirectAgentOutput::PhaseChanged { phase }` (emitted on phase transitions to live viewers only, never written to
     the checkpointed transcript — **zero checkpoint format 1 changes**, because `AcpState.phase` and `self.error`
     already exist). Bump `PROTOCOL_VERSION`.
   - `DirectAgentOutput::validate` enforces `PhaseChanged` is live-only (not nested in `snapshot.transcript`), matching
     updated `R-6A50T` and proto tests.
   - `Core::direct_agent_phase()` maps `DriverPhase::NotStarted | DriverPhase::Starting` → `Starting`,
     `DriverPhase::Failed(_)` → `Failed`, `DriverPhase::Ready` with `self.error.is_some()` (a `Ready` agent that later
     loses stdout under `R-8SQ2T` while still running) → `SessionLost`, and `DriverPhase::Ready` with no error →
     `Ready`. Keeping `Failed` and `SessionLost` distinct ensures post-`Ready` protocol loss neither displays false
     `"startup failed"` wording nor re-exposes already-hidden `CheckoutPrep` notices (`R-0HQSX`, `R-0GZCQ`, `R-20EX4`,
     `R-P0G71`). `Ready` is reached only after `initialize`, `session/new|resume|load`, and `Configuring` (Guarded mode,
     model, effort) all succeed.
2. **Startup-to-ready visual progression in `DirectAgentView` (Option A):**
   - **Pinned turn header (`turn_header`):**
     - Before first snapshot (`!live`): `"connecting…"` (`Tone::Dim`).
     - If `exited()`: `"ended"` (checked ahead of `Failed`/`SessionLost` so a user's Stop during startup still reads
       `"ended"`).
     - While `phase == Starting`: amber `"◐ starting…"` (`Tone::Warning`, static — or if ever animated, ticker-driven
       ≤10 Hz respecting reduced motion per `R-4WW0S`), checked ahead of `last_turn()` so a Restart with carried
       transcript shows starting rather than stale `"turn N done"`.
     - If `phase == Failed`: red `"✕ startup failed"` (`Tone::Error`), checked ahead of `last_turn()`.
     - If `phase == SessionLost`: red `"✕ session lost"` (`Tone::Error`), checked ahead of `last_turn()`.
     - Once `phase == Ready` and no turn has started yet: green `"● ready"` (`Tone::Added`), with no duplicated `mode`
       text (the status footer already shows `mode`).
     - Once turns run / finish: existing `"turn N · working m:ss"` and `"turn N done"` continue unchanged.
   - **Composer activation:** While `Starting`, render the `›` prompt gutter dim (`Tone::Dim`); once `Ready`, activate
     it to `Tone::Prompt` (`theme::TERMINAL.ansi[14]`, strictly via `theme.rs` tokens per `R-ZXHK1`). Do not add a
     harness-named placeholder (`R-MVNCQ`, `R-48XTJ`), duplicated Enter/Shift+Enter hints, or an extra hairline rule.
   - **Pre-first-turn ready cue row in `local_rows()`:** When `live && phase == Ready && !exited` and no turn/prompt has
     started in the current run, render a crisp `"Agent ready"` cue row in `local_rows()` (not injected into
     `Transcript::rows()`) that disappears automatically once turn 1 starts (zero steady-state clutter or height cost).
3. **Pre-start output hidden once `Ready` (per-run) & protocol noise fixed:**
   - Pre-start `NoticeKind::CheckoutPrep` notices (shell startup stderr, managed-checkout progress, post-clone output)
     for the **current run** (after the last `--- restarted ---` separator, if any) stay visible while `Starting` and if
     startup `Failed`, and are **hidden once the current run reaches `Ready` (or `SessionLost`)**. Prior-run
     `CheckoutPrep` notices carried before `--- restarted ---` stay hidden so starting or failing a Restart never
     re-exposes an earlier run's checkout output (`R-20EX4`, `R-P0G71`, `R-TK73X`). No selective bash string filters and
     no collapsible startup-output drawer.
   - Recognize ACP `usage_update` notifications in `AcpDriver::on_update` and ignore them quietly instead of emitting
     `unhandled usage_update`.
   - Drop the duplicate leading `"· "` in `AcpDriver::unhandled()` (because `transcript.rs` already draws `Mark::Notice`
     `·` in the 2-cell gutter).
4. **Starting local queue & Failed / SessionLost composer replacement:**
   - **Local queueing while `Starting` (`R-ATSYP`, `R-89Q4W`):** `DirectAgentView::can_send()` requires
     `phase == Ready`, so prompts submitted while `Starting` queue locally in `self.queued` (droppable with `Esc` in an
     empty editor) and flush automatically in order when `PhaseChanged { Ready }` (or a `Ready` snapshot) arrives.
   - **Failed / SessionLost composer replacement (`R-0HQSX`, `R-A70GF`, `R-40VYY`):** When `phase` is `Failed` or
     `SessionLost` (even while the process is still alive), hide the prompt editor and render a calm, truthful neutral
     status line (`"The agent could not start. Its transcript stays here."` for `Failed`;
     `"The agent stopped responding. Its transcript stays here."` for `SessionLost` — never overpromising
     `Restart with`, per `R-A6JEC`, `R-3CZP5`, `R-1DHJ0`, `R-0B625`), drop any waiting local queued or in-flight prompts
     with the unsent-prompt note in both `drop_unsendable()` and `settle_stale()` (`R-A70GF`, so reconnecting to a
     failed/lost snapshot never restores an unsettled prompt into a hidden editor), refuse new submits, and have
     `forward_focus()` skip `Failed` and `SessionLost` alongside `inert` and `exited` so focus stays on the transcript
     scroll stop (`R-40VYY`, `R-8GH0R`).
5. **Specs, manifests, history, docs, tests, and TODO:** Apply every spec edit and manifest fix in `## Spec compliance`
   (including the `R-8SQ2T` and `R-A70GF` summary defect fixes), record the maintainer's decisions in
   `spec-lore/HISTORY.md` (`R-4DGJ9`), update `website/src/content/docs/docs/using/work-in-a-session.mdx`,
   `website/src/content/docs/docs/agents/antigravity.md`, `website/src/content/docs/docs/using/start-a-session.mdx`, and
   `website/src/content/docs/docs/using/keyboard-shortcuts.mdx`, add proto/supervisor/GUI tests, and remove the covered
   `TODO.md` entry in the last code PR.

## Decisions already made

The maintainer settled these decisions during planning. Do not silently reverse them:

- **Ready cue presentation is Option A:** Turn header (`connecting…` → `◐ starting…` → `● ready` / `✕ startup failed`) +
  composer `›` gutter activation + pre-first-turn `"Agent ready"` cue row in `local_rows()` that disappears once turn 1
  begins.
- **Pre-start output handling is hide-on-ready:** Hide all pre-start `CheckoutPrep` output once the session reaches
  `Ready`, keeping it visible while `Starting` and if startup `Failed` (no brittle bash string filtering and no
  collapsible startup-output drawer). Still silence ACP `usage_update` and fix the duplicate leading dot in
  `unhandled()`.
- **Starting / Failed composer behavior:** Queue prompts locally while `Starting` (droppable with `Esc`, flushed on
  `Ready`) AND replace the composer with a calm, neutral failure line on `Failed` start while the process stays alive.
- **Product rules approved:** The maintainer approved the new startup-phase product rule in `CONTRACT/direct-agents.md`,
  the updates to `R-ATSYP` and `R-0HQSX` (`CONTRACT/direct-agents.md`), and the updates to `R-20EX4` and `R-P0G71`
  (`CONTRACT/checkouts.md`), recorded verbatim in `## Spec compliance`.
- **PR review gate:** Single fresh-context `gpt-6.2-sol` agent at `high` reasoning effort with the general review
  charter below.
- **Release note:** `No release note needed.` (recorded in `## Release note`; PRs still carry changelog fragments per
  `AGENTS.md`, "Changelog fragments").

## Implementation outline and requirement sources

### Requirement sources

1. **User request and later decisions (verbatim TODO + planning answers):**
   - TODO entry: _"Give a clear visual signal when an ACP agent has started. With the new experimental ACP support,
     there is no good signal that the agent has actually started: the transcript shows only the muted pre-start and
     protocol log lines (the experimental notice, shell startup stderr such as
     `bash: cannot set terminal process group (-1)` / `bash: no job control in this shell`, and
     `unhandled usage_update`), and then the agent is just running with no clear 'we're running' / ready cue or
     meaningful visual change in the UI before the first prompt."_
   - Maintainer direction on pre-start output: hide all pre-start output once protocol establishment finishes (`Ready`),
     keeping it visible while `Starting` and on `Failed` start, rather than selectively filtering bash strings.
   - Settled choices: Option A ready cue, local queue while `Starting`, calm failure line replacing composer on
     `Failed`, approved product rules in `## Spec compliance`.
2. **Binding repository constraints:**
   - `CONTRACT/direct-agents.md` (new rule, `R-ATSYP`, `R-0HQSX`, `R-P2FZ3`, `R-X7A0R`, `R-Z6HX9`, `R-TVR0D`,
     `R-Q52B9`), `CONTRACT/checkouts.md` (`R-20EX4`, `R-P0G71`), `CONTRACT/durability-and-upgrades.md` (`R-HECB1`,
     `R-JS9B1`, `R-5V0X2`, `R-0776A`, `R-7H7DZ`, `R-W79B6`), `CONTRACT/session-view.md` (`R-1DHJ0`, `R-HD5JQ`),
     `CONTRACT/sessions-lifecycle.md` (`R-0B625`), `CONTRACT/sessions-restart.md` (`R-TK73X`),
     `CONTRACT/session-status-row.md` (`R-4WW0S`, `R-973R7`), `CONTRACT/keyboard-focus.md` (`R-R6TZG`),
     `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/session-creation.md` (`R-158VX`), `INTERNALS.md` (`R-48XTJ`,
     `R-4DGJ9`).
   - Module contracts: `crates/farhelm-proto/CONTRACT.md` & `src/direct_agent/CONTRACT.md` (`R-6A50T`, `R-MG4R6`,
     `R-W3HK1`, `R-77XBE`, `R-7KWMV`) & `INTERNALS.md` (`R-BXCXR`),
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-ZE9PQ`, `R-N0Z5E`, `R-8SQ2T`, `R-A6JEC`, `R-3CZP5`,
     `R-AE47K`, `R-HADPJ`, `R-PS4ZX`, `R-GB1W8`) & `INTERNALS.md` (`R-05KGH`, `R-FTVTY`, `R-CR9TC`),
     `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`, `R-A70GF`, `R-48NJ4`, `R-CZFGC`, `R-67S0N`,
     `R-MVNCQ`, `R-P8XKC`, `R-XJGTX`) & `INTERNALS.md` (`R-40VYY`, `R-89Q4W`, `R-Q76YA`, `R-9AFFA`, `R-NZ6AQ`,
     `R-7Q1B1`), `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-ZXHK1`, `R-7KPFS`, `R-BHA03`, `R-N9C6S`,
     `R-YHQG8`, `R-XNP4W`, `R-S3PJN`, `R-MWZE0`), `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-8GH0R`, `R-C6Q1P`),
     `crates/gui/farhelm-gui/INTERNALS.md` (`R-6A4K7`).
3. **Planner-proposed implementation choices (with reasons):**
   - **Carry `DirectAgentPhase` on the direct-agent stream (not via `SessionStatus` or `Notice`):** `SessionStatus`
     arrives on a separate polling channel and conflates `Starting` with an active turn (`Running`); `Notice` enters
     Checkpoint Format 1. A 4-variant fieldless enum (`Starting`, `Ready`, `Failed`, `SessionLost`) on
     `DirectAgentSnapshot` + live-only `PhaseChanged` keeps snapshot/live state synchronized under one lock (`R-05KGH`)
     with zero checkpoint format change (`R-AE47K`) and keeps post-`Ready` protocol loss (`R-8SQ2T`) distinct from
     startup failure.
   - **Hide `CheckoutPrep` notices per run in the GUI once `Ready` (or `SessionLost`):** Keeping `CheckoutPrep` emitted
     normally on the supervisor preserves live clone/post-clone progress while `Starting` and full diagnostics if
     startup `Failed`, while filtering prior-run `CheckoutPrep` notices (before the last `--- restarted ---` separator)
     always and filtering the current run's `CheckoutPrep` notices once the current run reaches `Ready` or `SessionLost`
     gives a clean ready view with zero bash-message regexes and zero drawer state (keeping `RowCache` and `R-Q76YA`
     tail-follow accurate).
   - **Render the pre-first-turn `"Agent ready"` cue in `local_rows()`:** Avoids polluting `Transcript::rows()` or
     conflicting with live-only `PhaseChanged` across reconnects and Restarts; clears automatically once a turn or
     prompt begins in the current run.
   - **Reuse the existing `exited` composer-hiding path in `view.rs`:** Generalize `exited()` checks for composer
     hiding, `forward_focus`, `submit`, `drop_unsendable`, and `settle_stale` to `exited || failed || session_lost` so
     `Failed` and `SessionLost` share the exact same focus and queue-drop guarantees (`R-40VYY`, `R-A70GF`).

### Repository-grounded outline and PR shape

Shape as a clean linear stack of 2–3 bite-sized PRs:

1. **PR 1 — Direct-agent phase wire protocol (`farhelm-proto` and consumer compiles):**
   - `crates/farhelm-proto/src/direct_agent.rs`, `src/lib.rs`, `src/direct_agent/tests.rs`: add `DirectAgentPhase`
     (`Starting`, `Ready`, `Failed`, `SessionLost`), required `phase: DirectAgentPhase` on `DirectAgentSnapshot`, and
     `DirectAgentOutput::PhaseChanged { phase }` (rejected inside `snapshot.transcript` by `validate()`, pinned in
     `OUTPUT_TAGS` and `every_output_variant_is_covered` per `R-BXCXR`), and bump `PROTOCOL_VERSION` (plus any test
     fakes in `farhelm-helm-client` / `farhelm-gui` constructing `DirectAgentSnapshot`).
   - Co-changed specs: `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-6A50T`, `R-MG4R6`).
2. **PR 2 — Supervisor phase emission, `usage_update`, and `unhandled()` fix (`farhelm-supervisor`):**
   - `crates/farhelm-supervisor/src/direct_agent/runtime.rs`: compute `Core::direct_agent_phase()` mapping
     `DriverPhase::Failed(_)` → `Failed`, `DriverPhase::Ready` with `self.error.is_some()` → `SessionLost`,
     `DriverPhase::Ready` with no error → `Ready`, else `Starting`; populate `DirectAgentSnapshot.phase`; emit live-only
     `DirectAgentOutput::PhaseChanged { phase }` to `Core.fresh` (never `Core.transcript`, keeping Checkpoint Format 1
     and `v1/` goldens completely untouched) on transitions.
   - `crates/farhelm-supervisor/src/direct_agent/acp.rs`: ignore `"usage_update"` quietly in `on_update`, and remove the
     duplicate leading `"· "` in `unhandled()`.
   - Co-changed specs: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (add `DirectAgentPhase`/`PhaseChanged`
     contract under `R-ZE9PQ` or sibling rule, and fix `R-8SQ2T`'s summary defect so startup stderr `CheckoutPrep`
     notices appear in the summary line).
   - Unit tests in `acp/tests.rs` and `runtime/tests.rs` (including `usage_update`, `unhandled()` single dot,
     `PhaseChanged` live-only without modifying Format-1 checkpoints, and `R-8SQ2T` closed-stdout-after-`Ready`
     transitioning to `SessionLost`).
3. **PR 3 — GUI startup/ready/failed cues, hide-on-ready `CheckoutPrep`, local starting queue, failed/lost status line,
   specs, manifests, docs, and `TODO.md` removal (`farhelm-gui`, `website`):**
   - `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` & `view.rs`:
     - Track `phase: DirectAgentPhase` on `Transcript` (updated from `Snapshot` and `PhaseChanged`, with
       `snapshot.phase` authoritative on rebuild).
     - Hide prior-run `NoticeKind::CheckoutPrep` rows (before the last `--- restarted ---`) always, and hide the current
       run's `NoticeKind::CheckoutPrep` rows once `phase` is `Ready` or `SessionLost` while keeping them visible in
       `Starting` and `Failed` (keeping `RowCache`, selection, copy, and `follow_tail` / `R-Q76YA` consistent).
     - Update `turn_header`: `connecting…` (`!live`), `ended` (`exited()`), amber `◐ starting…` (`Starting`), red
       `✕ startup failed` (`Failed`), red `✕ session lost` (`SessionLost`), green `● ready` (`Ready` before a turn),
       existing turn labels otherwise; use only `theme.rs` / `Tone` tokens (`R-ZXHK1`) and accessible status text
       (`R-973R7`, `R-R6TZG`).
     - Dim `›` gutter in `composer()` while `Starting`, activate to `Tone::Prompt` on `Ready`.
     - Render pre-first-turn `"Agent ready"` cue row in `local_rows()` when `live && phase == Ready && !exited` and no
       turn/prompt has begun in the current run.
     - Gate `can_send()` on `phase == Ready` and call `flush()` when `Ready` arrives (`R-ATSYP`, `R-89Q4W`).
     - Extend composer-hiding, `submit` refusal, `drop_unsendable()` (`R-A70GF`), `settle_stale()` (`R-A70GF`), and
       `forward_focus()` (`R-40VYY`) to `Failed` and `SessionLost`, showing
       `"The agent could not start. Its transcript stays here."` for `Failed` and
       `"The agent stopped responding. Its transcript stays here."` for `SessionLost`.
   - GUI tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` covering all lifecycle states, Restart re-entering
     `Starting` without re-exposing Run 1's `CheckoutPrep`, current-run `CheckoutPrep` visible while `Starting`/`Failed`
     and hidden on `Ready`/`SessionLost`, pre-first-turn ready row clearing on turn 1, local queueing + `Esc` drop +
     flush on `Ready`, `Failed`/`SessionLost` composer replacement + `drop_unsendable`/`settle_stale` + focus validity.
   - Co-changed specs, manifests, history, docs, and TODO:
     - `CONTRACT/direct-agents.md` (new approved startup-phase rule, updated `R-ATSYP` summary & detail, updated
       `R-0HQSX`), `CONTRACT/checkouts.md` (updated `R-20EX4` summary & detail, updated `R-P0G71` summary & detail), and
       `spec-lore/HISTORY.md` (`R-4DGJ9`).
     - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (add `"checkouts"` to `implements`; update `R-F20D9`,
       `R-A70GF` including summary defect fix, and `R-P8XKC` detail) and `INTERNALS.md` (`R-40VYY`, `R-89Q4W`).
     - `website/CONTRACT.md`: add `"checkouts"` to `parts` for `website/src/content/docs/docs/agents/antigravity.md`.
     - `website/src/content/docs/docs/using/work-in-a-session.mdx` (lines 185–186, 208–209, 218, 221–225, 230),
       `website/src/content/docs/docs/agents/antigravity.md` (lines 121–123),
       `website/src/content/docs/docs/using/start-a-session.mdx` (lines 305–308), and
       `website/src/content/docs/docs/using/keyboard-shortcuts.mdx` (line 134).
     - Remove the covered `TODO.md` entry in this final code PR, and include changelog fragments per `AGENTS.md`,
       "Changelog fragments".

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort using the charter below verbatim. Supply the original request, decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A
new parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a
new mechanism that does the job of an existing one or a generalization the outline did not plan. A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the agreed
scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Give any same-model sub-agent bounded units within the
outline; unapproved new mechanisms are outside its task. If discovered mid-unit, leave that part unimplemented and
report the dependency back, with checks and incomplete work stated honestly.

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

This goal runs inside a checkout of `scode/farhelm`, identified by any remote pointing at GitHub repository
`scode/farhelm` (comparing host, owner, and name, SSH or HTTPS, with or without `.git`). The checkout is the nearest Git
worktree or jj workspace containing the session's working directory (a `.git` file counts as well as a `.git`
directory); an enclosing checkout is never tried after the nearest one fails. Confirm this first before the resume
protocol. If the nearest checkout is not `scode/farhelm`, stop before writing anything (no log, no edits) and report the
mismatch. Every repository path in this goal file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by rule (`plans/.agents/outside-files.md`, "Files
outside the repository"): run `cargo xtask records path plan/acp-agent-ready-cue` from the executing checkout root and
use `<record-dir>/log.md`. Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists, read
it in full and cross-check it against reality (VCS state, open `plan/acp-agent-ready-cue/*` PRs, and any `## Decisions`
entries appended to this plan file) before resuming where the previous session left off; if it does not exist, start
fresh. Follow `plans/.agents/executing.md`, "Executing one plan", for record pushes, resume check, and closing.

## Execution mode

**No-workhorse mode** (explicitly selected for this plan). Do not send any unit of your own decomposition to a weaker
model or a lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
any point; if `scode-galaxy-brain` is already active when this run starts, this explicit no-workhorse choice is the
instruction to stop it.

Same-model sub-agents at your own model and effort are allowed at your judgment when they help finish sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers might conflict, while you own the
`jjstack` stack and every PR). The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
check, the cold reads of any Blocked question and of the delivery report, and the mandatory spec-compliance reviews at
steps 8 and 11 of `plans/.agents/executing.md`), are exempt from any restriction on delegation and run as fresh-context
read-only native sub-agents on your own model. The per-PR review gate keeps the exact model and effort demanded below,
and the scope reassessment review runs at your own model and effort. When a demanded model is unavailable natively, use
`$scode-harness-shellout` for launch mechanics.

## PR discipline

- Build a linear stack of reviewable draft PRs using the `jjstack` skill on top of `main@origin` (or the plan's own open
  `plan/acp-agent-ready-cue/*` PRs when resuming, never another plan's PRs), per `plans/.agents/executing.md`,
  "Executing one plan".
- Name bookmarks `plan/acp-agent-ready-cue/<nn>-<short-name>`.
- Keep every PR a **draft**; never mark a PR ready and never merge.
- Before every push of a plan bookmark, run `queue status` and confirm the line still carries your claim id, then push
  the records (`plan/acp-agent-ready-cue` and `executor`) before pushing the bookmark (`plans/.agents/executing.md`,
  step 9).
- Restructure commits in the stack rather than stacking corrective commits on top, including any open PRs built by an
  earlier run of this plan.
- Never edit anything under `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md` and `.agents/test-evidence.md`). Run `python3 -B scripts/spec-for check` before creating or
  updating any PR that edits a spec file or rule-ID citation.
- Remove the covered `TODO.md` entry in the last code PR.

## Review gate

Before finishing any PR in the stack, run an independent review with a **single fresh-context `gpt-6.2-sol` agent at
`high` reasoning effort** (explicit demand — never substitute a weaker model or lower effort; launch natively if
supported or via `$scode-harness-shellout` without hardcoding a CLI command here). Give the reviewer the full charter
below, the executing checkout root, the exact commit range or bookmark to review, and a private findings file in your
scratch directory; give it none of the executing session's conversation:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding in the stack before moving on. Remember this gate runs **in addition to** the mandatory
spec-compliance review in `plans/.agents/executing.md`, steps 8 and 11.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's resource
watchdog (`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved via `realpath`) to monitor memory and
disk for the rest of the run:

- **What it watches:** Status file at `farhelm-plan-acp-agent-ready-cue-watchdog.json` in the parent directory of the
  executing checkout (never inside the `plan/acp-agent-ready-cue` record directory, per
  `plans/.agents/outside-files.md`). Pass `--path` for the executing checkout root, `$HOME`, `/tmp`, the directory
  holding the status file, your scratch directory, and any worktree/build directory on another filesystem. Sampling
  interval: 60 seconds, with the script's default thresholds (disk under 5 GiB free or under 25% on volumes <20 GiB, or
  under 10% while <20 GiB; memory/cgroup under 10% available while <4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor at the maximum 30-minute timeout; keep both
  in step and run `check` after re-arming.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample ...`, as two separate
  runs via `skillette-codex-wake-on-exit`, then run `check`. On exit 10, acknowledge, re-arm observer (and restart
  sampler on `STALE`), run `check`, and act.
- **Verification:** Once per session before starting the real monitors, verify the delivery mechanism on throwaway
  status files in your scratch directory with `--interval 5` (`--synthetic-alert`, killing the sampler `pid`, and
  `--stall-after 2` for `STALE`), then stop the throwaway runs.
- **Fallback:** If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `watchdog check --status <file>` before every workload launch and at natural boundaries. Without
  `deno`, pause launches until installed.
- **Acting on it & lifecycle:** On `ALERT`/`WORSE` or failing `check`, pause launches, reclaim owned worktrees/caches,
  and resume only once `check` passes (or record as a blocker if nothing owned can free enough). On `STALE`/`ERROR`/dead
  sampler, stop any hung sampler (`pid` in status file) and restore monitoring before launching. Record handles, watched
  paths, and mechanism in `log.md`; stop owned monitors on close.

## Decision logging

Log consequential design or implementation decisions in `log.md` as they happen with a scannable `DECISION` label,
stating the alternatives considered and why you picked the chosen path.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential ones as `DECISION`. Remove
unnecessary planner-invented machinery when the requested behavior and repository constraints still hold.

Never ask the maintainer anything in conversation — not a direct question, not a harness question tool prompt, not an
optional "want me to also…?" offer (`plans/AGENTS.md`, "Unattended means no questions"). Every fork either stays within
settled decisions and specs (decide, log as `DECISION`, carry on) or requires a decision only the maintainer can make (a
material scope expansion, weakened guarantee, omitted required behavior, or an unapproved change to a root product rule
or approval-conditioned rule), in which case push consistent work and **block** per `plans/.agents/executing.md`,
"Executing one plan", step 10. Things the maintainer should know and possible follow-ups go into the delivery report as
statements, never as questions or blocks.

## Done criterion

The goal is achieved when a linear stack of draft `plan/acp-agent-ready-cue/*` PRs exists on top of `main@origin`, every
PR has passed its `gpt-6.2-sol` high review gate and the required validation, every planned spec edit and the `TODO.md`
removal are included, and the latest `## Decisions` entry (if any) is satisfied. Running the whole-stack spec-compliance
review and delivering the report are the executor's closing steps (`plans/.agents/executing.md`, steps 11–12), not part
of this goal.

## Spec compliance

Execution must run the mandatory spec-compliance review (`.agents/spec-compliance-review.md`) on every PR that edits a
spec file and on the whole stack before delivery (`plans/.agents/executing.md`, steps 8 and 11). Any rule change not
listed under **Must change** below, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need
the maintainer"), is a block (step 10).

### Must honor

- `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-W3HK1`, `R-D8EV6`, `R-AF6SM`, `R-KMQPJ` (`crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `crates/farhelm-proto/src/grid/CONTRACT.md`) and `R-5V0X2`,
  `R-HECB1`, `R-JS9B1`, `R-0776A`, `R-7H7DZ`, `R-W79B6` (`CONTRACT/durability-and-upgrades.md`): bump `PROTOCOL_VERSION`
  for `DirectAgentSnapshot.phase` and `DirectAgentOutput::PhaseChanged`, with no cross-version decode shim or
  `#[serde(default)]`.
- `R-77XBE`, `R-7KWMV` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`) and `R-BXCXR`
  (`crates/farhelm-proto/src/direct_agent/INTERNALS.md`): keep decode bounds intact and cover `PhaseChanged` in
  `OUTPUT_TAGS` and `every_output_variant_is_covered`.
- `R-AE47K`, `R-HADPJ`, `R-PS4ZX` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-FTVTY`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): do not alter Checkpoint Format 1 or write `PhaseChanged`
  into `CheckpointV1Out.runtime.transcript`; keep all `v1/` goldens adopting unchanged.
- `R-N0Z5E`, `R-A6JEC`, `R-3CZP5` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-158VX`
  (`CONTRACT/session-creation.md`), `R-1DHJ0` (`CONTRACT/session-view.md`), `R-0B625`
  (`CONTRACT/sessions-lifecycle.md`): reach `Ready` only after `initialize`, session open/resume/load, and `Configuring`
  all succeed; map `R-8SQ2T` post-`Ready` closed-stdout errors (`self.error.is_some()`) to `Failed`; keep `exited()`
  ahead of `Failed` so Stop during startup reads `"ended"`; keep the failed-start status line neutral (never
  overpromising `Restart with`).
- `R-GB1W8` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): ignore ACP `usage_update` quietly and drop the
  duplicate leading `"· "` in `unhandled()`, keeping genuinely unknown updates shown once as dim non-fatal notices.
- `R-ZE9PQ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-05KGH`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-48NJ4`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): capture snapshot and live `PhaseChanged` receiver under one
  lock; keep catch-up snapshot-first.
- `R-CR9TC` (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-48XTJ` (`INTERNALS.md`), `R-MVNCQ`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): keep `DirectAgentPhase` protocol-neutral and keep all code
  under `direct_agent/` free of harness names or per-harness branching.
- `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): use only `crates/gui/farhelm-gui/src/theme.rs` /
  `Tone` tokens (`Tone::Dim`, `Tone::Warning`, `Tone::Added`, `Tone::Error`, `Tone::Prompt`), never literal hex/RGB
  values.
- `R-TVR0D` (`CONTRACT/direct-agents.md`), `R-07RYQ` (`CONTRACT/security.md`), `R-67S0N`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-7KPFS`, `R-BHA03`, `R-N9C6S`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): any host/agent text shown in the surface goes through
  `HostText`/`HostSentence`.
- `R-4WW0S`, `R-973R7` (`CONTRACT/session-status-row.md`), `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-YHQG8`,
  `R-XNP4W`, `R-S3PJN`, `R-MWZE0` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): pair every phase glyph/color
  with accessible status text, and keep `"◐ starting…"` static (or ticker-driven ≤10 Hz respecting reduced motion).
- `R-8GH0R`, `R-C6Q1P` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), `R-7Q1B1`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-CZFGC`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): keep the transcript scroll stop keyboard-reachable when the
  composer is hidden on `Failed` and never focus an undrawn editor.
- `R-X7A0R`, `R-P2FZ3`, `R-Z6HX9`, `R-Q52B9` (`CONTRACT/direct-agents.md`), `R-XJGTX`, `R-P8XKC`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-Q76YA`, `R-9AFFA`, `R-NZ6AQ`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-TK73X` (`CONTRACT/sessions-restart.md`), `R-6A4K7`
  (`crates/gui/farhelm-gui/INTERNALS.md`), `R-4DGJ9` (`INTERNALS.md`): keep quiet experimental marks, terminal text-size
  scaling, copy semantics, accurate tail-following across `CheckoutPrep` hiding, Restart separator behavior, no redraws
  during prepaint, and `spec-lore/HISTORY.md` updated.

### Must change

1. **New rule in `CONTRACT/direct-agents.md`** (under **The surface**) — **maintainer-approved at planning**
   - **Current text:** No current rule.
   - **Approved new text (summary):**
     `The direct-agent surface shows whether the agent is connecting, starting, ready for prompts, or failed to start, with a distinct visual transition once startup finishes (and a pre-first-turn ready cue that clears once the first turn begins).`
2. **`R-ATSYP`** (`CONTRACT/direct-agents.md`) — **maintainer-approved at planning** _(record in `spec-lore/HISTORY.md`
   per `R-4DGJ9`)_
   - **Current text:**
     `Prompts typed while the agent works queue locally and are sent in order when the turn ends; Esc in an empty editor cancels the running turn or drops the last queued prompt.`
   - **Approved new text:**
     `Prompts typed while the agent is starting or working queue locally and are sent in order once it is ready or the turn ends; Esc in an empty editor drops the last queued prompt or cancels the running turn.`
     (Update detail line 89 to match.)
3. **`R-0HQSX`** (`CONTRACT/direct-agents.md`) — **maintainer-approved at planning** _(record in `spec-lore/HISTORY.md`
   per `R-4DGJ9`)_
   - **Current text:** `After the agent exits or is stopped, its final transcript stays viewable in the session.`
   - **Approved new text:**
     `After the agent exits, is stopped, or fails to open or keep its protocol session, its transcript stays viewable in the session and a calm status line replaces the prompt editor.`
4. **`R-20EX4`** (`CONTRACT/checkouts.md`) — **maintainer-approved at planning** _(record in `spec-lore/HISTORY.md` per
   `R-4DGJ9`)_
   - **Current text:**
     `Cache refresh, clone, configured post-clone command and agent run in that order in the session terminal (for a directly integrated agent, non-interactively with output shown as notices); a failed stage stops later stages and keeps partial content.`
   - **Approved new text:**
     `Cache refresh, clone, configured post-clone command and agent run in that order in the session terminal (for a directly integrated agent, non-interactively with output shown as notices while starting and on failure, and hidden once the agent is ready); a failed stage stops later stages and keeps partial content.`
     (Update detail to match.)
5. **`R-P0G71`** (`CONTRACT/checkouts.md`) — **maintainer-approved at planning** _(record in `spec-lore/HISTORY.md` per
   `R-4DGJ9`)_
   - **Current text:**
     `Taking a spare keeps the allocated directory's identity, fetches visibly in the terminal, moves the contents in and fast-forwards; the terminal says an earlier checkout is being updated (for a directly integrated agent, the fetch runs non-interactively and these show as notices).`
   - **Approved new text:**
     `Taking a spare keeps the allocated directory's identity, fetches visibly in the terminal, moves the contents in and fast-forwards; the terminal says an earlier checkout is being updated (for a directly integrated agent, the fetch runs non-interactively and these show as notices while starting and on failure, and hide once the agent is ready).`
     (Update detail line 728 to match.)
6. **`R-6A50T`** and **`R-MG4R6`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`) — **module edits**
   - Update `R-6A50T` (summary and detail) to include `phase` in the snapshot and state that `PhaseChanged` is live-only
     (rejected inside `snapshot.transcript`).
   - Update `R-MG4R6` detail to include startup/protocol phase (`Starting`, `Ready`, `Failed`, `SessionLost`) and phase
     transitions.
7. **`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`** (`R-ZE9PQ` or sibling rule, and `R-8SQ2T` summary
   defect) — **module edits**
   - Record that snapshots carry protocol-neutral `DirectAgentPhase` (`Starting`, `Ready`, `Failed`, `SessionLost` for
     post-`Ready` `self.error.is_some()` on `R-8SQ2T`) and `PhaseChanged` events are live-only and never checkpointed.
   - Fix `R-8SQ2T`'s summary defect so pre-start stderr `CheckoutPrep` notices appear in the summary line as well as the
     detail.
8. **`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`** (manifest + `R-F20D9`, `R-A70GF`, `R-P8XKC`),
   **`INTERNALS.md`** (`R-40VYY`, `R-89Q4W`), and **`website/CONTRACT.md`** — **module & manifest edits**
   - Add `"checkouts"` to `implements` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, and add `"checkouts"`
     to `parts` for `website/src/content/docs/docs/agents/antigravity.md` in `website/CONTRACT.md`.
   - Update `R-F20D9` (summary and detail) for turn-header phase states, composer activation, pre-first-turn ready cue
     row, per-run hiding of `CheckoutPrep` once `Ready`/`SessionLost`, local queueing while `Starting`, and the calm
     status lines for `Failed`/`SessionLost`.
   - Update `R-A70GF` (and fix its summary defect) to drop waiting local/in-flight prompts with the unsent-prompt note
     in both `drop_unsendable()` and `settle_stale()` on `Failed` and `SessionLost` as well as on exit.
   - Update `R-P8XKC` detail line 116 to `(or queues it, while the agent starts or a turn runs)`.
   - Update `R-40VYY` to `"an inert, failed, lost or ended surface keeps none."`
   - Update `R-89Q4W` to require `phase == Ready` in `can_send()` and flush when `Ready` arrives.

### Concern answers

- **`R-3BX7G` (supervisor wire):** **Yes** — adds `DirectAgentPhase` on `DirectAgentSnapshot`, adds
  `DirectAgentOutput::PhaseChanged`, and bumps `PROTOCOL_VERSION`. Opened `crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `crates/farhelm-proto/src/grid/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`.
- **`R-6D400` (terminal/agent host wire):** No — agent-host protocol is untouched, `AcpState.phase` already lives in
  Checkpoint Format 1, and `PhaseChanged` is live-only.
- **`R-RDJKN` (release site / web):** No — docs pages only (`work-in-a-session.mdx`, `antigravity.md`).
- **`R-ZM4W8` (persisted state):** No — no database schema, preferences, or checkpoint format change.
- **`R-QMPWJ` (running sessions):** No — existing Format-1 checkpoints decode unchanged (including any previously stored
  `"usage_update"` in `AcpState.unhandled`).
- **`R-C5698` (installer / updater layout):** No.
- **Path-independent checklist:**
  - Wire/persisted/snapshot format: **Yes** (`DirectAgentSnapshot.phase`, `DirectAgentOutput::PhaseChanged`,
    `PROTOCOL_VERSION` bump; no checkpoint or grid-fixture format change).
  - Restart survival / running session after update: No (`AcpState.phase` already survives supervisor restarts in Format
    1; viewers reattach from fresh snapshot).
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal agent view: No.
  - Outbound connection / credential / trust decision / destructive action: No.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No — `DirectAgentPhase` is protocol-neutral,
    composer placeholders name no harness (`R-MVNCQ`), and `usage_update` lives inside the ACP driver (`acp.rs`).

## Release note

No release note needed.

## Decisions

### 2026-12-11: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-11 (claim 8178f0).
>
> ### Blocked at landing: an unapproved exception in the new ready-cue rule
>
> The landing monitor blocked this plan after its spec-compliance review at landing. None of the plan's three PRs
> (#5285, #5286, #5287) has merged, and main holds nothing of the plan. The stack itself rebased cleanly onto main, and
> the checks run so far passed.
>
> #### What this is about
>
> At planning you approved, word for word, a new product rule for direct-agent sessions such as Antigravity (R-0STE1):
> the session's header shows whether the agent is connecting, starting, ready or failed, and an `Agent ready` row stands
> below the transcript "until the first turn begins".
>
> During execution the plan added an accepted gap to that rule's detail. When you reconnect to a running session whose
> turns have all aged out of the transcript Farhelm keeps for it, the `Agent ready` row comes back, although the agent
> has long since run turns. That happens because the desktop app judges "no turn yet" from the transcript it holds.
> Telling the cases apart would need the supervisor to send a "this run has had a turn" flag in the state the desktop
> app receives when it reconnects.
>
> The rule's own summary still says the row clears once the first turn begins, so the gap makes that summary untrue in
> this one case. The plan's history entry calls the gap "no change of the approved meaning". The landing review judged
> it a change to a product rule's meaning, which only you can approve.
>
> #### The question
>
> Should the `Agent ready` row be allowed to come back after a reconnect to a long-running session whose turns have aged
> out of the kept transcript?
>
> - **A. Accept the gap as written.** The row can come back in that case. It is cosmetic: the agent still takes prompts
>   and nothing is lost. The rule keeps the gap in its detail, its summary gains a pointer to that exception (as
>   R-ATSYP's does), and the history entry says you accepted it rather than calling it no change. This needs only spec
>   and history wording, so the plan can land in the next round.
> - **B. Close the gap.** The state sent on reconnect gains a "this run has had a turn" flag in the same protocol bump
>   (99) the plan already makes, and the app uses it. This means a supervisor change, a desktop change, tests and
>   another review round before landing.
>
> Recommendation: A. The case needs a long-running session reconnected after its turns have aged out, the effect is one
> extra row, and B delays the plan for a cosmetic fix that a follow-up can still make.
>
> #### Also to fix before the plan comes back
>
> The same review found three wording fixes, none of which needs a decision:
>
> - R-0HQSX (`CONTRACT/direct-agents.md`): the detail adds wording duties for the failure line (say which of the three
>   cases happened, without blame, without promising a way back) that the approved summary lacks. Move that wording into
>   the desktop app's direct-agent module contract (R-F20D9 or R-A70GF) and keep only the pointer in the product rule.
> - R-1S9PD (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): the summary should say that a surface whose agent
>   ended, failed or lost its connection refuses dropped files before uploading, as its detail does.
> - R-MG4R6 (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`): the summary should point at the agent's startup phase
>   (starting, ready, failed, lost) and the moves between them, which the detail now carries.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under the maintainer's standing delegation of blocks
that are not huge (`plans/.agents/landing.md`, "Answering blocks"). The maintainer may change their mind later; that
would be a follow-up, not a reason to stop this plan.

Decision: option A. The `Agent ready` row may come back when someone reconnects to a running session whose turns have
all aged out of the transcript Farhelm keeps. Keep that accepted gap in R-0STE1's detail as written, and add a pointer
to it in R-0STE1's summary (an "accepted gap: detail" note, the way R-ATSYP's summary points at its exception) so the
summary is not untrue in that case. Reword its `spec-lore/HISTORY.md` entry so that it no longer calls the gap "no
change of the approved meaning": say instead that the maintainer's delegate accepted the gap at landing on 2026-12-11,
as a decision to revisit. Do not add a protocol flag for it in this plan.

Also make the three wording fixes the landing review listed under "Also to fix before the plan comes back": R-0HQSX's
wording duties move to the desktop app's direct-agent module contract, leaving the pointer in the product rule;
R-1S9PD's summary names the file refusal; R-MG4R6's summary points at the startup phase and its moves. Add history lines
for them where the module's history needs one, then run the spec-compliance review on the changed rules as usual and
deliver again. The code is unchanged by this answer, so test runs from the last delivery still cover it.
