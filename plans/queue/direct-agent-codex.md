# Add experimental Codex (Farhelm) with the host's existing sign-in

Dependency: wait until `keep-typed-messages.md` and `slash-menu-keeps-the-pick.md` have landed on `main`. They wait for
`stop-first-then-clear.md` and, through others, for `direct-agent-viewport-rendering.md`.

NOTE: Those three plans rework how the chat view keeps, stops and clears prompts, and this plan was revised for them on
2026-12-24, before any of them was built. Before PR 2, read their work on `main`: the module docs of
`crates/farhelm-supervisor/src/direct_agent/prompts.rs`, the outbox in `crates/gui/farhelm-gui/src/drafts.rs`, `Stop` in
`crates/farhelm-proto/src/direct_agent.rs`, and R-HCKBW, R-BWGME, R-ATSYP, R-QHC43, R-A70GF and R-51AQN as they are
then. Where a name or a detail differs from this file, `main` wins. Their reports, under `plans/reports/`, say what
changed.

## The goal

Implement the verbatim `TODO.md` entry below as a 7-PR stack on top of the landed Farhelm-interface pane, following
`efforts/direct-agent-experience.md#codex-implementation-sequence` through one complete experimental conversation and
exposing **Codex (Farhelm)** only in the final PR after launch and recovery checks pass:

