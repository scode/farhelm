# Establish which Antigravity subagent events Farhelm can rely on

## Goal

Investigate and document which Antigravity subagent events Farhelm can safely rely on under `R-K9N6P`, before planning
pinned subagent rows, and record the verified supported minimum, gaps, hook/capture interactions, and maintainer
decisions needed in a dedicated `## Subagent event contract findings` section of `efforts/direct-agent-experience.md`.

**Explicitly in scope (1 docs-only PR):**

1. Check both documented provider/protocol contract surfaces strictly against official documentation (citing exact
   official docs URLs, targeted Antigravity CLI and ACP versions, and Guarded/YOLO modes; never treating observed
   payloads, probes, or free-text spawn output as contract support per `R-K9N6P`):
   - **ACP subagents capability** (`https://agentclientprotocol.com/protocol/v1/subagents` and core ACP v1 spec):
     capability negotiation (noting `crates/farhelm-supervisor/src/direct_agent/acp.rs` currently does not advertise
     subagents in `initialize`, distinct from the effort brief's trial where advertising it yielded no child
     announcements), child identity, assignment attribution, lifecycle events, permission routing, and whether
     Antigravity documents support in `agy acp`.
   - **Antigravity ACP hooks & hook field reference** (`https://antigravity.google/docs/ide/extensions/acp/`,
     `https://antigravity.google/docs/hooks/`):
     - Confirm explicitly whether hook documentation applies to the Antigravity CLI running in `agy acp` mode (not
       merely IDE or TUI), and whether documented behavior differs under `--dangerously-skip-permissions` (strictly
       bounded to documented behavior — no live probing or hook installation).
     - Check documented guarantees for every open question in `efforts/direct-agent-experience.md`: child identity
       (`conversationId`, `rootConversationId` or equivalent), attribution to a delegation call/assignment (strictly
       without parsing free text from spawn results and without matching by timing or order), lifecycle events
       (spawn/start, child tool activity, child stop, parent `Stop` / `fullyIdle`), concurrent and nested children,
       reused children, stale events after supervisor/app restart, requests needing user input, and what survives
       reconnect.
2. Evaluate every governing Farhelm spec constraint and existing hook/capture infrastructure (read-only context — do not
   design a transport or install hooks) so findings surface every required exception accurately before planning pinned
   rows:
   - `R-K9N6P` (documented interfaces only; free-text hook/tool output gives no structural guarantee; probes alone do
     not establish support).
   - `R-C30Z4` (Antigravity (ACP) gets no persistent hooks, no `--settings` trust, and no Settings switch).
   - `R-AHMF8`, `R-TMZS8`, `R-H4XZZ`, and `R-5JTFV` (`CONTRACT/sessions-restart.md`: vendor-owned agent configuration is
     off-limits outside the listed exceptions, whereas a per-launch CLI-only hook writes nothing vendor-owned; directly
     integrated harnesses capture conversations natively over the protocol and refuse hook reports; vendor record
     directories stay read-only).
   - `R-GQKEJ` (keep user checkouts untouched — rules out writing workspace hooks like `.agents/hooks.json` into the
     checkout).
   - `R-CGZ9J` (only a protocol permission request puts Antigravity (ACP) in Waiting at the supervisor, while noting
     effective app Waiting also covers blocked sessions per `R-ZXCRA`/`R-3N5WK`; keep optional activity reports strictly
     separate from approval/control authority).
   - `R-48XTJ` (keep capability decisions in the harness integration; shared UI consumes neutral capabilities/events).
   - **Read-only interaction with Farhelm's existing Antigravity hook infrastructure:** Inspect
     `crates/farhelm-supervisor/src/agent_kind/antigravity.rs` and
     `crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs` (`R-4RW2Y`, `R-DZ94T`), `crates/farhelm/src/hook.rs`
     (`R-86WE2`, `R-2XD34`, `R-3ZGTQ`; plus `R-F9NYV` in `CONTRACT/harness-antigravity.md`),
     `crates/farhelm-supervisor/src/hook_report.rs` (`R-H7ARM`, `R-NMAB1`, `R-0ZHE4`),
     `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-K32D7`), and `CONTRACT/agent-integration.md`
     (`R-KPPX6`, `R-VPWKV`, `R-J5SR4`). Record whether documented `agy acp` hook discovery shares the global TUI plugin
     directory (`~/.gemini/config/plugins/`), per-launch config, or only workspace hooks, and confirm why
     conversation-capture's single-slot overwrite-latest `hook-reports` store stays strictly separate from any future
     multi-child activity feed (and note that a tool ID identifies a call, not a child lifetime, per `R-5B6V2`).
