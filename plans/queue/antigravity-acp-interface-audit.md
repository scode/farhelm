# Audit Antigravity (ACP) against its documented interfaces

## Goal

Audit Farhelm's existing Antigravity (ACP) integration against `R-K9N6P` ("Direct agent integrations use documented
interfaces only") and official provider/ACP documentation, then record every verified contract, unsupported assumption,
gap, and maintainer decision needed in a dedicated `## Interface audit findings` section of
`efforts/direct-agent-experience.md` before behavior or adapter code changes.

**Explicitly in scope (1 docs-only PR):**

1. Audit every Antigravity-specific and ACP protocol assumption encoded across:
   - `crates/farhelm-supervisor/src/direct_agent/antigravity.rs` (opening comments as the initial inventory, plus all
     adapter behaviors).
   - `crates/farhelm-supervisor/src/direct_agent/acp.rs` (opening/resume/load checks, `MAX_SENT_CONVERSATION_ID`,
     session modes, config options, tool-call parsing, permission requests, mid-turn prompt handling).
   - `crates/farhelm-supervisor/src/agent_kind/mod.rs` (`AntigravityAcp::accepts_conversation` through
     `accepts_reported_conversation` to `crates/farhelm-proto/src/conversation.rs` — do **not** audit
     `crates/farhelm-supervisor/src/agent_kind/antigravity.rs`, which is TUI-only hook/transcript verification).
   - `crates/farhelm-helm/src/launches.rs` (Antigravity ACP provider CLI flags `agy acp` and
     `--dangerously-skip-permissions` only; exclude Farhelm's generic wrapper prefix, which is a Farhelm-internal
     feature rather than a provider contract) and `crates/farhelm-proto/src/launch.rs` (catalog/permission capability
     declarations for `LaunchHarness::AntigravityAcp`).
   - `CONTRACT/harness-antigravity.md` (Antigravity (ACP) section: `R-GXK7M`, `R-X38P6`, `R-JE2Q9`, `R-CGZ9J`,
     `R-C30Z4`, `R-7SXR6`) and protocol-facing rules in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
     (`R-A6JEC`, `R-3CZP5`, `R-S4ME6`, `R-BWGME`, `R-2G0T3`, `R-GB1W8`).
2. Verify each relied-on guarantee against official provider/protocol documentation (citing exact official docs URLs,
   targeted Antigravity CLI and ACP versions, and modes; never treating observed payloads, probes, or source reading as
   documented support per `R-K9N6P`):
   - **Launch & CLI flags:** `agy acp` and `--dangerously-skip-permissions` for YOLO.
   - **Permission modes & bypass detection:** `GUARDED_MODES = ["auto", "default"]`, `is_unrestricted_mode` substring
     checks (`yolo`, `bypass`, `skip`, `dangerous`), and whether `session/resume` and `session/load` are documented to
     return `modes` like `session/new`.
   - **Mid-turn prompts (`R-7SXR6`, `R-S4ME6`):** `takes_prompt_mid_turn() -> true` (currently grounded in an
     observation on `agy acp` 1.5.28; verify whether ACP v1 or Antigravity documents this behavior for third-party
     clients, citing existing ACP v1/v2 notes in `TODO.md` only as background context while checking official docs
     directly).
   - **Resume, load & conversation IDs (`R-JE2Q9`, `R-A6JEC`, `R-BWGME`):** `session/resume`, `session/load`, capability
     negotiation (`agentCapabilities.loadSession`, `sessionCapabilities.resume`), and comparing provider-documented
     conversation ID guarantees separately against opening checks in `acp.rs` and capture/`/clear` checks in
     `agent_kind/mod.rs` and `farhelm-proto/src/conversation.rs`.
   - **Configuration options (`R-GXK7M`, `R-A6JEC`):** `session/set_config_option`, `model` and `thought_level`
     categories, grouped options, and omitted `currentValue`.
   - **Instruction delivery (`R-C30Z4`):** `_meta.antigravity.systemPrompt.append` and unknown `_meta` tolerance.
   - **Tool-call lifecycle & command outcome:** Clearly distinguish what `acp.rs` currently reads (`tool_kind`,
     `completed`/`failed` statuses, `content` text/diff blocks, `locations`, and locally synthesized `Cancelled`) from
     the forward-looking question needed by `antigravity-acp-turn-transcript.md`: whether official ACP v1 or Antigravity
     documentation guarantees that `kind: "execute"` with `status: "completed"` confirms exit code 0 (versus merely
     confirming the tool call finished), or documents another field (such as `rawOutput`) that reliably carries command
     exit status.
   - **Cross-harness comparative note:** Add a concise comparative note stating which audited conclusions transfer and
     which require independent provider evidence when applied to Codex `app-server`
     (`https://developers.openai.com/codex/app-server/`) and the Claude Agent SDK
     (`https://code.claude.com/docs/en/agent-sdk/typescript`), per `efforts/direct-agent-experience.md`. Do not perform
     full adapter audits of unbuilt Codex or Claude integrations.