> - **Add experimental Codex (Farhelm) with the host's existing sign-in.** Follow the
>   [implementation sequence](efforts/direct-agent-experience.md#codex-implementation-sequence) through one complete
>   conversation. Include steering, explicit queueing, supported decisions, safe refusals, linked child activity,
>   interruption, reattachment, clear and Restart. Keep terminal Codex unchanged. Expose the choice only after the
>   launch and recovery checks pass. Effort: `efforts/direct-agent-experience.md`.

### Scope boundaries and acceptance criteria

- **In scope:**
  - A distinct experimental structured launch **Codex (Farhelm)** (`codex-direct`) running
    `codex --no-daemon app-server --listen stdio://` inside the existing `agent-host` and `DirectAgentRuntime`, using
    only the destination host's existing Codex installation and sign-in.
  - Mandatory gateway-auth handshake (`capabilities.explicitGatewayOauth: true` on `initialize`, successful
    `account/gatewayOAuth/read` before any authenticated RPC including `model/list`, never calling login RPCs) and
    pre-ship verification of the Codex app-server guide's **Auth endpoints** restrictions (`R-K9N6P`).
  - Up-front refusal of unsupported configurations at both helm admission and supervisor start/Restart (including any
    configured Farhelm Codex API endpoint, Custom permission flags, and Command-tab agent declarations).
  - Default **Guarded** (`approvalPolicy: "on-request"`, `approvalsReviewer: "auto_review"`,
    `sandbox: "workspace-write"` with `capabilities.experimentalApi: false`), explicitly authorized **YOLO**
    (`approvalPolicy: "never"`, `sandbox: "danger-full-access"`), fail-closed containment on start/resume/`/clear` and
    `thread/settings/updated`, and gated optional **Guarded with human review** (`approvalsReviewer: "user"` under
    `capabilities.experimentalApi: true`, enabled only if PR 1 proves complete `additionalPermissions` and
    `availableDecisions`).
  - Once-only input delivery, mid-turn steering (`Enter` -> `turn/steer` with `expectedTurnId`, continuing the active
    turn and elapsed clock), explicit host-side **Queue** (`Ctrl+Enter` while busy, hidden when idle) with visible and
    screen-reader cues while busy showing that `Enter` steers and `Ctrl+Enter` queues even when reported settings or a
    queue count hide the fallback key hint, stale steers given back without touching a newer draft, turn-bound
    `turn/interrupt`, explicit next-turn `/model` and `/effort` selection (`model/rerouted` handled separately), and
    verified session-upload provenance for `localImage`/`localAudio` with voice recording race guards.
  - Uniformly keyed replies and thoughts (atomic in-place replacement/withdrawal, moderation display withholding) across
    ACP and Codex, reusing `ToolCall*` (with command exit code and unified-patch/typed file-change bodies without
    fabricating old/new file bodies) and `PlanUpdated` on the shared pane.
  - Bounded server-request registry, supported command/file/permission approvals, blocking and nonblocking
    `item/tool/requestUserInput` forms (with per-request action capabilities, exclusive `isOther`, and consequential
    connector-consent safeguards), explicit safe refusals for unsupported requests, pinned live subagent rows (3-row
    target plus overflow, no child history), and separate `has_background_work` protection on `Waiting` sessions for
    Restart confirmation and billed idle auto-suspend.
  - Gap recovery via bounded `thread/turns/list` + `thread/items/list`, captured-roots-only resume checked on the
    supervisor (compatible `cwd`, no known live owner including live terminal Codex via `R-893NT`, cold metadata check
    before replacing a running run), `thread/goal/get` pre-resume inspection and strict owning-helm active-goal consent,
    and atomic candidate-thread `/clear` with pre-publish capture withdrawal.
  - Public exposure in PR 7 across launcher, Settings, Restart/Replace/Clone, templates, CLI (`--agent codex-direct`),
    and approval cards, keeping terminal `codex` launches, sessions, templates, and saved records completely unchanged.
- **Explicitly out of scope:**
  - Farhelm-managed Codex sign-in, OAuth callbacks, token import/refresh, credential forwarding, or Farhelm Codex API
    endpoints on `codex-direct`.
  - External Codex thread import, terminal-to-direct conversion, thread browsers, child conversation history, local
    summarization, usage/cost displays, and any Claude Code direct implementation.
  - Editing `plans/`, editing user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`, or
    editing `efforts/direct-agent-experience.md` (leave the brief to plan review; include the effort reassessment and
    next-step recommendation in the delivery report).

## Decisions already made

The maintainer settled these eleven planning decisions (and the 2026-12-24 decisions in
`efforts/direct-agent-experience.md`). Do not reverse them silently.

1. **Workspace trust (`Settings → Agents → Codex` shared switch):** `Settings → Agents → Codex`'s existing
   off-by-default folder-trust switch (`codex_trust`) governs both terminal Codex and Codex (Farhelm) on local, SSH, and
   persistent hosts. Codex (Farhelm)'s Settings page links to that switch and the trust disclosure names both launch
   types. Terminal Codex keeps its temporary per-session profile file; Codex (Farhelm) passes trust via per-launch `-c`
   overrides without writing to `$CODEX_HOME`, leaving `$CODEX_HOME/config.toml` unchanged. Codex (Farhelm) auto-trusts
   in a session's own disposable sandbox or container. `R-AB9VF`'s terminal trust hint stays terminal-Codex-only.
2. **Active-goal resume consent (all three strict guards):** Before stopping or resuming a captured Codex (Farhelm)
   thread, Farhelm inspects `thread/goal/get` (metadata-only). Whenever a goal is active or its state is unknown, warn
   that autonomous work and spending may start before the first prompt and require explicit consent bound to
   `(host, thread, goal state, current launch)` on the owning helm, rechecked on the supervisor before stopping or
   resuming:
   - Never skipped by _Skip session confirmations_ (`R-HXPNJ`); the Interrupted card prompts (focus starting on Cancel,
     `R-4PAGG`) rather than resuming on one click (`R-W0R12`).
   - Agent-initiated Restart or named Create requires a direct **Allow** on a dedicated fail-closed approval card
     showing the spending/work warning (never waived by `R-M77NW` or `R-050NV`, no Always allow under `R-KWAT6`,
     own-host eligibility masked under `R-5V5T8`/`R-P5Y0N`, refused by older UIs under `R-Q6W9B`).
   - Bulk **Restart/Replace** leaves out any marked ended Codex (Farhelm) row with an active or unknown goal with a row
     line pointing to single-row Restart (`R-4B1FS`, `R-CH7N8`, `R-M429Y`).
3. **Waiting with ongoing background work on Restart:** Restart (and Restart with) asks for confirmation when a directly
   integrated agent reads `Waiting` while confirmed ongoing background work (running subagents or commands outliving a
   turn) continues, honoring _Skip session confirmations_ the same way a working agent does, with the supervisor
   rechecking both before stopping (`R-ZHVGQ`, `R-9BG71`, `R-2AHS7`, `R-6S5D7`, `R-12H9H`, `R-BB0YW`). An idle,
   waiting-only, or unknown live agent stays stopped unasked on Restart; billed sandbox idle auto-suspend still blocks
   conservatively on unknown post-gap state (`R-AM9XZ`, `R-0AT2H`, `R-4EN7D`, `R-0QQ0X`, `R-N0VYH`).
4. **Guarded containment and optional human review:**
   - Validate effective `approvalPolicy`, `approvalsReviewer`, and the full returned `sandbox` (writable roots, network,
     no unverifiable external/legacy/named-profile projection) on start, resume, `/clear`, and
     `thread/settings/updated`. Fail closed before releasing input if Guarded cannot be established. On unexpected
     mid-session widening, latch the YOLO warning where unrestricted, withhold further prompts and permission grants,
     send `turn/interrupt` if a turn is active, and fail the protocol run visibly (stating that interruption alone does
     not establish containment and pointing to Stop/Restart/Replace). Never silently switch between `auto_review` and
     `user`.
   - Enable **Guarded with human review** (`approvalsReviewer: "user"` + `capabilities.experimentalApi: true`) only if
     PR 1 proves complete `additionalPermissions` and `availableDecisions`; if not, leave it unavailable with a clear
     explanation and do not build dead picker/settings UI for it in PR 7. Default Guarded keeps `experimentalApi: false`
     and never widens the connection opt-in to obtain forms. Human review stays a sub-choice inside **Guarded**
     (`R-BCYZQ` unchanged; _Replace as guarded instead_ and YOLO's guarded alternative use `auto_review`; excluded from
     global permission memory). Surface it in launcher, Restart with, and approval cards first; defer CLI flags and
     template fields for human review to a later decision.
5. **Instruction delivery across start, `/clear`, resume, and compaction (`config/read` + `developerInstructions`):**
   Deliver Farhelm's instructions pointer (and blocked-agent instruction when enabled, plus any launch extra
   instructions in their existing order) via Codex's stable `developerInstructions` parameter on `thread/start`,
   `/clear`, and `thread/resume` (keeping `experimentalApi: false`, matching OpenAI's own Codex TUI pattern, and
   avoiding both `thread/inject_items`'s loss on compaction and `additionalContext`'s `experimentalApi: true` /
   `AdditionalContextGetter` deferral). Before calling `thread/start`, `/clear`, or `thread/resume`, call
   `config/read({ cwd })` to obtain Codex's already-layered `developer_instructions` (system -> user -> trusted project)
   and append Farhelm's block to it, leaving `baseInstructions` and `AGENTS.md` untouched. If `config/read` cannot
   establish the existing value, omit `developerInstructions` rather than risk clobbering user or project instructions.
   When instructions are off, omit `developerInstructions` so Codex uses its own config. Note and document the remaining
   limits in `R-ANJE2`, `R-035YF`, `R-WZ1M0`, and `R-ZWYMS`: Codex writes its developer-instruction message into the
   thread's rollout on disk until a later compaction replaces it; toggling instructions or Blocked-agents on Restart
   updates what future compactions re-inject (dropping Farhelm's block cleanly when turned off) without retroactively
   erasing pre-compaction rollout history or rewriting the resumed thread before compaction; fresh child agents with
   their own `developer_instructions` are not guaranteed to inherit it.
6. **Capture promotion after first turn and pre-publish `/clear` withdrawal:** Immediately withdraw any pre-clear
   capture in `supervisor.db` (synchronous, generation-fenced to `NULL` or `ActiveUnconfirmed`) before exposing `/clear`
   to viewers, so a reboot can never resurrect the pre-clear thread ID. Keep a newly opened or `/clear`ed root as
   unconfirmed (`Restart` unavailable) until its first user turn is accepted/completed (or verified by a cold metadata
   read), accepting the upstream gap that Codex exposes no explicit persistence-flush guarantee so a later Restart can
   still fail visibly without ever falling back to a fresh conversation or reverting to a pre-clear ID.
7. **Forms and child permissions (all five updates approved):**
   - Nonblocking forms (`blocking: false`) do not auto-open, enter `Waiting`, or block `Enter`, `Queue`, `Escape`,
     `Ctrl+C`, or voice auto-send.
   - Per-request form actions allow omitting generic Decline and Cancel on Codex forms (minimizing sends nothing).
   - Exclusive `isOther` custom text on a Codex choice question replaces any listed option rather than sending both
     together (Antigravity's paired independent fields keep their existing behavior).
   - Child-originating permission requests alone do not hold root steering, Queue, or new root starts.
   - Ambiguous-origin / connector-consent forms over `item/tool/requestUserInput` are treated as consequential (explicit
     selection and Submit with full scope visible, no preselected grant, no single-key acceptance, refuse unclear
     effects).
8. **Queue ordering and keyed wire shape:** One 7-PR plan, ordered after `keep-typed-messages.md` and
   `slash-menu-keeps-the-pick.md` since the maintainer approved that redesign on 2026-12-24. Reuse `ToolCall*` and
   `PlanUpdated` (adding only narrow typed fields Codex needs) and make replies (`AssistantTextDelta`) and thoughts
   (`ThoughtDelta`) uniformly keyed across both ACP and Codex under the protocol bump so the desktop transcript has one
   keyed path with no dual keyed/unkeyed branch.
9. **Per-PR review gate:** Option 1 — single fresh-context agent with the general charter below on `opus` at `high`
   effort.
10. **Release note:** `No release note needed.` (recorded verbatim in `## Release note` below).
11. **`/clear` on a busy agent (2026-12-24):** "Generally speaking, I agree with respect to clear refusing on a busy
    agent. That's okay as long as we're talking about the kind of busy where I can simply hit Escape enough and it
    becomes unbusy." On the planning page of the same day, about work that goes on after a turn, such as a dev server or
    a subagent, the maintainer chose "/clear goes ahead": the new conversation opens with a warning that names what is
    still running and says that Restart ends it (PR 6).

## Implementation outline and requirement sources

### Requirement sources

1. **Maintainer request and settled decisions:** The verbatim `TODO.md` entry above, the 2026-12-24 decisions and
   implementation sequence in `efforts/direct-agent-experience.md`, and Decisions 1–11 above (note that Decision 5
   supersedes the brief's earlier `thread/inject_items` choice after Codex `0.180.0` probes showed `thread/inject_items`
   is dropped on compaction while `config/read` + `developerInstructions` is automatically re-injected by Codex on every
   compaction over the stable API).
2. **Binding repository constraints:**
   - Exhaustive per-harness dispatch (`AGENTS.md`, "Code rules"; `INTERNALS.md`, `R-48XTJ`) across every home in
     `crates/farhelm-supervisor/src/agent_kind/mod.rs` — never write `kind == X`, `matches!` over specific harnesses, or
     a `_` arm in shared code.
   - Documented third-party interfaces only (`INTERNALS.md`, `R-K9N6P`), no shared Codex background daemon (`R-RA9ED`),
     no `$CODEX_HOME/config.toml` mutation (`R-3WWNF`, `R-ZED3J`), no stored/shipped OAuth or consumer credentials
     (`CONTRACT/global.md`, `R-RCF9H`).
   - Keep `crates/agent-host` binary/wire contract intact (`crates/agent-host/CONTRACT.md`) and keep checkpoint formats
     already on `main` and their golden fixtures frozen (`R-AE47K`, `R-FTVTY`); map their
     `SessionMeta.mid_turn_prompts: true` to `MidTurnBehavior::Split` on restore.
   - Bump `PROTOCOL_VERSION` whenever a PR lands wire changes atop a shipped protocol version (`R-Y8JWQ`, `R-GHG95`,
     `R-62WE3`, `R-BHMV9`, `R-1JE66`, `R-5ED51`); default-decode `SessionInfo.has_background_work: false` for cached
     `helm.db` rows (`R-W8FW7`) and preserve it on provisional `unknown` replies (`R-DGZFS`).
   - Never send the app's `prompt_id` to Codex (`R-QEZRK`): mint a separate supervisor `clientUserMessageId` mapped back
     to `prompt_id` in driver and checkpoint state.
   - Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/` (`plans/AGENTS.md`, "Editing rules";
     `website/AGENTS.md`, "Regular changes do not edit docs pages"). Leave `efforts/direct-agent-experience.md` to plan
     review; reassess the effort in the delivery report (`plans/.agents/planning.md`).
3. **Planner-proposed implementation choices (may be refined within the constraints above if a simpler shape fits):**
   - Pure, IO-free `crates/farhelm-supervisor/src/direct_agent/codex.rs` (plus focused submodules for JSON-RPC
     framing/types, server-request registry, subagent roster, and gap reconciliation) implementing `DirectAgentDriver`
     beside `acp.rs`.
   - Reuse existing `fill_cwd`, `resolve_trust_directory`, `toml_basic_string`, `CODEX_TRUSTED_CWD_PLACEHOLDER` /
     `CODEX_UNTRUSTED_CWD_PLACEHOLDER`, and `launches.rs`'s `workspace_trust_arguments` / `workspace_trust_enabled` /
     `workspace_trust_pins_approval_cwd` rather than creating a second trust `-c` encoder.
   - Reuse `bounded_command::GroupChild` and `launch::probe_stderr` redaction in one small multi-step stdio JSON-RPC
     probe helper for supervisor-side `thread/goal/get` and cold metadata reads (kept separate from `launch::HomeProbe`
     because these probes must run before stopping any existing run).
   - Do not scaffold speculative `farhelm` provider-conflict preflight machinery for deferred Farhelm Codex API
     endpoints; reject `credentials.codex_endpoint.is_some()` directly at helm admission and in
     `spawn_direct_agent_in_host` (never injecting `FARHELM_CODEX_ENDPOINT_TOKEN` into `AgentChildSpec.env`, while
     allowing Claude endpoints and GitHub tokens).
   - Reuse `OutboundKind`'s existing 7 variants (no new variants) and reuse `prompt_id` as the single Farhelm submission
     ID (mapped to a separate supervisor-minted `clientUserMessageId` for Codex per `R-QEZRK`).
   - Keep `LaunchHarness::CodexDirect` unoffered during PRs 1–6 via central exhaustive gating (`LaunchCompatibility` /
     `BUILT_INS` / `require_offered()`) rather than scattered `!= CodexDirect` checks, and introduce frozen checkpoint
     format (the next free number on `main`) once in PR 2 with all needed `LaunchPlan` fields (including
     `guarded_reviewer`) to avoid format churn across PRs 3–6.
   - Handle `DirectAgentDriver` bounded RPC deadlines via optional default-no-op trait methods (`next_deadline_ms` /
     `on_deadline`) wired into `runtime.rs`'s existing `tokio::select!`.

### Exhaustive touched paths (for routing and dispatch)

In addition to the new `crates/farhelm-supervisor/src/direct_agent/codex/` files, this stack touches:

- `crates/farhelm-proto/src/{lib.rs,launch.rs,launcher.rs,direct_agent.rs,direct_agent/question.rs,session_launch.rs,gui_api/mod.rs}`
  (note `crates/farhelm-proto/src` is a `mixed` directory: any new `.rs` file placed directly there needs an `[[owns]]`
  claim in its owning `CONTRACT.md`)
- `crates/farhelm-helm/src/{launches.rs,agent_requests.rs,approvals.rs,sessions.rs,aggregate.rs,checkout_config.rs,agent_hook_setup.rs,provisioning.rs,environment/mod.rs}`
- `crates/farhelm-supervisor/src/{agent_kind/mod.rs,agent_kind/persistent_hooks.rs,agent_kind/screen_reader.rs,launch.rs,pi_extension.rs,direct_agent.rs,direct_agent/driver.rs,direct_agent/runtime.rs,direct_agent/checkpoint.rs,direct_agent/transcript.rs,direct_agent/acp.rs,direct_agent/antigravity.rs,service/core.rs,service/core/direct_agents.rs,service/capture.rs,service/status.rs,store.rs}`
- `crates/farhelm/src/{main.rs,agent_client.rs,agent_instructions.rs}`
- `crates/gui/farhelm-gui/src/{harness.rs,hook_setup.rs,direct_agent/view.rs,direct_agent/transcript.rs,direct_agent/question.rs,direct_agent/slash.rs,direct_agent/view/question_dock.rs,launcher/draft.rs,launcher/words.rs,launcher/view/more_options.rs,launcher/launch/,permission/words.rs,approvals.rs,session_list.rs,session_list/menu.rs,session_pane.rs,settings/agent_trust.rs,templates.rs,terminal/drag_notice.rs}`
- `website/CONTRACT.md` (mapping update only; optional gotcha pointer in `website/docs-notes.d/`) and `TODO.md` (entry
  removal in PR 7).

### Planned 7-PR stack

1. **PR 1 (`01-codex-launch-probes`) — Launch verification, schema checks, and unoffered Codex identity:**
   - Refresh and verify published `codex app-server` JSON and TypeScript (`--experimental`) schemas across supported
     releases, check the Codex app-server guide's **Auth endpoints** restrictions (`R-K9N6P`), verify `-c` trust
     placement relative to `--no-daemon app-server --listen stdio://`, verify `config/read({ cwd })` +
     `developerInstructions` behavior, verify `capabilities.explicitGatewayOauth: true` + `account/gatewayOAuth/read`,
     and test whether `approvalsReviewer: "user"` under `capabilities.experimentalApi: true` supplies complete
     `additionalPermissions` and `availableDecisions` (record exact versions and capability verdicts in the plan log).
   - Add unoffered `LaunchHarness::CodexDirect` (`codex-direct`, experimental,
     `model_catalog() => LaunchHarness::Codex`, kept out of `BUILT_INS` / refused by `require_offered()` until PR 7) and
     `AgentKind::CodexDirect` (`StreamKind::DirectAgent`), plus optional `LaunchSelection.guarded_reviewer`
     (`skip_serializing_if = "Option::is_none"`), updating every exhaustive dispatch home in `agent_kind/mod.rs`
     (including all 16 `AntigravityAcp` dispatch sites). Bump `PROTOCOL_VERSION` if `main`'s current version has shipped
     (`R-GHG95`, `R-62WE3`, `R-1JE66`).
   - Reuse existing `workspace_trust_arguments` / `CODEX_TRUSTED_CWD_PLACEHOLDER` / `fill_cwd` in `compile_direct` (no
     second TOML encoder), sharing `codex_trust` (`Settings → Agents → Codex`) for installed hosts (`Some(true)` /
     `None`, matching `R-Q3STY`) and auto-trusting in session-owned disposable environments; extend
     `launches.rs::with_workspace_trust` for direct launches without `{farhelm_args}` so `CodexDirect` clone (`R-P3M2C`)
     and inherited spawn (`R-89YGK`, `R-N7W3Q`) work across differing trust policies (`R-B6R2W`). Keep
     `agent_instructions.rs::readiness_lines()` from advertising unoffered `CodexDirect` during PRs 1–6.
   - Enforce up-front refusal of configured Farhelm Codex API endpoints at both helm admission (ordinary hosts, recipes,
     agent create/clone, Restart with) and supervisor spawn/Restart (`credentials.codex_endpoint.is_some()`), never
     injecting `FARHELM_CODEX_ENDPOINT_TOKEN` into `codex-direct` child environments while allowing Claude endpoints and
     GitHub tokens. Refuse Custom flags and Command-tab declarations (`R-YHNGN`).
   - Add isolated-home and scripted-peer launch tests. Zero desktop transcript/pane edits in PR 1.
   - **Spec & manifest edits in PR 1:** `CONTRACT/harness-codex.md` (intro scoping terminal Codex apart from Codex
     (Farhelm), `R-RA9ED`, `R-T7RS3`, `R-V0VJX`, `R-MV6RX`, `R-PBPAY`, `R-QRTWV`, `R-ZED3J`, plus initial Codex
     (Farhelm) launch/sign-in rules), `CONTRACT/agent-integration.md` (`R-VPWKV`), `CONTRACT/tensorlake-hosts.md`
     (`R-BZABV`), `CONTRACT/environments-credentials.md` (`R-MQEMM`, `R-4GJDX`, `R-WTKZZ`),
     `CONTRACT/launch-agent-options.md` (`R-3WWNF`, `R-WCNA4`, `R-DAWVX`, `R-ZASES`, `R-AB9VF`),
     `CONTRACT/launcher-flow.md` (`R-FEC0R`), `CONTRACT/agent-cli-approvals.md` (`R-HMFAM`),
     `crates/farhelm-proto/CONTRACT.md` (add `"harness-codex"` to `implements`),
     `crates/farhelm-proto/src/launch/CONTRACT.md` (`R-0HJQN`, `R-CDEEH`, `R-50PZM`, `R-TZYXB`, new `guarded_reviewer`
     rule), `crates/farhelm-helm/src/launches/{CONTRACT,INTERNALS}.md` (`R-P8B0C`, `R-F6ZGS`, `R-DHX8N`, `R-X4VC4`,
     `R-HZQNR`, `R-XAPXM`, `R-Q3STY`, `R-B6R2W`, new `R-TW6AZ` sibling),
     `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (add `"harness-codex"` to `implements`),
     `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-ZVWEX`),
     `crates/farhelm-supervisor/src/agent_kind/{CONTRACT,INTERNALS}.md` (`R-V7NRR`, `R-ZW5KV`, `R-46AQ9`, `R-FMHBT`,
     `R-B4ZCE`, `R-3E2NR`, `R-Z5CJW`, `R-YD5T9`), and `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-8WHZV`).
2. **PR 2 (`02-codex-driver-and-checkpoint`) — Codex driver core, instruction delivery, and frozen checkpoint:**
   - Implement `crates/farhelm-supervisor/src/direct_agent/codex.rs` (and submodules) as a pure `DirectAgentDriver`
     sibling of `acp.rs`: `initialize`/`initialized`, mandatory `account/gatewayOAuth/read` before authenticated RPCs,
     `config/read({ cwd })` + composed `developerInstructions` on `thread/start` (`ephemeral: false`, omitting
     `developerInstructions` if `config/read` cannot establish the existing value or when instructions are off; never
     touching `baseInstructions` or `AGENTS.md`), effective `approvalPolicy`/`approvalsReviewer`/`sandbox`/provider
     validation before releasing input (fail closed per Decision 4, including `thread/settings/updated` widening latch
     and containment), strict root-thread filtering (keeping child traffic out of root transcript), typed client/server
     JSON-RPC ID namespaces, bounded outstanding request table + deadline hook in `runtime.rs`, and structured JSON-RPC
     error translation (`R-R73TB`).
   - Add a frozen checkpoint format (the next free number on `main`) with `CheckpointProtocol::Codex` (`"codex"`) and
     golden adoption fixtures for both ACP and Codex while keeping every earlier format immutable (`R-AE47K`,
     `R-FTVTY`). It keeps the record and list of prompts, the conversation number and the write-ahead prompt ID as
     `keep-typed-messages` stores them, for both protocols, and already has what PR 3 needs: the turn a held steer is
     bound to, all prompt IDs of a turn, `clientUserMessageId` in the write-ahead record, `PromptIntent` and the state
     `Refused`. A field found missing after the format has shipped takes the next number.
   - Add durable capture confirmation distinction (`ActiveUnconfirmed` vs. `Confirmed`) with synchronous
     generation-fenced pre-publish capture withdrawal so an unused or newly cleared root stays unconfirmed (`Restart`
     unavailable, blocking `R-BQ832`'s uncommitted-conversation fallback) until its first user turn is
     accepted/completed (Decision 6).
   - Wire `new_driver`, `restore_driver`, and supervisor adoption tests behind real `agent-host`.
   - **Spec & manifest edits in PR 2:** `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (add `"harness-codex"`
     to `implements`; update `R-AE47K`, `R-PS4ZX`, `R-3CZP5`, `R-650Q4`, `R-GB1W8`, `R-A6JEC`),
     `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-CR9TC`, `R-BQ832`, `R-K32D7`),
     `CONTRACT/agent-integration.md` (`R-ANJE2`, `R-035YF`, `R-WZ1M0`, `R-ZWYMS`, `R-V10HW`),
     `crates/farhelm-supervisor/src/service/capture/{CONTRACT,INTERNALS}.md` (add `"direct-agents"` to `implements`;
     update `R-32V9K`, `R-6K6BY`, `R-X4A5H`, `R-36P1Z`, `R-E8CAF`, and `R-ABQ1B` if capture mirror stores
     `ActiveUnconfirmed`), `crates/farhelm-supervisor/src/store/CONTRACT.md` (new durable capture confirmation state &
     synchronous pre-publish `/clear` withdrawal rule), `crates/farhelm-supervisor/src/service/core/CONTRACT.md`
     (`R-F9K19`), `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-FFRWB`, `R-30RW7`),
     `CONTRACT/session-status-row.md` (`R-X68AF`, `R-X3YRS`), and `CONTRACT/sessions-restart.md` (`R-3XDE5`, `R-S249S`).