3. Record a concise cross-harness capability comparison for Codex `app-server`
   (`https://developers.openai.com/codex/app-server/`) and the Claude Agent SDK
   (`https://code.claude.com/docs/en/agent-sdk/typescript`) contrasting their documented guarantees on child identity,
   attribution, independent lifetime (e.g., Codex thread outliving a delegation call), progress without a new assistant
   message (Claude tasks), permission source, and reconnect recovery. Do **not** design Farhelm's internal
   protocol-neutral subagent event schema here — leave schema design to the later pinned-rows plan once Antigravity's
   supported minimum and any maintainer exception decisions are known.
4. Record the verified supported minimum (or state plainly if no documented mechanism supports reliable active-child
   tracking without an approved exception, in which case delegation stays visible as a tool call), open questions, and
   concrete next-horizon recommendations in a dedicated `## Subagent event contract findings` section of
   `efforts/direct-agent-experience.md` (preserving `Status: open` and all existing sections untouched).
5. Remove the covered `Establish which Antigravity subagent events Farhelm can rely on.` entry from `TODO.md`.

**Explicitly out of scope:**

- Installing, configuring, or testing persistent or workspace hooks on any host or checkout ("Don't install hooks during
  this investigation").
- Any code change to `crates/` (adapter, driver, hooks, proto, or GUI) or any spec edit under `CONTRACT/`,
  `INTERNALS.md`, `SHARED/`, or module specs.
- Designing a protocol-neutral subagent event schema or transport before pinned rows are planned.
- Child conversation history, transcript collection, polling, replay, or drill-down ("Child history is out of scope").
- Pre-filing new TODO entries for pinned rows (reassessment in review decides what to plan next).

**Acceptance criteria:**

- `efforts/direct-agent-experience.md` has a clear, structured `## Subagent event contract findings` section covering
  both documented surfaces (ACP v1 subagents and Antigravity ACP hooks) with exact URLs, CLI/protocol versions, and
  modes, every reliability question from the effort brief, interaction with existing TUI hooks and capture isolation,
  the concise Codex/Claude capability comparison, the verified supported minimum (or tool-only fallback), and explicit
  maintainer decisions needed before planning pinned rows.
- The covered entry is removed from `TODO.md` with no other TODO entries added or altered.
- `python3 -B scripts/todo-picker.py check`, `dprint check` on touched files, and `python3 -B scripts/spec-for check`
  all pass.
- In the delivery report, state what the investigation learned and recommend how much of
  `efforts/direct-agent-experience.md` to take on next (pinned rows justified by the findings, maintainer exception
  questions, or stopping at the tool-only fallback).

## Decisions already made

- **Verbatim TODO entry:**
  > **Establish which Antigravity subagent events Farhelm can rely on.** Check the documented ACP and hook contracts for
  > identity, attribution and lifecycle. Record the supported minimum and any gaps in the effort before planning pinned
  > rows. Don't install hooks during this investigation. Child history is out of scope. Effort:
  > `efforts/direct-agent-experience.md`.
- **Findings destination (maintainer decision):** Write the documented findings directly into
  `efforts/direct-agent-experience.md` in PR 1 alongside removing the covered TODO entry, rather than keeping findings
  only in the plan report. This explicitly overrides `plans/.agents/executing.md`, step 11's default ("leave the brief
  alone") for this investigation; plan review still records the maintainer's decisions under
  `## Review of antigravity-subagent-event-contract`.
- **Parallelism (maintainer decision):** Runs independently in parallel with `antigravity-acp-interface-audit.md` (no
  `(after ...)` dependency).
- **Review gate (maintainer decision):** Single fresh-context reviewer on Opus 5.5 at high effort with the general
  review charter.
- **Execution mode (settled default):** No-workhorse mode.
- **Release note (maintainer decision):** `No release note needed.`

## Implementation outline and requirement sources

**Requirement sources:**

- **Maintainer request & settled decisions:** Verbatim TODO entry above; `efforts/direct-agent-experience.md`;
  maintainer answers on the planning questions page (write findings directly into `efforts/direct-agent-experience.md`
  in PR 1; parallel with interface audit; Opus 5.5 high review gate; no release note needed).
- **Binding repository constraints:** `INTERNALS.md` (`R-K9N6P`, `R-48XTJ`, `R-F64VS`, `R-SMCM7`, `R-KT45S`),
  `CONTRACT/global.md` (`R-GQKEJ`, `R-BN9KY`, `R-B9WN9`), `CONTRACT/harness-antigravity.md` (`R-GXK7M`, `R-X38P6`,
  `R-C30Z4`, `R-CGZ9J`, `R-F9NYV`), `CONTRACT/sessions-restart.md` (`R-AHMF8`, `R-TMZS8`, `R-H4XZZ`, `R-5JTFV`),
  `CONTRACT/agent-integration.md` (`R-J5SR4`, `R-KPPX6`, `R-VH2PB`, `R-VPWKV`, `R-EM332`, `R-Z9T8Q`),
  `CONTRACT/direct-agents.md` (`R-N40W8`, `R-RRTQ6`, `R-VVYHG`, `R-TVR0D`), `CONTRACT/session-status-row.md` (`R-2FVZK`,
  `R-ZXCRA`, `R-3N5WK`, `R-ECBZT`), `crates/farhelm/src/hook/CONTRACT.md` (`R-86WE2`, `R-2XD34`, `R-3ZGTQ`),
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` (`R-4RW2Y`, `R-DZ94T`),
  `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` (`R-H7ARM`, `R-NMAB1`, `R-0ZHE4`),
  `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-N0Z5E`, `R-2G0T3`, `R-GB1W8`, `R-K32D7`),
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-5B6V2`), `efforts/AGENTS.md`, `plans/AGENTS.md`.
- **Planner-proposed choices:** Single docs-only PR; drop premature protocol-neutral subagent event schema design until
  pinned rows are planned; include read-only analysis of interaction with Farhelm's existing Antigravity TUI hook plugin
  and single-slot `hook_report.rs` capture store.