3. Write the findings, verified contract citations, gaps, consequences, and explicit maintainer questions into a
   dedicated `## Interface audit findings` section of `efforts/direct-agent-experience.md` (preserving `Status: open`
   and all existing sections untouched).
4. Remove the covered `Audit Antigravity (ACP) against its documented interfaces.` entry from `TODO.md`.

**Explicitly out of scope:**

- Any code change to `crates/` (adapter, driver, helm, GUI, or tests).
- Any spec edit under `CONTRACT/`, `INTERNALS.md`, `SHARED/`, or module `CONTRACT.md`/`INTERNALS.md` (unsupported
  assumptions are brought to the maintainer before changing behavior or rules).
- Installing or modifying hooks, running opt-in live agent drift tests (`docs/harness-drift-tests.md`), editing
  `website/src/content/docs/`, or pre-filing new TODO entries (leave new TODOs and next-horizon decisions to review).

**Acceptance criteria:**

- `efforts/direct-agent-experience.md` has a clear, structured `## Interface audit findings` section recording every
  audited provider-interface dependency once with its targeted version, mode, exact official citation or documented gap,
  consequence, explicit command-outcome finding for `antigravity-acp-turn-transcript.md`, concise Codex/Claude
  comparative note, and open maintainer questions.
- The covered entry is removed from `TODO.md` with no other TODO entries added or altered.
- `python3 -B scripts/todo-picker.py check`, `dprint check` on touched files, and `python3 -B scripts/spec-for check`
  all pass.
- In the delivery report, state what the audit learned and recommend how much of `efforts/direct-agent-experience.md` to
  take on next (or whether dependent work must wait on maintainer decisions).

## Decisions already made

- **Verbatim TODO entry:**
  > **Audit Antigravity (ACP) against its documented interfaces.** Check the existing adapter, including permission
  > modes and prompts during a turn. Bring unsupported assumptions to the maintainer before changing behavior. Effort:
  > `efforts/direct-agent-experience.md`.
- **Findings destination (maintainer decision):** Write the documented findings directly into
  `efforts/direct-agent-experience.md` in PR 1 alongside removing the covered TODO entry, rather than keeping findings
  only in the plan report. This explicitly overrides `plans/.agents/executing.md`, step 11's default ("leave the brief
  alone") for this investigation; plan review still records the maintainer's decisions under
  `## Review of antigravity-acp-interface-audit`.
- **Parallelism with subagent investigation (maintainer decision):** Runs independently in parallel with
  `antigravity-subagent-event-contract.md` (no `(after ...)` dependency between the two investigations).
- **Dependent downstream ordering (maintainer decision):** `antigravity-acp-turn-transcript.md` is ordered
  `(after antigravity-acp-interface-audit.md)` so it can read this audit's command-outcome finding before choosing how
  to handle ACP `Execute` folding.
- **Review gate (maintainer decision):** Single fresh-context reviewer on Opus 5.5 at high effort with the general
  review charter.
- **Execution mode (settled default):** No-workhorse mode.
- **Release note (maintainer decision):** `No release note needed.`

## Implementation outline and requirement sources

**Requirement sources:**

- **Maintainer request & settled decisions:** Verbatim TODO entry above; `efforts/direct-agent-experience.md`;
  maintainer answers on the planning questions page (write findings directly into `efforts/direct-agent-experience.md`
  in PR 1; parallel with subagent investigation; Opus 5.5 high review gate; no release note needed).