3. **PR 3 (`03-codex-input-steer-queue`) — Once-only input, steering, explicit Queue, next-turn settings, and
   attachments:**
   - The host's record of every prompt's fate, the `Stop` input and the app's outbox are on `main` since
     `keep-typed-messages`, protocol-neutral in `crates/farhelm-supervisor/src/direct_agent/prompts.rs`. Build on them.
     Do not add a second disposition list, a second submission ID or a retraction key. `SendPrompt` already has the
     prompt ID. It gains `PromptIntent` (`Default` / `Queue`) and, for a steer, the turn number the viewer saw. Replace
     `SessionMeta.mid_turn_prompts` with 3-way `MidTurnBehavior` (`Wait`, `Split`, `Steer`), mapping every earlier
     checkpoint format's `mid_turn_prompts: true` to `Split` on restore (`R-AE47K`, `R-FTVTY`). Bump `PROTOCOL_VERSION`
     if shipped (`R-GHG95`, `R-62WE3`, `R-BHMV9`).
   - How a steer settles in that record:

     | What happens                                                           | State and what the user sees                                                                      |
     | ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
     | It arrives and its turn is over, or no steer is possible               | refused by ID. The app gives it back as any refused prompt                                        |
     | It is held (a root permission waits, an earlier steer is unanswered)   | `Waiting`, in the one `PromptQueue`, bound to its turn. `Stop::Queued` takes it back              |
     | Its turn ends while it is held                                         | refused by ID, as above. It never goes to the next turn                                           |
     | It is written                                                          | `Sent`, still listed, no longer retractable                                                       |
     | Codex accepts it                                                       | its `UserPrompt` row appears inside the turn                                                      |
     | Codex rejects it (`expectedTurnId` mismatch, `activeTurnNotSteerable`) | refused by ID, after the write: the one place where a written prompt is known not to have arrived |
     | The run ends, or output is lost, before Codex answers                  | `Uncertain`, unless its `clientUserMessageId` is found in the history that PR 6 reads             |

     A refused steer is settled in the record as `Refused`, a state that this plan adds, and is not in the undelivered
     list, unless the attachment that sent it has ended, whoever is attached now: then it is settled as `Undelivered`
     and goes there. The outbox table gains a row: `Refused`, saved: the app gives it back. Test a steer that Codex
     rejects after another viewer took over, and one whose refusal is lost with the connection. The outbox entry of a
     steer ends with its row, its refusal or its place in that list, not already when it is saved. So a rejected steer
     comes back with its files, into an empty editor or under Up beside a note, and Enter sends it as a new turn.
     Nothing overwrites a newer draft. For `turn/start`, Codex's reply or the echoed `clientUserMessageId` is the proof
     that Codex read the prompt, which each driver reports in its own way. A steer's proof is its accepted reply.
   - `Turn` holds the IDs of all prompts in it, since a steered turn has several. `Stop::Prompt(id)` for a steer that
     was accepted means the turn that it joined. `Stop::Turn(n)` sends `turn/interrupt` for that turn and no other.
     `Stop::Request` and `Stop::Pending` do for Codex what they do for ACP: answer one waiting request between turns as
     cancelled, and give up on an unanswered setting change or `/clear`.
   - In `codex.rs`: mint a separate opaque supervisor `clientUserMessageId` per submission mapped back to `prompt_id`
     (never sending `prompt_id` to Codex, `R-QEZRK`), kept with the write-ahead record; implement `turn/start`,
     `turn/steer` (`expectedTurnId`), explicit host-side Queue, ordered rapid steers, unsolicited root turns, paged
     `model/list` after gateway check, and explicit next-turn `/model` and `/effort` (pending shown separately from
     active, settled only from confirmed thread settings, `model/rerouted` handled separately, explicit fate of unsent
     pending selection on rejection — cleared preserving last settled state, retraction — retained until next turn
     starts, `/clear` — cleared unless settled, and Restart — never persisted to `direct_config_overrides` until
     confirmed).
   - Verify on the supervisor that every attachment belongs to this session's completed uploads before handing
     `localImage`/`localAudio` paths to Codex (`R-MQ6EB`), keep positive audio-support checks and voice recording race
     guards.
   - Update GUI `DirectAgentView` composer for explicit `Queue` (`Ctrl+Enter` while busy, hidden when idle; bounded tab
     order `R-7Q1B1`), clear visual and screen-reader cues while busy showing that `Enter` steers the active turn and
     `Ctrl+Enter` queues (including when reported settings or a queue count hide the empty-area fallback key hint),
     pending next-turn Model/Effort display, and the outbox's note for a steer given back, while keeping Antigravity
     (`Split`) and `Wait` unchanged. `/model` and `/effort` go through the menu and the draft kinds of
     `slash-menu-keeps-the-pick`. Extend the generated test `one_prompt_has_one_fate` to the Codex driver with steers,
     rejected steers, Queue and a turn that ends under a held steer.
   - **Spec & manifest edits in PR 3:** `CONTRACT/direct-agents.md` (`R-ATSYP`, `R-QHC43`), `CONTRACT/harness-codex.md`
     (steering, Queue, next-turn controls rule), `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`,
     `R-6A50T`, `R-77XBE`, `R-7KWMV`, `R-MQ6EB`), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`,
     `R-S4ME6`, `R-ACCKR`, `R-HCKBW`, `R-D4659`, `R-A6JEC`), `crates/farhelm-supervisor/src/store/CONTRACT.md`
     (`R-ZRWZT`), and `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (add `"harness-codex"` to
     `implements`; update `R-A70GF`, `R-P8XKC`, `R-DBDAA`, `R-51AQN`, `R-7Q1B1`).