**Existing paths and mechanisms reused:**

- Records findings directly in `efforts/direct-agent-experience.md` rather than inventing a new evidence document.
- Uses existing `scripts/todo-picker.py check`, `dprint`, and `scripts/spec-for check` for documentation validation (no
  Rust/JS/desktop runtime tests per `AGENTS.md`, "Tests and validation").

**Planned PR stack (1 PR):**

- **PR 1 (`plan/antigravity-subagent-event-contract/01-subagent-contract`):**
  `docs: record Antigravity subagent event contract findings` — adds `## Subagent event contract findings` to
  `efforts/direct-agent-experience.md` and removes the covered entry from `TODO.md`. No changelog fragment (docs-only,
  no user-facing change).

## Scope reassessment

Before implementing any substantial departure from the outline (for example, installing or testing hooks, modifying any
Rust code or spec file, or designing a new subagent transport/schema), run a fresh-context review at the executing
session's own model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure.

## Checkout and resume protocol

1. Confirm that the nearest Git worktree or jj workspace containing the working directory is a checkout of
   `scode/farhelm` (matching any remote's host, owner, and name). If not, stop immediately without writing anything.
   Every repository file path in this plan is relative to the checkout the executing session runs in.
2. Follow `plans/.agents/executing.md` and `plans/.agents/outside-files.md`: resolve the plan's record with
   `cargo xtask records path plan/antigravity-subagent-event-contract` and invoke `agent-resumeable` on `log.md` in that
   record directory. If `log.md` or open `plan/antigravity-subagent-event-contract/*` PRs exist, complete the mandatory
   resume check (`plans/.agents/executing.md`, step 7) before proceeding.

## Execution mode and delegation

No-workhorse mode (explicitly settled for this run). Do not send any unit of your own decomposition to a weaker model or
a lower effort than your own, and never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` (stop
`scode-galaxy-brain` if already active). Same-model, same-effort sub-agents are allowed at your judgment (using separate
worktrees/jj workspaces when concurrent edits could conflict; you own `jjstack` and every PR). The mandatory checks in
`plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review, and final holistic
user-facing text review when applicable) are exempt and run per those rules. Use `$scode-harness-shellout` for any model
unavailable natively.