- **Binding repository constraints:** `INTERNALS.md` (`R-K9N6P`, `R-SMCM7`, `R-F64VS`, `R-48XTJ`, `R-WT484`, `R-8YPZK`),
  `CONTRACT/global.md` (`R-GQKEJ`, `R-B9WN9`), `CONTRACT/harness-antigravity.md` (`R-GXK7M`, `R-X38P6`, `R-JE2Q9`,
  `R-CGZ9J`, `R-C30Z4`, `R-7SXR6`), `CONTRACT/direct-agents.md` (`R-ATSYP`, `R-N40W8`, `R-QHC43`),
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-A6JEC`, `R-3CZP5`, `R-S4ME6`, `R-BWGME`, `R-2G0T3`,
  `R-GB1W8`), `efforts/AGENTS.md`, `plans/AGENTS.md`.
- **Planner-proposed choices:** Single docs-only PR; bounding the Codex `app-server` and Claude Agent SDK comparison to
  a concise comparative note (avoiding auditing unbuilt adapters); distinguishing current `acp.rs` tool-call parsing
  from the forward-looking command-outcome question.

**Existing paths and mechanisms reused:**

- Records findings directly in `efforts/direct-agent-experience.md` rather than inventing a new evidence document or
  reporting structure.
- Uses existing `scripts/todo-picker.py check`, `dprint`, and `scripts/spec-for check` for documentation validation (no
  Rust/JS/desktop runtime tests per `AGENTS.md`, "Tests and validation").

**Planned PR stack (1 PR):**

- **PR 1 (`plan/antigravity-acp-interface-audit/01-interface-audit`):**
  `docs: record Antigravity (ACP) interface audit findings` — adds `## Interface audit findings` to
  `efforts/direct-agent-experience.md` and removes the covered entry from `TODO.md`. No changelog fragment (docs-only,
  no user-facing change).

## Scope reassessment

Before implementing any substantial departure from the outline (for example, proposing code or spec edits, adding a new
evidence document, or running unrequested live probes), run a fresh-context review at the executing session's own model
and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure. Any material scope
expansion or weakened guarantee without maintainer approval is a block.

## Checkout and resume protocol

1. Confirm that the nearest Git worktree or jj workspace containing the working directory is a checkout of
   `scode/farhelm` (matching any remote's host, owner, and name). If not, stop immediately without writing anything.
   Every repository file path in this plan is relative to the checkout the executing session runs in.
2. Follow `plans/.agents/executing.md` and `plans/.agents/outside-files.md`: resolve the plan's record with
   `cargo xtask records path plan/antigravity-acp-interface-audit` and invoke the `agent-resumeable` skill on `log.md`
   in that record directory. If `log.md` already exists or open `plan/antigravity-acp-interface-audit/*` PRs exist, read
   the full log, open PRs, and any `## Decisions`, write the "where this stands" entry, and run the mandatory
   resume-check sub-agent (`plans/.agents/executing.md`, step 7) before proceeding.

## Execution mode and delegation

No-workhorse mode (explicitly settled for this run). Do not send any unit of your own decomposition to a weaker model or
a lower effort than your own, and never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` (if
`scode-galaxy-brain` is already active, stop it immediately). Same-model, same-effort sub-agents are allowed at your
judgment when they finish independent investigation faster without costing quality (using separate worktrees or jj
workspaces if concurrent writers could conflict; you still own `jjstack` and every PR).

The mandatory checks listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
questions and reports, spec-compliance review, and final user-facing text review when applicable) are exempt from any
delegation ban and run as fresh-context read-only sub-agents per those rules. Launch any model not available natively
through `$scode-harness-shellout`.

## PR discipline and stack rules

- Work from the step-6 base (`main@origin`, or this plan's own open PRs on resume) without rebasing onto `main@origin`
  mid-run or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use the `jjstack` skill with bookmark `plan/antigravity-acp-interface-audit/01-interface-audit`. Open draft PRs only;
  never mark a PR ready and never merge. Restructure commits instead of stacking fixup commits on top.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/test-evidence.md` and `.agents/validation.md`). Because this is a docs-only PR, run only the applicable
  documentation/lint checks (`todo-picker.py check`, `dprint check`, `spec-for check`) — do not run Rust/JS/desktop
  runtime tests.
- Never edit `plans/` or `website/src/content/docs/`. Remove the covered `TODO.md` entry in PR 1 and never pre-file new
  effort TODOs.

## Review gate

Before finishing PR 1, run a fresh-context review as an explicit demand on **Opus 5.5 at high effort** (natively if
available, otherwise via `$scode-harness-shellout`; do not substitute another model or effort). Provide the checkout
root, commit range/bookmark, and a findings file path in your scratch directory, with this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria, and factual accuracy of every cited documentation URL, version, mode, and code path),
> design (whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and
> idiomatic prose/structure; report findings to the named file, most severe first, with the file, the quoted text, what
> is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all findings before proceeding to the spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11).

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's `scripts/watchdog`
script (resolved via `realpath` at run time) using status file
`farhelm-plan-antigravity-acp-interface-audit-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files" — never inside the `plan/antigravity-acp-interface-audit` record directory).
Watch the executing checkout root, `$HOME`, `/tmp`, the status file's parent directory, and your scratch directory (plus
any worktree filesystem added later) at a 60-second interval with default alert thresholds. Verify the delivery
mechanism on throwaway scratch status files first (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`)
before starting real monitoring, use Claude Code Monitor / Codex `skillette-codex-wake-on-exit` (or the documented
plain-background fallback if unavailable), run `watchdog check` before launches and at natural boundaries, reconcile any
existing fresh heartbeat on resume, act on any `ALERT`/`WORSE`/`STALE`/`ERROR`, and stop owned monitors when closing.