4. **PR 4 (`04-codex-conversation-projection`) — Uniformly keyed replies/thoughts and shared-pane parity:**
   - Make replies (`AssistantTextDelta`) and thoughts (`ThoughtDelta`) uniformly keyed across both ACP and Codex with
     supervisor-minted local keys (`R-5B6V2`) and monotonic content revisions for atomic in-place replacement and
     withdrawal, reusing `ToolCall*` (adding narrow fields: command `exit_code`/status for command folding, and typed
     unified-patch file-change `ToolBody` with proposed/applied/failed states without fabricating `old_text`/`new_text`
     per `R-BGGMT`) and `PlanUpdated` (`turn/plan/updated`); bump `PROTOCOL_VERSION` if shipped (`R-GHG95`, `R-62WE3`).
   - Preserve golden checkpoint adoption of every earlier format (`R-AE47K`, `R-HADPJ`): in `checkpoint::decode_event` /
     `restore_events`, synthesize stable legacy item keys and monotonic revisions for unkeyed `assistant_text_delta` and
     `thought_delta` events from earlier formats and seed ACP's key counter past them so no retained replies or thoughts
     are dropped across upgrades.
   - Map `userMessage`, `agentMessage` (honoring `moderation.display` hide/block atomically with zero leakage through
     transcript, copy, search, or accessibility), `reasoning.summary` only, `commandExecution` + `commandActions`,
     `fileChange` + `patchUpdated` (no duplicate cumulative `turn/diff/updated`), `mcpToolCall`, web search, and image
     items. A steer closes the current work group without ending the turn; show one total duration on normal completion
     and honor observation-clock rules (`R-3WY57`).
   - Apply keyed replacements atomically in the GUI on top of the landed viewport-rendering and adaptive-table-widths
     pane: rebuild affected Markdown/tables/work-group counts, invalidate cached row heights and offscreen accessible
     text, reset rewritten table sizing, preserve folds/anchors/scroll for surviving content, and clear stale link hit
     targets and selection/copy ranges. Add live vs. reattached vs. fresh-layout comparison tests at wide and narrow
     widths (including mid-scroll link/table rewrites and moderation withdrawal). Also measure Codex's output-chunk size
     and delivery cadence alongside typing and scrolling responsiveness in a long conversation, and record the
     measurements in the delivery report so we can see whether streaming needs further optimization.
   - **Spec edits in PR 4:** `CONTRACT/direct-agents.md` (`R-P2FZ3`, `R-3WY57`, `R-PW8TS`, `R-Z6HX9`, plus new
     moderation-display withholding rule), `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-5B6V2`, `R-MG4R6`,
     `R-77XBE`, `R-BGGMT`), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`, `R-PS4ZX`, `R-ZE9PQ`
     snapshot shedding priority), and `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-F20D9`,
     `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`, `R-NZ6AQ`, `R-NFHM0`).
5. **PR 5 (`05-codex-decisions-and-children`) — Decisions, nonblocking forms, pinned subagents, and Waiting+background
   work:**
   - Implement bounded server-request registry keyed by `(generation, typed JSON-RPC request ID)` separate from
     transcript: `item/commandExecution/requestApproval` (`writeStdin`, safe decline on unverified
     `networkApprovalContext`, intersection of supplied and supported choices), `item/fileChange/requestApproval` (exact
     patch match, patch-change invalidation, decline non-null `grantRoot`), `item/permissions/requestApproval` (explicit
     turn-scoped subset or empty grant), `item/tool/requestUserInput` (keeping `experimentalApi: false` on default
     Guarded and explicitly refusing unsupported questions rather than widening the opt-in; when active on a verified
     connection, supporting blocking and nonblocking forms, per-request action capabilities omitting Decline/Cancel,
     exclusive `isOther`, refusing secrets, and enforcing consequential-choice safeguards on ambiguous-origin /
     connector-consent forms), `mcpServer/elicitation/request` decline, and negative/unsupported replies for dynamic
     tools, attestation, and external token refresh.
   - Implement bounded pinned subagent roster (`Thread.parentThreadId`, `collabAgentToolCall`, `subAgentActivity`,
     `source.subAgent.thread_spawn`, provisional state for early child status, 3-row target + overflow above activity
     line, per-row elapsed intervals from observation clock, no child history, `HostText` escaping).
   - Add `#[serde(default, skip_serializing_if = "is_false")] has_background_work: bool` on direct runtime status and
     `SessionInfo` (preserving cached `has_background_work` on provisional `unknown` mutation replies, `R-PR742`,
     `R-DGZFS`; emitting `SessionsChanged` when it flips, `R-MQYER`; bumping `PROTOCOL_VERSION` if shipped per
     `R-BHMV9`, `R-62WE3`), wire it through session list lifecycle guards (`R-12H9H`), Restart / Restart with /
     `farhelm agent restart --stop-if-running` confirmation (`R-ZHVGQ`, `R-9BG71`, `R-2AHS7`, `R-6S5D7`, `R-V600X`,
     `R-CRBR1`, `R-K9R36`, `R-BB0YW`, updating `crates/farhelm/src/agent_instructions.rs`), and billed sandbox idle
     auto-suspend (`R-AM9XZ`, `R-0AT2H`, `R-4EN7D`, `R-0QQ0X`, `R-N0VYH` — keeping post-gap unknown child coverage
     conservative for auto-suspend). Show `Working` + background count with no root clock when root is idle and
     confirmed background work continues; keep `Waiting` prioritized. Define `R-ZE9PQ` snapshot shedding order so
     pending requests, waiting questions, and held prompts never shed ahead of subagents (their record and list travel
     beside the snapshot, `R-ACCKR`).
   - **Spec & manifest edits in PR 5:** `CONTRACT/direct-agents.md` (`R-N40W8`, `R-YC4WY`, `R-ATSYP`, `R-QHC43`,
     `R-P2FZ3`, `R-3WY57`, `R-TVR0D`), `CONTRACT/harness-codex.md` (decisions, safe refusals, linked children rule),
     `CONTRACT/destructive-consent.md` (`R-9BG71`), `CONTRACT/sessions-restart.md` (`R-ZHVGQ`, `R-2AHS7`),
     `CONTRACT/sessions-lifecycle.md` (`R-6S5D7`, `R-V600X`), `CONTRACT/session-status-row.md` (`R-NDD3T`, `R-2FVZK`),
     `CONTRACT/environments-sandbox-sessions.md` (`R-AM9XZ`, `R-0AT2H`, `R-N0VYH`), `CONTRACT/tensorlake-hosts.md`
     (`R-0QQ0X`), `CONTRACT/agent-integration.md` (`R-4MQ7F`, `R-4ANQM`), `CONTRACT/agent-cli-core.md` (`R-CRBR1`),
     `CONTRACT/keyboard-focus.md` (`R-Y35VV`), `CONTRACT/voice-dictation.md` (`R-27FD6`),
     `CONTRACT/notifications-alerts.md` (`R-E7RV8` — scoping Waiting alerts to blocking forms),
     `crates/farhelm-proto/CONTRACT.md` (new `SessionInfo.has_background_work` rule),
     `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-6A50T`, `R-77XBE`, `R-7KWMV`, `R-BGGMT`),
     `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-4EN7D`),
     `crates/farhelm-helm/src/session_list/{CONTRACT,INTERNALS}.md` (`R-PR742`, `R-DGZFS`),
     `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md` (add `"R-AM9XZ"` to `implements_rules`; update
     `R-AE47K`, `R-PS4ZX`, `R-N0Z5E`, `R-2G0T3`, `R-FW5K0`, `R-S4ME6`, `R-ACCKR`, `R-HCKBW`, `R-ZE9PQ`, `R-BQ832`),
     `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (new runtime-derived `has_background_work` &
     `SessionsChanged` rule), `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (`R-BB0YW`),
     `crates/farhelm/src/agent/CONTRACT.md` (`R-K9R36`),
     `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-F20D9`, `R-P8XKC`, `R-DBDAA`, `R-K1HWE`,
     `R-2TX7X`, `R-7Q1B1`), and `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-12H9H`).