## PR discipline and stack rules

- Stay on the step-6 base (`main@origin`, or this plan's own open PRs on resume); never rebase onto `main@origin`
  mid-run or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use `jjstack` with bookmark `plan/antigravity-subagent-event-contract/01-subagent-contract`. Draft PRs only; never
  mark ready, never merge. Restructure commits instead of stacking fixups on top.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/test-evidence.md` and `.agents/validation.md`). Because this is a docs-only PR, run only the applicable
  documentation/lint checks (`todo-picker.py check`, `dprint check`, `spec-for check`) — do not run Rust/JS/desktop
  runtime tests.
- Never edit `plans/` or `website/src/content/docs/`. Remove the covered entry from `TODO.md` in PR 1 and never pre-file
  new effort TODOs.

## Review gate

Before finishing PR 1, run a fresh-context review as an explicit demand on **Opus 5.5 at high effort** (natively if
available, otherwise via `$scode-harness-shellout`; do not substitute another model or effort). Provide the checkout
root, commit range/bookmark, and a findings file path in your scratch directory, with this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria, and factual accuracy of every cited documentation URL, version, mode, and code path),
> design (whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and
> idiomatic prose/structure; report findings to the named file, most severe first, with the file, the quoted text, what
> is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address findings before running the spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11).

## Resource watchdog

Right after the resume protocol and before any delegation, start `scode-build-goal`'s `scripts/watchdog` (resolved via
`realpath` at run time) with status file `farhelm-plan-antigravity-subagent-event-contract-watchdog.json` in the parent
directory of the executing checkout (never inside the `plan/antigravity-subagent-event-contract` record directory).
Watch the executing checkout root, `$HOME`, `/tmp`, the status file's parent directory, and your scratch directory (plus
any worktree filesystem) at 60-second intervals with default alert levels, verifying delivery on throwaway scratch files
first, using Claude Code Monitor / Codex `skillette-codex-wake-on-exit` (or the documented plain-background fallback),
running `watchdog check` before launches and at natural boundaries, acting on alerts/failures, and stopping owned
monitors at close.

## Decision logging and unattended fallback

Log consequential choices in `log.md` with a `DECISION` label and alternatives considered.

This run is unattended: never ask the maintainer anything in conversation, not even an optional question or offer
(`plans/AGENTS.md`, "Unattended means no questions"). Decide routine forks within scope and log them as `DECISION`. Any
material scope change, any action in this run that would require an exception to
`R-C30Z4`/`R-AHMF8`/`R-GQKEJ`/`R-CGZ9J`/`R-K9N6P`, or an unlisted rule change requiring the maintainer is a block via
`plans/.agents/executing.md`, step 10. Findings, gaps, future-plan exception questions for pinned rows, and next-horizon
recommendations go into `efforts/direct-agent-experience.md` and the delivery report as statements rather than blocking
this investigation.

## Done criterion

PR 1 exists as a draft PR on `scode/farhelm`, has passed its Opus 5.5 high review gate and combined step-8/step-11
spec-compliance review, passes `todo-picker.py check`, `dprint check`, and `spec-for check`, and satisfies the latest
`## Decisions` entry (if any). Delivering the report — including what the investigation learned and a recommendation on
how much of `efforts/direct-agent-experience.md` to take on next (pinned rows justified by findings, maintainer
exception questions, or stopping at the tool-only fallback) — is the executor's closing step
(`plans/.agents/executing.md`, step 11).

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- `INTERNALS.md`: `R-K9N6P` (documented interfaces only; never parse free text from spawn results or treat probes as
  contract proof; leave unsupported tracking unavailable), `R-48XTJ` (keep capability decisions in harness
  integrations), `R-F64VS`, `R-SMCM7`, `R-KT45S`.
- `CONTRACT/global.md`: `R-GQKEJ` (keep user checkouts untouched — no workspace hooks), `R-BN9KY` (treat hook/agent data
  as untrusted), `R-B9WN9`.
- `CONTRACT/harness-antigravity.md`: `R-GXK7M`, `R-X38P6`, `R-C30Z4` (no persistent hooks, no `--settings` trust, no
  Settings switch; surface any proposed exception before planning pinned rows), `R-CGZ9J` (only protocol permission
  requests put ACP in Waiting at the supervisor; activity reports stay separate from approval/control authority),
  `R-F9NYV`.
- `CONTRACT/sessions-restart.md`: `R-AHMF8` (no edits to vendor-owned agent configuration outside listed exceptions),
  `R-TMZS8` (per-launch CLI-only hook boundary), `R-H4XZZ` (direct harnesses report conversations natively and refuse
  hook capture), `R-5JTFV` (vendor record directories stay read-only).
- `CONTRACT/agent-integration.md`: `R-J5SR4`, `R-KPPX6`, `R-VH2PB`, `R-VPWKV`, `R-EM332`, `R-Z9T8Q` (account for TUI
  hook opt-in and non-blocking launch rules when evaluating hook discovery).
- `CONTRACT/direct-agents.md`: `R-N40W8`, `R-RRTQ6`, `R-VVYHG`, `R-TVR0D`, `R-P2FZ3`.
- `CONTRACT/session-status-row.md`: `R-2FVZK`, `R-ZXCRA`, `R-3N5WK`, `R-ECBZT` (note effective Waiting for blocked
  sessions separately from raw ACP permission Waiting).
- `crates/farhelm/src/hook/CONTRACT.md`: `R-86WE2`, `R-2XD34`, `R-3ZGTQ` (hook reporter refuses marked subagents; no
  reporter changes).
- `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`: `R-4RW2Y`, `R-DZ94T` (Antigravity TUI persistent hook plugin
  at `~/.gemini/config/plugins/farhelm/` uses the stable forwarder without `--announce` and holds no token/session
  identity).
- `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`: `R-H7ARM`, `R-NMAB1`, `R-0ZHE4` (single-slot capture
  store stays separate from concurrent child activity).
- `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`: `R-N0Z5E`, `R-2G0T3`, `R-GB1W8`, `R-K32D7`
  (direct sessions refuse hook capture).
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`: `R-MG4R6`, `R-5B6V2` (tool ID identifies a call, not a child
  lifetime).
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: `R-F20D9` (delegation remains visible as a tool call when no
  reliable child-event contract exists).

### Must change

None. This plan edits only `efforts/direct-agent-experience.md` and `TODO.md` and changes no rules.

### Concern answers

- `R-3BX7G` (supervisor wire): No — investigation and docs only.
- `R-6D400` (terminal/agent host wire, adoption/replay, stored checkpoints): No.
- `R-RDJKN` (release site / web / feedback): No.
- `R-ZM4W8` (persisted state / restart survival): No.
- `R-QMPWJ` (running sessions from older farhelm / resumed conversations): No.
- `R-C5698` (installer / updater / release layout): No.
- Path-independent concerns:
  - Older/newer component compatibility: No.
  - Restart survival: No.
  - Installer/updater layout, Mac bundle, release site: No.
  - CLI surface agents are taught / what an agent sees in its terminal: No.
  - Outbound connection, credential flow, trust decision, or destructive action: No (installs no hooks, touches no
    checkouts, changes no authority).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.

During execution, follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for this 1-PR plan, a
single combined spec-compliance review covering both scopes suffices; no user-facing in-app text changes, so the
user-facing text review is skipped and noted in the report) and `.agents/spec-compliance-review.md`, "Repeating a
review". Any unlisted rule change that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block. Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
checks.

## Release note

No release note needed.