## Decision logging and unattended fallback

Log consequential choices in `log.md` with a `DECISION` label and the alternatives considered.

This run is unattended: never ask the maintainer anything in conversation, not even an optional question, a confirmation
prompt, or an offer of extra work (`plans/AGENTS.md`, "Unattended means no questions"). Resolve routine forks within the
agreed scope and log them as `DECISION`. Any decision only the maintainer can make (an unapproved scope expansion, a
required exception to `R-K9N6P` or another rule needing the maintainer, or an irreconcilable conflict) is a block via
`plans/.agents/executing.md`, step 10. Things the maintainer should know, unsupported adapter assumptions discovered by
the audit, and recommended next steps belong in `efforts/direct-agent-experience.md` and the delivery report as clear
statements.

## Done criterion

The goal is achieved when PR 1 exists as a draft PR on `scode/farhelm`, has passed its Opus 5.5 high review gate and
combined step-8/step-11 spec-compliance review, passes `todo-picker.py check`, `dprint check`, and `spec-for check`, and
satisfies the latest `## Decisions` entry (if any). Delivering the report — including what the audit learned and a clear
recommendation on how much of the effort to take on next (or whether to pause/adjust dependent plans) — is the
executor's closing step (`plans/.agents/executing.md`, step 11).

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- `INTERNALS.md`: `R-K9N6P` (rely strictly on official documented third-party interfaces; never treat observed payloads,
  probes, or source reading as proof of support; bring unsupported assumptions to the maintainer before changing
  behavior), `R-SMCM7` (keep confirmed intent separate from vendor-support proof), `R-F64VS` (surface conflicts with
  confirmed decisions before acting), `R-48XTJ` (keep capability decisions in harness integrations), `R-WT484` /
  `R-8YPZK` (no copyleft source details).
- `CONTRACT/global.md`: `R-GQKEJ` (leave session checkouts untouched), `R-B9WN9` (preserve raw terminal mode alongside
  direct agents).
- `CONTRACT/harness-antigravity.md`: `R-GXK7M`, `R-X38P6`, `R-JE2Q9`, `R-CGZ9J`, `R-C30Z4`, `R-7SXR6` (all six are
  read-only audit subjects and remain unchanged).
- `CONTRACT/direct-agents.md`: `R-ATSYP`, `R-N40W8`, `R-QHC43` (unchanged during this audit).
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: `R-A6JEC`, `R-3CZP5`, `R-S4ME6`, `R-BWGME`, `R-2G0T3`,
  `R-GB1W8` (read-only audit subjects; no runtime behavior changed).
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: `R-F20D9` (command-folding defaults remain untouched here and
  belong to `antigravity-acp-turn-transcript.md`).

### Must change

None. This plan edits only `efforts/direct-agent-experience.md` and `TODO.md` and changes no rules.

### Concern answers

- `R-3BX7G` (supervisor wire): No — docs-only audit.
- `R-6D400` (terminal/agent host wire, adoption/replay, stored checkpoints): No.
- `R-RDJKN` (release site / web / feedback): No.
- `R-ZM4W8` (persisted state / restart survival): No.
- `R-QMPWJ` (running sessions from older farhelm / resumed conversations): No.
- `R-C5698` (installer / updater / release layout): No.
- Path-independent concerns:
  - Older/newer component compatibility (wire, protocol version, persisted formats, snapshots): No.
  - Restart survival (helm, supervisor, desktop) / running sessions after update: No.
  - Installer/updater layout, Mac bundle, release site: No.
  - CLI surface agents are taught / what an agent sees in its terminal: No.
  - Outbound connection, credential flow, trust decision, or destructive action: No.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.

During execution, follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for this 1-PR plan, a
single combined spec-compliance review covering both scopes suffices; note that no user-facing in-app text changes, so
the user-facing text review is skipped and noted in the report) and `.agents/spec-compliance-review.md`, "Repeating a
review". Any unlisted rule change that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block. Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
checks.

## Release note

No release note needed.