6. **PR 6 (`06-codex-recovery-and-clear`) — Gap recovery, captured-root resume, active-goal consent, and atomic
   `/clear`:**
   - Implement gap recovery via bounded descending `thread/turns/list` + `thread/items/list` merged by ID, preserving
     live decisions and handling resumed unfinished items and orphaned command completions.
   - Implement captured-roots-only resume (`thread/resume` with `excludeTurns: true`, passing `config/read({ cwd })` +
     composed `developerInstructions` per Decision 5): validate on the supervisor across GUI, CLI, templates, agent
     requests, and Restart with that the ID is a current root captured by a matching durable Farhelm direct Codex launch
     on this host, has compatible `cwd`, and has no known live owner (checking both live `CodexDirect` sessions and live
     terminal `Codex` sessions via `R-893NT`'s verified persistent thread ID, without adding a cross-process lock file,
     `R-7NVTN`). Run a cold metadata check via the `GroupChild` probe helper (rejecting non-captured IDs before spawning
     Codex, passing no `FARHELM_SESSION_TOKEN` or `FARHELM_SUPERVISOR_SOCK`, setting `explicitGatewayOauth: true`,
     bounded within `HOST_REPLY_BOUND`, treating timeout/error as unknown) before replacing a running process; surface
     missing-record notifications (`R-H13YT`, `R-KNZ9K`) and never fall back to a fresh start or revert to a pre-clear
     ID.
   - Implement metadata-only `InspectResumeGoal` RPC (`thread/goal/get`, bounded within `HOST_REPLY_BOUND`, typed helm
     response, timeout/error treated as unknown) and bound active-goal consent across Restart, Interrupted card (focus
     on Cancel, `R-4PAGG`), Restart with, named-conversation Create, agent-initiated Restart/Create (direct Allow on a
     fail-closed card kind, never waived by `R-M77NW`/`R-050NV`, no Always allow `R-KWAT6`, own-host eligibility masked
     `R-5V5T8`/`R-P5Y0N`, refused by older UIs `R-Q6W9B`, updating `crates/farhelm/src/agent_instructions.rs`), and Bulk
     Restart/Replace (skip active/unknown-goal rows with a row line pointing to single-row Restart, failing closed on
     the supervisor under `R-M429Y`). Never skipped by _Skip session confirmations_ (`R-HXPNJ`). Bump `PROTOCOL_VERSION`
     if shipped (`R-GHG95`, `R-BHMV9`, `R-5ED51`).
   - Implement atomic candidate-thread `/clear` (`sessionStartSource: "clear"`, `config/read({ cwd })` +
     `developerInstructions`, effective settings check, synchronous generation-fenced withdrawal of pre-clear capture in
     `supervisor.db` before exposing switch, unsubscribe retired thread after commit). It is refused as `R-BWGME` says
     since `stop-first-then-clear`: while a turn, a waiting prompt, a request, a blocking form or an unanswered setting
     change is in the way, or another clear is under way, with nothing lost. The app keeps the user's messages until the
     switch is committed: only then does the conversation number go up and the pending clear count as named. Another
     agent's prompt waits at the host and goes to the conversation that the clear leaves, the old one when the candidate
     fails, as R-BWGME says. Restart is not refused meanwhile and carries them. A `Stop::Pending` before the candidate
     is committed drops it.
   - Background work and `/clear` (Decision 11): it does not refuse `/clear`. The new conversation opens with a warning
     that names the old one's subagents and commands that go on running, and says that Restart ends them, or Stop where
     Restart isn't offered. They still count as `has_background_work`. Escape does not end them: it stops a turn, not a
     dev server that was meant to go on. So nothing refuses `/clear` that Escape cannot end. Test it with work that goes
     on.
   - Add crash tests on both sides of clear commit and first prompt, stale viewer rejection across clear and Restart,
     supervisor restart/adoption mid-frame, and automatic goal turn racing queued start.
   - **Spec & manifest edits in PR 6:** `CONTRACT/durability-and-upgrades.md` (`R-W0R12`, `R-2DFP2`),
     `CONTRACT/destructive-consent.md` (`R-9BG71`, `R-MSEN9`, `R-HXPNJ`), `CONTRACT/sessions-restart.md` (`R-75ND8`,
     `R-3XDE5`, `R-TK73X`, `R-4JAN2`, `R-K9YVJ`, `R-BPTZ2`, `R-ZHVGQ`, `R-2AHS7`), `CONTRACT/sessions-lifecycle.md`
     (`R-0B625`), `CONTRACT/session-view.md` (`R-1DHJ0`), `CONTRACT/session-status-row.md` (`R-CYAAA`),
     `CONTRACT/session-list.md` (`R-4B1FS`, `R-CH7N8`), `CONTRACT/session-creation.md` (`R-QD59H`, `R-EKYNT`,
     `R-Q5K2X`), `CONTRACT/agent-cli-approvals.md` (`R-M77NW`, `R-050NV`, `R-0HEFD`, `R-8TVE4`, `R-KWAT6`, `R-RS4TZ`,
     `R-PQBQ7`), `CONTRACT/agent-cli-core.md` (`R-B9YFG`), `CONTRACT/agent-cli-launch.md` (`R-HQ0R3`),
     `CONTRACT/direct-agents.md` (`R-QHC43`), `CONTRACT/harness-codex.md` (captured-roots, goal consent, `/clear` rule),
     `CONTRACT/keyboard-focus.md` (`R-YNKQ8`, `R-4PAGG`), `CONTRACT/notifications-notices.md` (`R-H13YT`),
     `crates/farhelm-proto/CONTRACT.md` (`R-M429Y`, new `InspectResumeGoal` & goal-consent precondition rule),
     `crates/farhelm-proto/src/gui_api/CONTRACT.md` (add `"sessions-restart"` and `"direct-agents"` to `implements`),
     `crates/farhelm-helm/src/sessions/CONTRACT.md` (add `"harness-codex"` to `implements`; new bounded
     `InspectResumeGoal` rule), `crates/farhelm-helm/src/approvals/CONTRACT.md` (`R-5V5T8`, `R-P5Y0N`, `R-QK3AE`),
     `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (add `"direct-agents"` to `implements`; update `R-Q6W9B`),
     `crates/farhelm-helm/src/launches/INTERNALS.md` (`R-5JQT6`),
     `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-AE47K`, `R-A6JEC`, `R-2G0T3`, `R-BWGME`,
     `R-3CZP5`, `R-650Q4`, `R-05KGH`, `R-BQ832`, `R-K32D7`), `crates/farhelm-supervisor/src/service/core/CONTRACT.md`
     (`R-RG0ME`, `R-FKKYZ`, `R-K2W85`, new supervisor-side `InspectResumeGoal` & cold-metadata probe rule, plus
     `R-7PZ55` if reading launch program word), `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`
     (`R-BB0YW`), `crates/farhelm/src/agent/CONTRACT.md` (`R-K9R36`),
     `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` (`R-A8JR4`), and
     `crates/gui/farhelm-gui/src/launcher/launch/{CONTRACT,INTERNALS}.md` (add `"harness-codex"` to `implements`; update
     `R-AVXBQ`).
7. **PR 7 (`07-codex-expose-choice`) — Public exposure, gated human-review UI, acceptance suite, and TODO removal:**
   - Remove the unoffered gate on `LaunchHarness::CodexDirect` (`codex-direct`) across launcher chips/search/recents/
     templates/quick launches, Restart with / Replace with / Clone, Settings → Agents (with link to Codex's shared
     folder-trust switch and updated disclosure wording), agent CLI (`--agent codex-direct`, `--conversation`
     captured-root check, `crates/farhelm/src/agent_instructions.rs`), and approval cards. Ensure experimental badging
     (`R-X7A0R`, `R-MVNCQ`) and zero hardcoded Antigravity wording in shared direct surfaces.
   - Enable **Guarded with human review** (`approvalsReviewer: "user"` + `experimentalApi: true`) in launcher, Restart
     with, and approval cards (e.g., `Guarded (human review)` chip) **only** if PR 1's verification proved complete
     grants and supported decisions (and keep it out of CLI flags, templates, permission memory, and guarded
     alternatives per Decision 4); otherwise omit the picker/UI and keep a clear unavailable explanation.
   - Run the full acceptance and regression suite: terminal Codex unchanged (including migration/decoding of existing
     serialized `codex` launches), side-by-side Antigravity (Farhelm) regression, pre-existing custom agent with ID
     `codex-direct` still loadable/editable (`R-7K330`), authorization across every entry point, and remove the covered
     `TODO.md` entry in this final PR.
   - **Spec & manifest edits in PR 7:** `CONTRACT/launch-agent-options.md` (`R-GGZXH`, `R-ANTM3`),
     `CONTRACT/harness-codex.md` (`R-83YSA`, `R-C8CGS` — Settings-page and trust-disclosure UI wording upon exposure),
     `CONTRACT/direct-agents.md` (`R-X7A0R`, intro), `CONTRACT/agent-cli-launch.md` (`R-26DT9`, `R-CYK8Y`),
     `CONTRACT/agent-cli-approvals.md` (`R-PQBQ7`, `R-BT402` if human-review chip enabled),
     `CONTRACT/agent-integration.md` (`R-0QJFB` — `blocked_agents()` iterates `BUILT_INS` once exposed),
     `CONTRACT/notifications-alerts.md` (`R-E7RV8` — add `Codex (Farhelm)` to the closed Waiting-capable list),
     `CONTRACT/session-status-row.md` (`R-PE5YE` if human-review label enabled), `CONTRACT/settings-and-preferences.md`
     (`R-AP3N5`), `crates/farhelm-helm/src/launches/INTERNALS.md` (`R-T25SQ`), `crates/farhelm/src/agent/CONTRACT.md`
     (`R-7XYR0`, `R-RH61W`), `crates/gui/farhelm-gui/src/launcher/CONTRACT.md` (add `"harness-codex"` to `implements`),
     and `website/CONTRACT.md` (add `"direct-agents"` to `codex.md`'s `parts`, and add `"harness-codex"` symmetrically
     to `settings.md`, `work-in-a-session.mdx`, `session-list.mdx`, and `stop-restart-resume.mdx`; do **not** edit
     `website/src/content/docs/`; optionally drop a brief factual pointer note in `website/docs-notes.d/` if a subtle
     gotcha warrants one).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, a new parser, installation registry,
recovery protocol, compatibility layer, a new mechanism that duplicates an existing one, or a generalization the outline
did not plan), or before another corrective repair round after repeated reviews of the same component, run a
fresh-context sub-agent at the executing session's own model and effort with the planning charter verbatim below. Supply
the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out), naming a private findings file in your scratch directory:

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

Reuse an existing review checkpoint when it can answer this question rather than scheduling periodic swarms. Give any
same-model sub-agent bounded units within the outline; if an unapproved new mechanism is discovered mid-unit, leave that
part unimplemented and report the dependency honestly. A close reuse-versus-duplication call that planning did not
foresee is a routine fork when every option stays within the agreed scope: decide it after the reassessment and log it
as `DECISION`.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(checked against the nearest Git worktree or jj workspace containing the working directory; a `.git` file counts as well
as a `.git` directory, and an enclosing checkout is never tried if the nearest one fails). Before starting the resume
protocol or creating any log, confirm that a remote of the nearest checkout points at `scode/farhelm` (comparing host,
owner, and name, SSH or HTTPS, with or without `.git`). If not, stop immediately without writing anything and report the
mismatch. Every repository path in this file is relative to that checkout's root.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, resolve the working log via
`cargo xtask records path plan/direct-agent-codex` (`plans/.agents/outside-files.md`, "Files outside the repository")
and invoke the `agent-resumeable` skill anchored at `log.md` in that directory. If `log.md` already exists, read all of
it and cross-check it against GitHub's open `plan/direct-agent-codex/*` PRs and any `## Decisions` on freshly fetched
`main@origin` before resuming (running step 7's resume check). If `log.md` does not exist, this is a fresh start.

## Execution mode

This goal runs in explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or a
lower effort than your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
point; if `scode-galaxy-brain` is already active when the run starts, this explicit no-workhorse choice is the
maintainer's instruction to stop it.

Same-model sub-agents at your own model and effort are allowed and worth considering when independent investigations or
disjoint implementation slices will finish sooner without costing quality (using separate worktrees or jj workspaces
when writers could otherwise conflict, merging results back under your sole ownership of `jjstack` and every PR). Launch
a sub-agent natively when available, or through `scode-harness-shellout` when the demanded model is not available
natively.

The required checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from any delegation ban and are
never routed through galaxy-brain: the resume check, the cold reads of Blocked questions and delivery reports, the
spec-compliance review at steps 8 and 11 (`.agents/spec-compliance-review.md`), and the single final holistic
user-facing text review at step 11 (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high`
effort). The per-PR review gate below and any scope reassessment review are likewise required and exempt.

## PR discipline

Build the 7 PRs as a linear stack using the `jjstack` skill with bookmarks `plan/direct-agent-codex/01-...` through
`plan/direct-agent-codex/07-...`, based on `main@origin` (or the rebased tip of this plan's own open PRs on resume, per
`plans/.agents/executing.md`, "Executing one plan", step 6; never another plan's PRs). Stay on the step-6 base without
rebasing onto `main@origin` mid-stack or before delivery. Keep every PR a draft; never mark ready and never merge.
Restructure the owning PR instead of stacking a fix on top, including open PRs from an earlier run. Never edit `plans/`.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
`.agents/test-evidence.md`, `.agents/validation.md`, and `.agents/test-authoring.md` for test/fixture changes) for every
PR. Leave `efforts/direct-agent-experience.md` untouched during execution (`Status:`, direction, decisions,
`## Review of direct-agent-codex`, and new TODOs belong to plan review) and include an effort reassessment and next-step
recommendation in the delivery report.

## Review gate

Before finishing any PR — and before launching step 8's spec-compliance review on qualifying PRs — delegate an
independent review of that PR's changes to a single fresh-context agent with the general charter below, demanded at
**`opus` with `high` effort** (launched natively if available or through `scode-harness-shellout`; do not substitute
another model or effort, and do not run a review swarm). Address its findings before moving on.

Supply the reviewer with the checkout root, the PR's git commit range or bookmark, the private scratch file where it
must write findings, and the charter below (with no conversation history from the executing session):

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

## Resource watchdog

Right after the resume protocol and before any heavy build or sub-agent launch, start the `scode-build-goal` resource
watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` next to the executing harness's `scode-build-goal` `SKILL.md`
  with symlinks resolved (`realpath`). Put the status file at `farhelm-plan-direct-agent-codex-watchdog.json` in the
  parent directory of the executing checkout (derived per `scode-build-goal`'s "Placing the files" section) — never
  inside the `plan/direct-agent-codex` record directory.
- **Watched paths and thresholds:** Pass `--path` for the executing checkout root, the home directory, `/tmp`, the
  directory holding the status file, your session scratch directory, and any worktree or build directory on another
  filesystem (restarting the sampler when adding one), with a 60-second interval and the script's default alert levels
  (filesystem under 5 GiB free or under 25% for volumes under 20 GiB, or under 10% while under 20 GiB; memory/cgroup
  under 10% available while under 4 GiB).
- **Harness wiring and verification:** Follow `scode-build-goal`, "Resource watchdog" for Claude Code (`Monitor` pair),
  Codex (`skillette-codex-wake-on-exit` observer first, then sampler), or the documented background-sampler fallback.
  Prove alert, exit, and stale detection on throwaway scratch status files with `--interval 5` before starting the real
  monitors.
- **Acting on alerts and lifecycle:** On `ALERT`, `WORSE`, or a failing `watchdog check`, stop launching new sub-agents
  or builds, clean up owned worktrees/caches, wait for or stop the offending child, and resume only once `check` passes
  (logging a blocker if nothing owned can free enough). On `STALE`, `ERROR`, or monitor death, pause launches, stop any
  hung sampler, restart monitoring, and run `check`. Record handles, paths, and mechanism in `log.md`, reconcile any
  still-fresh earlier session's sampler on resume, run `check` before each workload launch and at natural boundaries,
  and stop owned monitors when the run closes.

## Decision logging and unattended fallback

Log every consequential implementation fork in `log.md` with a scannable `DECISION` label and the alternatives
considered.

Unattended means no questions (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no closing "should I...?" or menu of optional next steps. Resolve
routine implementation forks within the agreed scope, Decisions 1–11, and the module specs, log them as `DECISION`, and
keep moving. If a fork requires a maintainer-only decision — a material scope expansion, weakened guarantee, omitted
required behavior, an unlisted maintainer-gated spec change (`.agents/spec-compliance-review.md`, "Rules that need the
maintainer"), or a conflict that needs a product call — push everything consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things the maintainer should know, non-trivial
leftovers (with why each was left over), and possible follow-ups into the delivery report; fold small, obvious,
unambiguous fixes straight into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

## Done criterion

This goal is done when all 7 draft PRs exist in a linear `jjstack` stack on the step-6 base, collectively satisfying
every acceptance criterion above, every PR has passed its `opus` `high` review gate, PR 7 removes the covered `TODO.md`
entry, and the latest `## Decisions` entry (if any) is satisfied. Step 11's whole-stack spec-compliance review, final
`gemini-4-neon` `high` user-facing text review, cold-read delivery report, and `queue deliver` are the executor's
closing step (`plans/.agents/executing.md`, "Executing one plan", step 11).

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed in `### Must change` below that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- **Root (`INTERNALS.md`, `CONTRACT/global.md`):**
  - `R-QDBET`, `R-5HAG9`: Rust/tokio workspace only; no non-Rust runtime code in the desktop app.
  - `R-48XTJ`: Exhaustive per-harness dispatch in `agent_kind/mod.rs`'s mapped homes only (including the PRs 1–6
    unoffered gate for `CodexDirect`, `guarded_reviewer`, and workspace trust); zero `kind == X`, `matches!`, or `_`
    arms in shared code.
  - `R-K9N6P`: Use only documented third-party `codex app-server` interfaces and published schemas; keep
    `experimentalApi: false` on default Guarded; leave unverified capabilities unavailable (including human review if PR
    1 fails verification, unsupported forms, and unverified audio); recheck the guide's **Auth endpoints** restrictions
    before shipping.
  - `R-Y8JWQ`: Clean wire shapes first; bump `PROTOCOL_VERSION` on incompatible or load-bearing changes.
  - `R-S6GA7`, `R-CWTPV`, `R-PKF9T`, `R-6DMQT`, `R-KT45S`: Server-owned async work; owning helm holds policy, catalogs
    (never replaced by remote `model/list`), and active-goal consent; remote supervisor/Codex payloads gain no
    cross-host authority.
  - `R-R73TB`, `R-JF35D`, `R-YNDD0`, `R-AC1JV`, `R-WT484`, `R-8YPZK`, `R-973H7`, `R-7NVTN`, `R-F64VS`, `R-4DGJ9`:
    Structured JSON-RPC error mapping only; update `--agent` docs/specs with exposure; `tracing` to stderr only; keep
    setup output off protocol stdout; no GPL code; no new start-up sweep or cross-process lock file.
  - `R-RCF9H`: Never store, ship, refresh, or forward vendor OAuth or consumer subscription credentials; set
    `capabilities.explicitGatewayOauth: true`, require `account/gatewayOAuth/read`, and never call login RPCs.
  - `R-B9WN9`, `R-BN9KY`, `R-0T985`, `R-569FE`, `R-X654M`, `R-7RVP9`, `R-9TEP1`, `R-VVQ91`, `R-0GZCQ`, `R-EF0DR`,
    `R-039HR`, `R-KJ5VF`, `R-GQKEJ`, `R-3EAYV`, `R-DCCV6`, `R-2N1JJ`, `R-CZJE4`, `R-S4PS3`: Terminal `codex` unchanged;
    escape all host/agent text via `HostText`; keep tokens/config out of traces, transcripts, and checkpoints; no new
    Farhelm outbound connections; actionable up-front refusals; VCS neutrality and host fault isolation.
- **Wire, launches, and hosts (`crates/farhelm-proto/**`, `crates/agent-host/**`, `crates/terminal-host/**`):**
  - `R-5MTN3`, `R-AF6SM`, `R-KMQPJ`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-5ED51`, `R-1RGP7`, `R-399SH`, `R-5T2HF`,
    `R-0QZ1T`, `R-8F034`, `R-AM8G7`: Shared wire types in `farhelm-proto`; bump `PROTOCOL_VERSION` on every PR landing
    incompatible/load-bearing wire changes atop a shipped version; terminal Codex protocol 106 profile contract intact.
  - `R-89FMC`, `R-Q543M`, `R-CWSC0`, `R-JQWJZ`, `R-1JE66`, `R-NQHRB`, `R-D11RG`, `R-4W7XQ`, `R-MH24P`, `R-Q190K`,
    `R-MWNX1`, `R-05AM3`, `R-2NW45`, `R-KXF2K`, `R-AZKKN`, `R-53JY9`, `R-Q9RWS`, `R-M72RW`, `R-0MJYJ`, `R-HX6HR`,
    `R-7K330`: `CodexDirect` is `SessionLaunch::Agent` (`resume: None`, no placeholders, no Custom flags, not declarable
    on Command tab); existing `codex` launches stay terminal; pre-existing custom agent `"codex-direct"` stays
    loadable/editable.
  - `R-119V8`, `R-W3HK1`, `R-Q6JN1`, `R-QEZRK`, `R-BXCXR`: Fieldless `new_conversation`; `'t'`-tagged JSON; recordings
    never sent to agent; app `prompt_id` never sent to Codex (mint a separate supervisor `clientUserMessageId` mapped
    back to `prompt_id`); round-trip tests for every new variant.
  - `R-59V36`, `R-17MA0`, `R-YYTPX`, `R-RQCY2`, `R-D243J`, `R-NK265`, `R-6QE7B`, `R-RTG00`, `R-X423Y`, `R-HJEGZ`,
    `R-D8EV6`: New UI-channel routes use `ApiPath`; `ConfigBundleManifest` layout unchanged; `AgentKind::CodexDirect`
    uses `StreamKind::DirectAgent` while shell tabs keep `grid`.
  - `R-FNSZQ`, `R-7ZG3F`, `R-2EFTN`, `R-44FSA`, `R-D5JYH` (`crates/agent-host/CONTRACT.md`) and `R-EPFWC`–`R-AY60M` +
    `crates/terminal-host/SPEC.md`: `agent-host` and `terminal-host` binary/wire/journal contracts untouched; stay
    within 16 MiB checkpoint and 4 MiB stdout line bounds.
- **Helm, supervisor, CLI, and GUI:**
  - `R-NZB2S`, `R-P9FQE`, `R-GYDYA`, `R-6HYAQ`, `R-8C1PK`, `R-HB607`, `R-YHNGN`, `R-MDN9D`, `R-0BF8P`, `R-2MM5W`,
    `R-Y95TV`, `R-V03Z5`, `R-WF3TF`, `R-NRZ7M`, `R-128QJ`, `R-SCFE9`, `R-791W0`, `R-0Z7AZ`, `R-4DZA6`, `R-X79PX`,
    `R-QFDQ8`, `R-W8FW7`, `R-MT5QX`, `R-N7W3Q`, `R-89YGK`, `R-P3M2C`, `R-53E06`, `R-Q83K2`, `R-6FCWV`, `R-PQX7A`,
    `R-TQM8X`, `R-HGDWZ`, `R-623VR`, `R-QCJFR`, `R-VZZNA`, `R-T9M0P`, `R-JC44E`, `R-TPNGF`, `R-YFS7C`, `R-B2QVC`,
    `R-QT4W7`, `R-VZT7S`, `R-3F6RH`: Pure launch compilation; YOLO re-composition guards; tag-only direct-stream
    inspection and 1 MiB / 64 KiB frame bounds; `helm.db` `session_cache` backward decode; shared REST/relay handlers.
  - `R-AE47K`, `R-HADPJ`, `R-FTVTY`, `R-893NT`, `R-HQJ57`, `R-SQ6T4`, `R-E956A`, `R-PDDWJ`, `R-R68CG`, `R-SC37A`,
    `R-ZBTJ4`, `R-XA5BZ`: Earlier formats and ACP golden fixtures stay immutable (mapping legacy
    `mid_turn_prompts: true` to `MidTurnBehavior::Split` and synthesizing legacy item keys/revisions for unkeyed
    earlier-format replies/thoughts while seeding ACP's counter past them); live terminal `Codex` `codex:` locators
    checked for live-owner conflict; `agent_host` handover/reclaim invariants preserved.
  - `R-GB343`, `R-MQKCY`, `R-0STE1`, `R-Q52B9`, `R-RRTQ6`, `R-VVYHG`, `R-0HQSX`, `R-98DHP`, `R-QTED7`, `R-N4N6K`,
    `R-6PJ1J`, `R-NDFEJ`, `R-YA7TT`, `R-B42JS`, `R-1QBY8`, `R-T8V44`, `R-5N5HH`, `R-QXVGM`, `R-PGWZB`, `R-PRYFD`,
    `R-3N6VC`, `R-A24HN`, `R-80P3Q`, `R-6VHWT`, `R-2P4J5`, `R-MC1DX`, `R-GY219`, `R-5TEBF`, `R-8XZ82`, `R-07RYQ`,
    `R-GTD84`, `R-67S0N`, `R-MVNCQ`, `R-CZFGC`, `R-48NJ4`, `R-XJGTX`, `R-99F5K`, `R-TSY1J`, `R-G7VND`, `R-ZW3YM`,
    `R-46TP5`, `R-CTR2H`, `R-RDWSH`, `R-XF9CS`, `R-2YBBH`, `R-19H3A`, `R-EFS5P`, `R-FHFW5`, `R-QK6P5`, `R-VXX1F`,
    `R-B6ZV0`, `R-2JEE1`, `R-CYFE7`, `R-2ZREY`, `R-DRQ71`, `R-DT3YT`, `R-XK5ZE`, `R-GFBK1`, `R-W7W3F`, `R-B9RH8`,
    `R-XCBG6`, `R-4VRJV`, `R-CA3FM`, `R-08Z5Q`, `R-5939G`, `R-GJ2XP`, `R-397JH`, `R-2ZPSB`, `R-VKBN0`, `R-NTGC2`,
    `R-J8PDG`, `R-NW1CY`, `R-0M53W`, `R-ZZXEG`, `R-C3KTG`, `R-07KG1`, `R-8F135`, `R-M6VSZ`, `R-WKWRY`, `R-4K6V3`,
    `R-8MRC4`, `R-G645K`, `R-SAMRN`, `R-RQX27`, `R-6A4K7`, `R-HSMRA`, `R-GTBE3`, `R-FCWQN`, `R-6TMK4`, `R-V608W`: Shared
    pane invariants, uploads, dictation races, experimental marking, `prompt` modal discipline, CLI manual sync, and
    crate layering.

### Must change

#### Confirmed with maintainer

- **`R-83YSA`, `R-ZED3J`, `R-C8CGS` (`CONTRACT/harness-codex.md`), `R-3WWNF`, `R-WCNA4`, `R-DAWVX`, `R-ZASES`, `R-AB9VF`
  (`CONTRACT/launch-agent-options.md`), `R-FEC0R` (`CONTRACT/launcher-flow.md`), `R-P8B0C`, `R-F6ZGS`
  (`crates/farhelm-helm/src/launches/CONTRACT.md`), `R-X4VC4` (`crates/farhelm-helm/src/launches/INTERNALS.md`),
  `R-HMFAM` (`CONTRACT/agent-cli-approvals.md`), `R-0HJQN`, `R-CDEEH` (`crates/farhelm-proto/src/launch/CONTRACT.md`),
  `R-8WHZV` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`)** _(PR 1; `R-83YSA` and `R-C8CGS` UI disclosure in
  PR 7)_:
  - **Current:** `Settings → Agents → Codex`'s off-by-default trust switch governs terminal Codex via per-session
    profile files; own-sandbox auto-trust and canonical-directory pinning omit Codex (Farhelm).
  - **Planned:** `Settings → Agents → Codex`'s off-by-default folder-trust switch (`codex_trust`) governs both terminal
    Codex and Codex (Farhelm) on hosts that follow Settings (linking to it from Codex (Farhelm)'s Settings page and
    naming both in the disclosure); terminal Codex uses its temporary per-session profile while Codex (Farhelm) passes
    per-launch `-c` overrides without writing to `$CODEX_HOME`, leaving `$CODEX_HOME/config.toml` unchanged; Codex
    (Farhelm) auto-trusts in a session's own disposable sandbox or container and pins the canonical target-host
    directory under automatic workspace trust (`R-FEC0R`); `R-AB9VF` stays terminal-Codex-only.
- **`R-W0R12`, `R-2DFP2` (`CONTRACT/durability-and-upgrades.md`), `R-A8JR4`
  (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`), `R-MSEN9`, `R-9BG71`, `R-HXPNJ`
  (`CONTRACT/destructive-consent.md`), `R-M77NW`, `R-050NV`, `R-0HEFD`, `R-8TVE4`, `R-KWAT6`, `R-RS4TZ`, `R-PQBQ7`
  (`CONTRACT/agent-cli-approvals.md`), `R-5V5T8`, `R-P5Y0N` (`crates/farhelm-helm/src/approvals/CONTRACT.md`), `R-Q6W9B`
  (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), `R-4B1FS`, `R-CH7N8` (`CONTRACT/session-list.md`), `R-M429Y`
  (`crates/farhelm-proto/CONTRACT.md`), `R-K9R36` (`crates/farhelm/src/agent/CONTRACT.md`)** _(PR 6)_:
  - **Current:** Interrupted-card Restart runs on one click (`R-W0R12`, `R-2DFP2`, `R-A8JR4`);
    `Skip session confirmations` skips Restart prompts; standing host/same-host agent grants waive `create`/`restart`
    cards except listed direct-Allow actions (`R-8TVE4` names only `R-H87KX`); Bulk Restart/Replace runs with no
    question (`R-4B1FS`, `R-CH7N8`, `R-M429Y`).
  - **Planned:** Active-goal or unknown-goal-state Codex (Farhelm) resume/Restart requires explicit consent bound to
    `(host, thread, goal state, current launch)` and rechecked on the supervisor before stopping or resuming; never
    skipped by _Skip session confirmations_ (`R-HXPNJ`); Interrupted card prompts with focus on Cancel (`R-W0R12`,
    `R-2DFP2`, `R-A8JR4`, `R-4PAGG`); agent-initiated Restart or named Create requires direct Allow (never waived by
    `R-M77NW`/`R-050NV`/`R-8TVE4`, no Always allow `R-KWAT6`, own-host eligibility masked `R-5V5T8`/`R-P5Y0N`, reflected
    in `R-K9R36`) on a fail-closed card kind refused by older UIs (`R-Q6W9B`); Bulk Restart/Replace skips active-goal /
    unknown-goal rows with a row line pointing to single-row Restart and fails closed on the supervisor (`R-4B1FS`,
    `R-CH7N8`, `R-M429Y`).
- **`R-ZHVGQ`, `R-2AHS7` (`CONTRACT/sessions-restart.md`), `R-9BG71` (`CONTRACT/destructive-consent.md`), `R-6S5D7`,
  `R-V600X` (`CONTRACT/sessions-lifecycle.md`), `R-CRBR1` (`CONTRACT/agent-cli-core.md`), `R-K9R36`
  (`crates/farhelm/src/agent/CONTRACT.md`), `R-12H9H` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), `R-BB0YW`
  (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`)** _(PR 5; `R-BB0YW` also updated in PR 6 for
  active-goal recheck)_:
  - **Current:** Restart, Restart with (`R-V600X` `"Stop and restart"` label), and
    `farhelm agent restart --stop-if-running` (`R-CRBR1`, `R-K9R36`) ask only when agent status reads working; Waiting
    and unknown agents restart unasked.
  - **Planned:** Restart, Restart with, and `farhelm agent restart --stop-if-running` also ask for confirmation when a
    directly integrated agent reads `Waiting` while confirmed ongoing background work (running subagents or commands
    outliving a turn) continues, with the supervisor rechecking both before stopping; an idle, waiting-only, or unknown
    live agent stays stopped unasked on Restart (billed idle auto-suspend still blocks conservatively on unknown
    post-gap state).
- **`R-3CZP5` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-ANTM3`
  (`CONTRACT/launch-agent-options.md`), `R-BT402` (`CONTRACT/agent-cli-approvals.md`)** _(PR 2, PR 6, PR 7)_:
  - **Current:** `R-3CZP5` covers ACP unrestricted mode latch and Guarded start/clear failures; `R-ANTM3` has no Codex
    (Farhelm) entry; `R-BT402` has no Guarded reviewer chip.
  - **Planned:** Extend `R-3CZP5` to validate Codex's effective `approvalPolicy`, `approvalsReviewer`, and full
    `sandbox` on start/resume/`/clear` and `thread/settings/updated`, failing closed on unverifiable
    external/legacy/named-profile sandboxes or mid-session widening (latching YOLO, withholding prompts/grants, sending
    `turn/interrupt` if active, failing the run visibly with containment caveat) with no silent reviewer fallback.
    Extend `R-ANTM3` with Codex (Farhelm) Guarded (default `auto_review` on `experimentalApi: false`, gated optional
    `user` human review under verified `experimentalApi: true` in launcher, Restart with, and approval cards only,
    updating `R-BT402` if enabled; `R-BCYZQ` unchanged; CLI/templates/permission memory deferred; guarded alternatives
    use `auto_review`).
- **`R-ANJE2`, `R-035YF`, `R-WZ1M0`, `R-ZWYMS` (`CONTRACT/agent-integration.md`)** _(PR 2)_:
  - **Current:** Directly integrated agents receive instructions in their system prompt with nothing on disk; toggles
    apply on Restart too and are never stored with a session.
  - **Planned:** Add a Codex (Farhelm) exception: delivered via Codex's stable `developerInstructions` parameter on
    `thread/start`, `/clear`, and `thread/resume` by reading `config/read({ cwd }).developer_instructions` and appending
    Farhelm's block (omitting `developerInstructions` rather than clobbering if the read cannot establish the existing
    value, and never replacing `baseInstructions`, `AGENTS.md`, or user/project developer instructions), so Codex itself
    re-injects it on every compaction. Codex persists its developer-instruction message in the thread's rollout on disk
    until a later compaction replaces it; toggling instructions or Blocked-agents on Restart updates what future
    compactions re-inject (dropping Farhelm's block when turned off) without retroactively erasing pre-compaction
    rollout history or rewriting the resumed thread before compaction; fresh child agents with their own developer
    instructions are not guaranteed to inherit it.
- **`R-3XDE5`, `R-S249S` (`CONTRACT/sessions-restart.md`), `R-F9K19`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), `R-K32D7`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`)** _(PR 2, PR 6)_:
  - **Current:** Restart is offered whenever a conversation is captured; direct commit never erases a prior capture.
  - **Planned:** A newly opened or `/clear`ed Codex (Farhelm) root immediately clears/replaces any prior stored capture
    as unconfirmed (`Restart` unavailable) before exposing the switch, and promotes to resumable once the first user
    turn is accepted/completed (or verified by a cold metadata read), accepting the upstream gap that Codex exposes no
    explicit persistence-flush guarantee so a later Restart can still fail visibly without ever falling back to a fresh
    conversation or reverting to a pre-clear ID.
- **`R-YC4WY`, `R-ATSYP`, `R-N40W8`, `R-QHC43` (`CONTRACT/direct-agents.md`), `R-Y35VV` (`CONTRACT/keyboard-focus.md`),
  `R-27FD6` (`CONTRACT/voice-dictation.md`), `R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`),
  `R-DBDAA`, `R-K1HWE`, `R-2TX7X` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-E7RV8`
  (`CONTRACT/notifications-alerts.md`)** _(PR 5; `R-E7RV8` also adds `Codex (Farhelm)` in PR 7)_:
  - **Current:** All forms are blocking, always offer Decline/Cancel, pair choice+text as both answers, and never grant
    consent; every waiting permission or form holds/blocks input, slash commands, single-key shortcuts, and voice
    auto-send; `R-E7RV8` omits `Codex (Farhelm)`.
  - **Planned:** Scope blocking behavior, Waiting alerts, and input/slash/voice blocks to blocking forms (keeping
    nonblocking forms out of Waiting and input/voice blocks); allow per-request omission of Decline/Cancel on Codex
    forms; support exclusive `isOther` custom text alongside Antigravity's paired choice+text; allow root
    steering/Queue/starts while only a linked child permission waits; enforce consequential-choice safeguards (no
    single-key acceptance, explicit selection + Submit with full scope visible) on ambiguous-origin / connector-consent
    forms; add `Codex (Farhelm)` to `R-E7RV8`'s Waiting-capable list in PR 7.

#### Texts for the message handling revised on 2026-12-24

They follow from Decision 11 and from the rules as `keep-typed-messages` leaves them. Read those first and fit these in.

- **R-ACCKR** (PR 3): "A prompt that the agent's protocol rejects was not delivered, though it was written. One bound to
  a turn that ends before it was sent was not delivered either. Both are refused by their ID while the run goes on, and
  are listed as undelivered only when the attachment that sent them has ended."
- **R-A70GF** (PR 3): "A prompt sent into a running turn is kept until its row appears, it is refused or it is listed as
  undelivered."
- **R-HCKBW** (PR 3): the turn that a stop aimed at a prompt cancels is "the turn it started or was taken into".
- **R-S4ME6** (PR 3): "For an agent that steers, a prompt during a turn joins the open turn, which goes on. If the agent
  refuses it, it comes back and starts no turn."
- **R-ATSYP** (PR 3): "sent in order once the agent is ready or the turn ends" gains "except a message for the running
  turn, which comes back when that turn ends first". Escape on an accepted steer stops the turn it joined, here and in
  **R-DBDAA**.
- **R-BWGME** and **R-QHC43** (PR 6): "Background work of the old conversation does not refuse `/clear`. The new
  conversation opens with a warning that names what goes on running and says that Restart ends it, or Stop where Restart
  isn't offered."
- **R-ZE9PQ** (PR 5): "Held prompts never give way. The prompts' record and list travel beside the snapshot (R-ACCKR)."

#### Follows directly from settled behavior

- **Codex (Farhelm) product rules (`CONTRACT/harness-codex.md`, PRs 1–6):**
  - **Current:** No Codex (Farhelm) section; `R-RA9ED`, `R-T7RS3`, `R-V0VJX`, `R-MV6RX`, `R-PBPAY`, `R-QRTWV` speak of
    Codex generally.
  - **Planned:** Scope existing profile/probe/endpoint/hook/screen rules to terminal Codex (with `R-RA9ED` covering
    both) and add a `Codex (Farhelm)` subsection mirroring `CONTRACT/harness-antigravity.md` (launch/models/endpoint
    refusal, host sign-in + gateway handshake, permissions, steering/Queue/next-turn controls, decisions/refusals/linked
    children, captured-roots/goal-consent/`/clear`).
- **API endpoint refusal (`CONTRACT/tensorlake-hosts.md` `R-BZABV`; `CONTRACT/environments-credentials.md` `R-MQEMM`,
  `R-4GJDX`, `R-WTKZZ`; `crates/farhelm-supervisor/src/launch/CONTRACT.md` `R-ZVWEX`, PR 1):**
  - **Current:** Codex API endpoints apply to Codex launches generally.
  - **Planned:** Scope Codex API endpoint injection to terminal Codex; refuse `Codex (Farhelm)` at both helm admission
    and supervisor start/Restart whenever a Farhelm Codex API endpoint is configured and never inject
    `FARHELM_CODEX_ENDPOINT_TOKEN` into `codex-direct`.
- **Waiting + background work on auto-suspend, status, and cache (`CONTRACT/environments-sandbox-sessions.md` `R-AM9XZ`,
  `R-0AT2H`, `R-N0VYH`; `CONTRACT/tensorlake-hosts.md` `R-0QQ0X`; `CONTRACT/session-status-row.md` `R-NDD3T`, `R-2FVZK`;
  `crates/farhelm-helm/src/environment/CONTRACT.md` `R-4EN7D`;
  `crates/farhelm-helm/src/session_list/{CONTRACT,INTERNALS}.md` `R-PR742`, `R-DGZFS`; `CONTRACT/agent-integration.md`
  `R-4MQ7F`, `R-4ANQM`, PR 5):**
  - **Current:** Only `Running` and `Unknown` block auto-suspend and trigger Suspend warnings; session cache replaces
    the whole row except status on provisional `unknown` replies; root-idle background work has no Running readout.
  - **Planned:** Include `SessionInfo::has_background_work` (confirmed ongoing background work on a direct session, even
    while `Waiting`, plus conservative blocking on post-gap unknown state) in idle auto-suspend, manual Suspend,
    Stop-and-suspend target exemptions, root-idle Running status readout (`R-NDD3T`, `R-2FVZK`), and provisional
    `unknown` cache preservation (`R-PR742`, `R-DGZFS`).
- **Direct-agent wire & launch proto (`crates/farhelm-proto/CONTRACT.md`; `crates/farhelm-proto/src/launch/CONTRACT.md`
  `R-50PZM`, `R-TZYXB`, new `guarded_reviewer` rule; `crates/farhelm-proto/src/direct_agent/CONTRACT.md` `R-5B6V2`,
  `R-MG4R6`, `R-6A50T`, `R-77XBE`, `R-7KWMV`, `R-BGGMT`, `R-MQ6EB`, PRs 1, 3–6):**
  - **Current:** Boolean `mid_turn_prompts`; sent `UserPrompt` always immediately followed by `TurnStarted` with no
    per-send target check (`R-6A50T`); `R-5B6V2` covers tool-call IDs only; unkeyed replies/thoughts; `ToolBody::Diff`
    only; shape-only attachment passthrough; Antigravity-only detail examples; no `guarded_reviewer`,
    `has_background_work`, or `InspectResumeGoal` rules.
  - **Planned:** Add `guarded_reviewer`, `SessionInfo.has_background_work`, and `InspectResumeGoal` / goal-consent
    precondition rules; extend `R-5B6V2` to uniformly keyed replies (`AssistantTextDelta`) and thoughts (`ThoughtDelta`)
    with supervisor-minted local keys and monotonic content revisions; update `R-6A50T` for steered `UserPrompt` inside
    an active turn without `TurnStarted`, unsolicited `TurnStarted` without `UserPrompt`, the observed turn on a
    steering `SendPrompt`, and live-only subagent updates in snapshots (and refused in transcripts); update `R-MG4R6`,
    `R-77XBE`, `R-7KWMV` for `MidTurnBehavior`, `PromptIntent::Queue`, subagents, and nonblocking/`isOther` questions;
    extend `R-BGGMT` with typed unified-patch file changes; update `R-MQ6EB` for Codex supervisor-side session-upload
    provenance checks; include Codex (Farhelm) in `R-50PZM`/`R-TZYXB`.
- **Helm & supervisor launch, capture, store, status, and core modules
  (`crates/farhelm-helm/src/launches/{CONTRACT,INTERNALS}.md` `R-DHX8N`, `R-HZQNR`, `R-XAPXM`, `R-Q3STY`, `R-B6R2W`,
  `R-5JQT6`, `R-T25SQ`, new `R-TW6AZ` sibling; `crates/farhelm-helm/src/sessions/CONTRACT.md` new bounded
  `InspectResumeGoal` rule; `crates/farhelm-helm/src/approvals/CONTRACT.md` `R-QK3AE`;
  `crates/farhelm-supervisor/src/agent_kind/{CONTRACT,INTERNALS}.md` `R-V7NRR`, `R-ZW5KV`, `R-46AQ9`, `R-FMHBT`,
  `R-B4ZCE`, `R-3E2NR`, `R-Z5CJW`, `R-YD5T9`; `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`
  `R-N0Z5E`, `R-AE47K`, `R-PS4ZX`, `R-650Q4`, `R-2G0T3`, `R-A6JEC`, `R-GB1W8`, `R-FW5K0`, `R-BWGME`, `R-ZE9PQ`,
  `R-HCKBW`, `R-D4659`, `R-S4ME6`, `R-ACCKR`, `R-CR9TC`, `R-05KGH`, `R-BQ832`;
  `crates/farhelm-supervisor/src/service/capture/{CONTRACT,INTERNALS}.md` `R-32V9K`, `R-6K6BY`, `R-X4A5H`, `R-36P1Z`,
  `R-E8CAF`, and `R-ABQ1B` if capture mirror stores `ActiveUnconfirmed`;
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-RG0ME`, `R-FKKYZ`, `R-K2W85`, new supervisor-side
  `InspectResumeGoal` & cold-metadata probe rule, plus `R-7PZ55` if reading launch program word;
  `crates/farhelm-supervisor/src/service/status/CONTRACT.md` `R-FFRWB`, `R-30RW7`, new runtime-derived
  `has_background_work` & `SessionsChanged` rule; `crates/farhelm-supervisor/src/store/CONTRACT.md` `R-ZRWZT` and new
  durable capture confirmation & pre-publish `/clear` withdrawal rule, PRs 1–7):**
  - **Current:** Describe terminal Codex or ACP-only direct-agent mechanics.
  - **Planned:** Scope terminal-Codex rules (including `R-Q3STY`, `R-B4ZCE`) to `AgentKind::Codex`; extend
    `with_workspace_trust` (`R-B6R2W`) for direct launches; document Codex (Farhelm) compilation, driver lifecycle,
    checkpointing in the new format (with key synthesis for earlier ones), `MidTurnBehavior`/Queue/next-turn settings
    (`R-ZRWZT` confirmed-only persistence), `R-ZE9PQ` shedding order, `InspectResumeGoal` & cold-metadata `GroupChild`
    probe bounds, runtime-derived `has_background_work`, captured-root live-owner/cwd/goal rechecks, and atomic
    `/clear`.
- **Direct pane, CLI, session creation/restart/view, focus, and notices (`CONTRACT/direct-agents.md` intro, `R-X7A0R`,
  `R-ATSYP`, `R-QHC43`, `R-P2FZ3`, `R-3WY57`, `R-PW8TS`, `R-Z6HX9`, `R-TVR0D`, new moderation-display withholding rule;
  `CONTRACT/launch-agent-options.md` `R-GGZXH`; `CONTRACT/agent-cli-launch.md` `R-26DT9`, `R-HQ0R3`, `R-CYK8Y`;
  `CONTRACT/agent-cli-core.md` `R-B9YFG`; `CONTRACT/agent-integration.md` `R-VPWKV`, `R-0QJFB`, `R-V10HW`;
  `CONTRACT/session-creation.md` `R-QD59H`, `R-EKYNT`, `R-Q5K2X`; `CONTRACT/sessions-restart.md` `R-75ND8`, `R-TK73X`,
  `R-4JAN2`, `R-K9YVJ`, `R-BPTZ2`; `CONTRACT/sessions-lifecycle.md` `R-0B625`; `CONTRACT/session-view.md` `R-1DHJ0`;
  `CONTRACT/session-status-row.md` `R-X68AF`, `R-PE5YE`, `R-X3YRS`, `R-CYAAA`; `CONTRACT/settings-and-preferences.md`
  `R-AP3N5`; `CONTRACT/keyboard-focus.md` `R-YNKQ8`, `R-4PAGG`; `CONTRACT/notifications-notices.md` `R-H13YT`;
  `crates/farhelm/src/agent/CONTRACT.md` `R-7XYR0`, `R-RH61W`, `R-K9R36`;
  `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` `R-A70GF`, `R-P8XKC`, `R-F20D9`, `R-DBDAA`,
  `R-51AQN`, `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`, `R-NZ6AQ`, `R-NFHM0`, `R-7Q1B1`;
  `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md` `R-AVXBQ`, PRs 1–7):**
  - **Current:** Omit `Codex (Farhelm)` / `codex-direct`, steering/Queue/next-turn `/model`&`/effort`, uniformly keyed
    replacement & moderation withholding, pinned subagent rows, root-idle background-work activity line, captured-roots
    `Restart with` wording, and Cancel-focused active-goal confirmation.
  - **Planned:** Update every listed rule in the PR that introduces its behavior.
- **Manifest updates (`website/CONTRACT.md` `codex.md` add `"direct-agents"` and `settings.md`, `work-in-a-session.mdx`,
  `session-list.mdx`, `stop-restart-resume.mdx` add `"harness-codex"`; `crates/farhelm-proto/CONTRACT.md` add
  `"harness-codex"`; `crates/farhelm-proto/src/gui_api/CONTRACT.md` add `"sessions-restart"`, `"direct-agents"`;
  `crates/farhelm-helm/src/sessions/CONTRACT.md` add `"harness-codex"`;
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md` add `"harness-codex"` in PR 1 and `"direct-agents"` in PR 6;
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` add `"harness-codex"` and `implements_rules = ["R-AM9XZ"]`;
  `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` add `"direct-agents"`;
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` add `"harness-codex"`;
  `crates/gui/farhelm-gui/src/launcher/CONTRACT.md` add `"harness-codex"`;
  `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` add `"harness-codex"`, PRs 1–7):**
  - **Current:** Do not yet route the new Codex (Farhelm) boundaries.
  - **Planned:** Add each listed manifest entry in the PR that introduces that boundary so `scripts/spec-for` routes it
    automatically.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** Yes — opened `crates/farhelm-proto/CONTRACT.md`, `src/launch/CONTRACT.md`,
  `src/direct_agent/CONTRACT.md`, `src/grid/CONTRACT.md`, `src/gui_api/CONTRACT.md`, `crates/SHARED/agent-relay.md`,
  `crates/SHARED/agent-credentials.md`, `CONTRACT/durability-and-upgrades.md`.
- **`R-6D400` (terminal and agent host wire):** Yes (checkpoint format only; host wire unchanged) — opened
  `crates/agent-host/CONTRACT.md`, `crates/terminal-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`,
  `SHARED/running-sessions.md`, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- **`R-RDJKN` (release site and web):** No.
- **`R-ZM4W8` (persisted state):** Yes — opened `CONTRACT/durability-and-upgrades.md`,
  `crates/farhelm-supervisor/src/store/CONTRACT.md`, `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`,
  `crates/farhelm-helm/src/store/INTERNALS.md`, `crates/farhelm-helm/src/session_list/INTERNALS.md` (no `helm.db`
  migration needed because `codex_trust` is shared; `session_cache` decodes missing `has_background_work` as `false`).
- **`R-QMPWJ` (running sessions):** Yes — opened `CONTRACT/durability-and-upgrades.md`, `CONTRACT/sessions-restart.md`,
  `CONTRACT/harness-codex.md`, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`,
  `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`.
- **`R-C5698` (installer and updater layout):** No.
- **Older/newer wire, protocol version, persisted row/file format, defaults, snapshot fixtures:** Yes —
  `PROTOCOL_VERSION` bumps (`R-GHG95`/`R-62WE3`/`R-BHMV9`), a new frozen format with golden fixtures keeping earlier
  ones readable (`R-AE47K`/`R-FTVTY`), omitted default `LaunchSelection.guarded_reviewer`, default-false
  `SessionInfo.has_background_work`, and `supervisor.db` capture confirmation state.
- **Surviving restarts or updates:** Yes — `agent-host` adoption without re-initializing, pending requests, write-ahead
  input reconciliation, atomic `/clear`, and pre-publish capture withdrawal across supervisor restart/reboot.
- **Installer/updater/Mac bundle/release site:** No.
- **CLI surface agents are taught or terminal visibility:** Yes — opened `CONTRACT/agent-cli-launch.md`,
  `CONTRACT/agent-cli-approvals.md`, `CONTRACT/agent-integration.md`, `crates/farhelm/src/agent/CONTRACT.md`.
- **Outbound connections, credential flows, trust decisions, destructive actions:** Yes — opened `CONTRACT/security.md`,
  `CONTRACT/destructive-consent.md`, `CONTRACT/environments-credentials.md`, `CONTRACT/harness-codex.md`,
  `CONTRACT/launch-agent-options.md`, `CONTRACT/agent-cli-approvals.md` (no new Farhelm outbound connections or OAuth
  storage; gateway OAuth guard; shared `codex_trust` via `-c`; active-goal resume consent; Waiting+background-work
  protection).
- **Per-harness or per-provider branches outside mapped homes:** No — strictly exhaustive dispatch per
  `crates/farhelm-supervisor/src/agent_kind/mod.rs` (`R-48XTJ`).

## Release note

No release note needed.

## Decisions

### 2026-12-27: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-26 (claim 880e54).
>
> ### Can Codex (Farhelm) use the host's existing ChatGPT sign-in?
>
> The plan promises that someone already signed in to terminal Codex can start a chat in Farhelm without signing in
> again. Codex would handle its own credentials on the destination host. Farhelm would never read or copy them.
>
> The [app-server guide](https://learn.chatgpt.com/docs/app-server#auth-endpoints) says existing local or open-source
> apps using app-server authentication can continue. Farhelm currently asks the server only where Codex keeps its files.
> It has never used that connection to run an authenticated chat.
> [OpenAI Support](https://community.openai.com/t/independent-native-oauth-public-client-registration-request-for-agent/1389585/5)
> warns new clients against reusing CLI credentials. That answer concerns a different app. I found no clear statement
> covering a new client that leaves the host's sign-in entirely inside Codex. A working test alone cannot settle this
> under our documented-interface rule (R-K9N6P).
>
> I recommend keeping terminal Codex unchanged and holding the direct integration until OpenAI confirms that use for
> local and remote hosts. If applicable provider guidance already exists, record it so execution can resume. Otherwise,
> should we wait for clarification or replan around
> [separate authorization for Farhelm](https://developers.openai.com/siwc/token-sharing-open-source/codex-app-server)?
> That would require another sign-in and a new decision about credential handling on remote hosts. The current plan
> excludes both, and Farhelm must not ship subscription credentials to hosts (R-RCF9H).

The maintainer's answer:

The maintainer answered this directly on 2026-12-27: go ahead as planned.

Codex (Farhelm) uses the ChatGPT sign-in that Codex already has on the host, through the Codex app server. Codex keeps
handling its own credentials. Farhelm never reads, copies, stores or forwards them. Nobody signs in a second time, and
the plan's scope doesn't change.

The maintainer was told what remains unclear and accepted it. OpenAI's app-server guide says that people who have built
a local or open-source app on this sign-in can continue using it. It recommends Sign in with ChatGPT and rules out
commercial or hosted services. It doesn't say whether a new local app is covered. OpenAI could mean only apps that
already exist, or tighten this later.

This settles the plan's check of the guide's restrictions on sign-in, and the question whether the documented-interface
rule (R-K9N6P) allows this use of the host's sign-in. Don't block on either again unless OpenAI's guide changes to
forbid it. The rule still applies in full to everything else the plan uses. The rule against shipping subscription
credentials to hosts (R-RCF9H) is unchanged.

Waiting for OpenAI to confirm, and replanning around a separate sign-in for Farhelm, were the alternatives. The
maintainer chose neither.

### 2026-12-27: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-27 (claim e51110).
>
> ### Should Codex (Farhelm) ignore saved folder trust when the trust switch is off?
>
> Starting a Codex (Farhelm) chat in a folder Codex has never trusted would permanently trust it, even with Settings →
> Agents → Codex folder trust off. Later Codex sessions could then load the project's own settings without the user
> having agreed to trust it.
>
> The plan shares the switch with terminal Codex and promises to leave Codex's saved settings alone. With the switch
> off, the plan passes no trust override. In isolated homes on Codex 0.177.4, 0.178.0, 0.179.0 and 0.180.0, starting a
> thread that way wrote trust to the user's config file before the first message. A second settings read picked up the
> project's instructions. Explicitly marking the folder untrusted for that launch prevented the write on all four
> versions, but also suppressed project instructions in an already trusted folder.
>
> I recommend making off mean “treat this folder as untrusted for this chat” for Codex (Farhelm) and explaining that
> difference in Settings. Keep terminal Codex, the on setting and automatic trust in disposable environments unchanged.
> The alternative is to refuse Codex (Farhelm) launches with the switch off until Codex supports preserving existing
> trust without granting new trust. That would keep saved choices intact but require turning on automatic trust to use
> the new chat on an ordinary host.
>
> The current launch rule says “omitted trust adds no Codex override” (R-HZQNR). I propose “For terminal Codex, omitted
> trust adds no override. For Codex (Farhelm), omitted trust explicitly marks the folder untrusted for this launch, even
> when Codex already trusts it. Neither choice changes saved folder trust.” The stored choice can still be true or
> omitted (R-Q3STY).

The maintainer's answer:

The maintainer explicitly approved proceeding on 2026-12-27 with Codex (Farhelm) accepting the app server's automatic
folder trust. Keep the planned launch. With the switch off, Farhelm passes no trust override. When starting a thread
with an explicit working directory and write access, Codex itself can save trust for a project with no recorded choice
before the first message. Later Codex sessions can then load that project's settings. Leave explicit saved choices
alone.

This supersedes Decision 1's promise of unchanged saved settings for this case. Farhelm still makes no direct edits to
Codex's settings. Reflect the exception in the affected trust rules and Settings disclosure. Keep terminal Codex, the on
setting and disposable environments as planned. Do not force an untrusted override or refuse the launch.

Include the original block and this decision in the delivery report as a possible follow-up to reconsider. In
particular, starting the app server in the project and omitting the thread's working directory preserved the directory
and saved trust choices in an isolated Codex 0.180.0 test. Revisit whether that works across supported versions and
launch paths. This follow-up does not gate delivery.
