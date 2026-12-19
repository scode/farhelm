# Persist Antigravity `/model` and `/effort` across Restart

## Goal

Persist a directly integrated (Antigravity ACP) session's accepted mid-session `/model` and `/effort` choices in
`supervisor.db` (strictly separate from `sessions.session_launch`) so plain **Restart** — from the UI, bulk Restart, or
`farhelm agent restart`, including after a host reboot when no live agent-host process remains — restores the session's
chosen model and effort, while **Replace**, **Replace with**, **Clone**, `--inherit-agent`, and global/recent launcher
defaults keep using the original launch settings.

Verbatim TODO entry addressed (remove from `TODO.md` in the last PR):

> **Revisit keeping a `/model` or `/effort` choice only for an Antigravity (ACP) agent's run.** On 2026-12-11 the
> landing monitor answered `acp-slash-commands`'s block on your behalf. The plan adds `/model` and `/effort` to these
> sessions, and no rule said how long a choice lasts. The monitor kept the behavior as built: a choice lasts for the
> agent's run and survives `/clear`, while Restart, and Restart with's defaults, go back to the model and effort the
> session was launched with. The row's hovers, the details bar and the agent mark's full launch command keep naming the
> launch's settings (R-X68AF, R-SEM24), and only the status line shows the live ones. The alternative was carrying the
> last choice across Restart and showing it in the row and details bar, which is likely what a user who switched models
> expects, but needs the session's recorded launch settings to change during a run and is better as its own follow-up
> plan. From plan `acp-slash-commands`.

## Settled decisions (confirmed with maintainer on 2026-12-19)

1. **Core scope (Submission 1):** Plain Restart (including after a host reboot) preserves a session's mid-session
   `/model` and `/effort` choices for that specific session only. Mid-session choices never change global/recent
   launcher defaults, **Replace**, **Replace with**, **Clone**, or `--inherit-agent`, which continue using
   `sessions.session_launch`.
2. **Persistence trigger (Q1 — paired snapshot on explicit `/model` or `/effort`):** Whenever an explicit mid-session
   `/model` (`ConfigCategory::Model`) or `/effort` (`ConfigCategory::Effort`) `SetConfig` completes without being
   superseded (`setting_superseded`), without an RPC error, and without `setting_not_taken`, record the resulting active
   `(model, effort)` choice-ID pair (including `effort: None` when the active model offers no effort option). Never
   record transient startup defaults, `ConfigCategory::Other` changes, superseded replies, RPC errors,
   `setting_not_taken` refusals, `R-2G0T3` lost-output retirements, or uncheckpointed `/clear` state.
3. **`Restart with…` interaction (Q2 — open on launch settings & clear overrides; `R-RXD4A` confirmed):** Keep
   `Restart with…` opening on the session's stored launch settings (`session_launch`) with no wire or GUI changes.
   Submitting `Restart with…` (`restart_with.is_some()`, even when the submitted launch equals `entry.info.launch`)
   clears any persisted `/model` and `/effort` overrides in the generation-opening transaction and restores them only on
   a definitive relaunch failure (`R-C0AHZ`).
4. **Row hovers and details bar (Q3 — keep `"Requested at launch"` unchanged):** Keep `R-SEM24`, `R-X68AF`,
   `SessionInfo`, `PROTOCOL_VERSION`, and `R-MQYER` unchanged. Do not surface persisted overrides in `SessionInfo`, row
   hovers, or the details bar, and emit no `SessionsChanged` hint when persisting or clearing overrides. Live model and
   effort remain in the session's status line under the prompt editor.
5. **Unavailable persisted choice on Restart or `/clear` (Q4 — warn & update saved choice on both):** When a session
   carrying persisted overrides encounters an unavailable or rejected persisted choice (not offered,
   `setting_not_taken`, or RPC error) during plain Restart startup or `/clear` setup, warn in the transcript, leave the
   agent's own setting in place, and — once setup settles normally (not on Guarded failure, lost output, or broken
   stdin) — update the persisted override to what the agent actually kept (including
   `Some({ model: None, effort: None })` if the agent advertises neither, distinct from SQL `NULL` = "no override, fall
   back to `session_launch`") so the warning does not repeat on every subsequent Restart. A normal `/clear` keeps
   settled overrides across `Phase::Clearing` into `Phase::Ready`, and a `/clear` fallback on a session with no
   persisted overrides (`None`) never fabricates one.
6. **Product rule `R-QHC43` (Q5):** Approved exact detail wording in `CONTRACT/direct-agents.md` (recorded verbatim
   under `## Spec compliance`).
7. **Per-PR review gate (Q6):** Fresh-context **Opus 5.5 at high effort** with the general review charter below.
8. **Release note (Q7):** `No release note needed.`

## Implementation outline and requirement sources

Requirements come from three distinct sources: (a) the maintainer's verbatim TODO and 2026-12-19 settled decisions
above, (b) binding repository constraints in `CONTRACT/`, `INTERNALS.md`, and module contracts listed under
`## Spec compliance`, and (c) planner-proposed PR slicing and mechanism reuse below.

Reuse existing mechanisms cleanly rather than building parallel machinery: reuse `LaunchPlan::model` and
`LaunchPlan::effort` with a single `exact_config_overrides: bool` flag (never duplicating model/effort on `LaunchPlan`),
reuse `begin_relaunch_named`'s existing `replacement_launch.is_some()` check by aligning `restart_direct_session` with
terminal `restart_session` (passing `restart_with.as_ref()` instead of adding a new parameter), reuse
`claim_capture_for_report` and `restart_session`'s pre-snapshot commit point alongside `commit_direct_conversation`
(carrying `direct_config_overrides` on `SessionSnapshot` without `RunCells` or refusal-tracking boilerplate), reuse
`carried_choice` for exact-ID matching (`R-A6JEC`), and expose `settled_config_overrides` directly on
`DirectAgentDriver` / `Core` / `DirectAgentHandle` (relying on `serve()`'s existing `state.core` catch-up gate and
leaving `DriverView` and `CoreStatus` untouched). Because Q2 and Q3 stay supervisor-only, `SessionInfo`,
`RestartSession`, `PROTOCOL_VERSION`, helm, and GUI need no changes.

### PR 1: Supervisor schema 43, direct-agent checkpoint v4, and override tracking

Touched areas: `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-supervisor/src/store.rs`,
`crates/farhelm-supervisor/src/direct_agent/checkpoint.rs`, `crates/farhelm-supervisor/src/direct_agent/driver.rs`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `crates/farhelm-supervisor/src/direct_agent/runtime.rs`,
`crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/*`, plus matching contracts, manifests, and
`spec-lore/` history.

- **Supervisor SQLite schema 42 → 43 (`crates/farhelm-proto/src/lib.rs`, `crates/farhelm-supervisor/src/store.rs`):**
  - Bump `SUPERVISOR_SCHEMA_VERSION` from 42 to 43 (`R-XFK4F`/`R-DKVDX` automatically reject older helms against
    schema-43 hosts; `PROTOCOL_VERSION` stays unchanged).
  - Add an atomic, one-way migration adding nullable `direct_config_overrides TEXT` to `sessions` (default `NULL` on
    existing rows; strictly separate from `session_launch` so create fingerprints under `R-MD34X`/`R-W1XCE` and
    `session_launch` immutability under `R-E8RX5` stay intact). Define
    `DirectConfigOverrides { pub model: Option<String>, pub effort: Option<String> }` in `store.rs` (already depended on
    by `direct_agent` and `service/core`), serialized as JSON so SQL `NULL` ("no override, fall back to
    `session_launch`") stays distinct from `Some({ model: None, effort: None })` ("persisted override where agent
    advertises neither").
  - Add generation-fenced `record_direct_config_overrides(session_id, generation, &overrides)`
    (`WHERE id = ?1 AND generation = ?2`).
  - Inside `begin_relaunch_named` (without adding a new parameter), clear `direct_config_overrides = NULL` whenever
    `replacement_launch.is_some()` and keep it when `replacement_launch.is_none()`, saving the prior column value in
    `PriorRun` so `abort_relaunch` restores it only on a definitive relaunch failure (`R-C0AHZ`), and expose the kept
    `direct_config_overrides` from the relaunch result so plain Restart stays strictly consistent with `supervisor.db`.
- **Direct-agent checkpoint `FORMAT_V4` and driver override tracking
  (`crates/farhelm-supervisor/src/direct_agent/{checkpoint,driver,acp,runtime}.rs`):**
  - Introduce `FORMAT_V4` (keeping `#[serde(deny_unknown_fields)]` on frozen structs per `R-FTVTY`, updating
    `Unreadable::is_newer_format()` to `> FORMAT_V4`, and keeping formats 1, 2, and 3 readable and adopted with
    untouched golden blobs per `R-AE47K`). Add v4 golden blobs and `.view.json` fixtures under
    `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/` adopted against a real host.
  - Enforce strict format-fit and bounds validation across **both** `LaunchPlan` and `AcpState` (`R-AE47K`, `R-HADPJ`,
    `R-PS4ZX`): inspect the raw JSON objects on `plan` and `driver` so format-4 fields (`exact_config_overrides` on
    `plan`, `persisted_overrides` / fallback tracking on `driver` — even when `null` or `false`) are refused under
    format 1–3 headers, format 1–2 `open_tools` are refused under format 4, and restored choice-ID lengths are bounded
    cleanly (via `fits_stream_id`) without panicking. An adopted v1–v3 checkpoint decodes with
    `exact_config_overrides = false` and no persisted override (`None`).
  - Reuse `LaunchPlan::model` and `LaunchPlan::effort` with a single
    `#[serde(default, skip_serializing_if = "is_false")] pub(crate) exact_config_overrides: bool` flag (under
    `FORMAT_V4`). When `exact_config_overrides` is `true`, `model` and `effort` hold the persisted overrides replacing
    both launch selectors (so `effort: None` leaves the agent's own rather than falling back to `session_launch`, and
    `Some({ model: None, effort: None })` encodes losslessly as
    `model: None, effort: None, exact_config_overrides: true`). On startup, apply Guarded mode first (`R-3CZP5`; fail
    closed without updating overrides if Guarded fails), then model, then deferred effort (`StartupStep::Carry` during
    `Phase::Configuring`): branch on `self.state.phase == Phase::Clearing || plan.exact_config_overrides` to match by
    **exact choice ID only** (`carried_choice`, never label fallback), while normal launch selectors continue matching
    ID then ASCII case-insensitive label (`R-A6JEC`).
  - In `AcpState` (under `FORMAT_V4`, using a small private 2-field frozen serde mirror in `acp.rs` matching
    `Carried`/`Details` to decouple checkpoint format 4 from future store changes), track `persisted_overrides` (plus
    minimal setup/clear fallback state so a supervisor restart mid-`Configuring` or mid-`Clearing` after a Q4 warning
    does not lose the pending update):
    - Update it to the resulting active `(model, effort)` choice-ID pair when an explicit mid-session `/model`
      (`ConfigCategory::Model`) or `/effort` (`ConfigCategory::Effort`) `SetConfig` completes without being superseded
      (`setting_superseded`), without an RPC error, and without `setting_not_taken` (never on `ConfigCategory::Other`,
      superseded replies, RPC errors, `setting_not_taken`, `R-2G0T3` gap retirements, or transient startup defaults).
    - Keep settled overrides intact across a normal `/clear` (`Phase::Clearing` → `Phase::Ready`).
    - When a session carrying persisted overrides (`plan.exact_config_overrides || persisted_overrides.is_some()`) hits
      an unavailable or rejected persisted choice (not offered, `setting_not_taken`, or RPC error) during plain Restart
      startup or `/clear` setup, warn, leave the agent's own setting in place, and — once setup settles normally (not on
      Guarded failure, lost output / `clear_cut_short`, or broken stdin / `clear_undelivered`) — update
      `persisted_overrides` to the resulting active `(model, effort)` pair the agent kept (`Q4`). A `/clear` fallback on
      a session with no persisted overrides (`None`) never fabricates one.
  - Add `fn settled_config_overrides(&self) -> Option<DirectConfigOverrides>` directly on `DirectAgentDriver` (gated in
    `AcpDriver` on `self.state.phase == Phase::Ready`, NOT `DriverPhase::Ready` which includes `Phase::Clearing`) →
    `Core::settled_config_overrides(&self)` (gated on `!self.opening_unsaved()`) →
    `DirectAgentHandle::settled_config_overrides(&self)` (inheriting `serve()`'s existing `state.core` catch-up gate).
    Keep `DriverView` and `CoreStatus` completely unchanged so existing `.view.json` goldens remain valid and ticker
    passes avoid cloning `SessionMeta`.
- **Specs, manifests, and history (PR 1):**
  - `crates/farhelm-supervisor/src/store/CONTRACT.md`: add `"direct-agents"` to `implements`, and add the new schema 43
    `direct_config_overrides` rule listed in `## Spec compliance`. Update
    `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`.
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: add `"crates/farhelm-proto/src/launch"` to `depends`, add
    per-file `[[owns]]` entries for every new `v4/*` golden file, and update `R-AE47K`, `R-A6JEC`, and `R-BWGME`. Update
    `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
- **Tests (PR 1):**
  - Schema 42 → 43 migration test (existing rows default `NULL`, distinct from `Some({ model: None, effort: None })`,
    `record_direct_config_overrides` generation-fencing, `begin_relaunch_named` keeping on `replacement_launch: None` vs
    clearing on `Some(&same_launch)`, `abort_relaunch` restoring on definitive failure).
  - Checkpoint v4 golden adoption against a real host, v1–v3 untouched golden adoption, strict format-fit rejections
    (format-4 `plan` and `driver` fields including hostile `"exact_config_overrides": false` /
    `"persisted_overrides": null` under v1–v3 headers; v1–v2 `open_tools` under v4; oversized choice IDs).
  - Driver/ACP unit tests: accepted `/model` & `/effort` paired snapshot; non-persistence on `ConfigCategory::Other`,
    superseded reply (`setting_superseded`) when superseding `/model` fails, RPC error, `setting_not_taken`, `R-2G0T3`
    gap retirement, and transient startup defaults; Restart carrying `Some({ model: Some("m1"), effort: None })` not
    falling back to launch effort; Restart deferred effort (`StartupStep::Carry`) exact-ID-only matching refusing
    label-only fallback; unavailable or rejected (`NotOffered`, `setting_not_taken`, RPC error) persisted choice on
    Restart and `/clear` warning and updating `persisted_overrides` (including `Some({ model: None, effort: None })`)
    while lost output (`clear_cut_short`) or broken stdin (`clear_undelivered`) leaves overrides untouched; `/clear`
    fallback on a session with `persisted_overrides == None` not fabricating an override; normal `/clear` keeping
    settled overrides across `Phase::Clearing`; `settled_config_overrides` gating on `Phase::Ready` + caught-up
    (`state.core`) + `!opening_unsaved()`.

### PR 2: Supervisor commit/restart wiring, product & core specs, e2e tests, and TODO removal

Touched areas: `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
`crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/service/ticker.rs`,
`crates/farhelm/tests/e2e/direct_agents.rs`, `TODO.md`, plus matching product/core contracts and `spec-lore/` history
(and an optional brief pointer note in `website/docs-notes.d/`).

- **Supervisor ticker & decision-time commits (`service/core/direct_agents.rs`, `service/core.rs`,
  `service/ticker.rs`):**
  - Store `committed_config_overrides: Arc<Mutex<Option<DirectConfigOverrides>>>` on `DirectAgentHandle` (no new cell on
    `RunCells`, no `first_commit_attempt`/`forget_commit_attempt` refusal tracking, no `store.session()` pre-read).
  - Under `claim_capture_for_report`, re-sample `settled_config_overrides()`; if `Some(ov)` differs from
    `committed_config_overrides`, execute generation-fenced
    `store.record_direct_config_overrides(id, entry.generation, &ov)` and update `committed_config_overrides = Some(ov)`
    on `Ok(_)` (leaving it unchanged on `Err(_)` so the next tick or Restart retries). A runtime reporting `None` must
    **never** overwrite or clear an existing `direct_config_overrides` row in `supervisor.db`. Emit **no**
    `SessionsChanged` hint (`R-MQYER`).
  - Call the override commit right beside `commit_direct_conversation` in `direct_agents_pass` (`ticker.rs`) and in
    `restart_session` (`core.rs`, **before** `self.session_snapshot(session_id)` so `SessionSnapshot` carries
    `direct_config_overrides` from the single query, `Restart with` definitive aborts also preserve just-accepted
    switches, and mid-settle switches are cut off cleanly at decision time parallel to `R-BPTZ2`).
- **Restart wiring (`service/core/direct_agents.rs`, `service/core.rs`):**
  - Keep `restart_with` intact in `restart_direct_session`
    (`let launch = restart_with.as_ref().unwrap_or(&entry.info.launch);`) and pass `restart_with.as_ref()` as
    `replacement_launch` to `begin_relaunch_named` (matching terminal `restart_session` in `core.rs`, so every
    `Restart with` — even when `launch == entry.info.launch` — clears `direct_config_overrides`, while plain Restart
    keeps them).
  - On plain Restart (`restart_with.is_none()`, including bulk Restart and `farhelm agent restart`, whether a live
    runtime exists or `entry.direct` is `None` after a host reboot): read persisted `direct_config_overrides` from
    `begin_relaunch_named`'s kept state (or `snapshot.direct_config_overrides`, kept strictly consistent with
    `supervisor.db` if a ticker commit raced before generation bump) and, when `Some(ov)`, populate `LaunchPlan` with
    `model: ov.model`, `effort: ov.effort`, `exact_config_overrides: true`; when `None`, populate `LaunchPlan` from
    `entry.info.launch` with `exact_config_overrides: false`.
  - When `restart_with.is_some()`, build `LaunchPlan` from the submitted `launch` with `exact_config_overrides: false`.
    Keep `entry.info.launch` immutable on plain Restart (`R-E8RX5`).
  - Leave `Replace`, `Replace with`, `Clone`, `--inherit-agent`, global/recent launcher defaults, and permission mode /
    YOLO latch (`R-P951M`, `R-30RW7`) completely untouched.
- **Specs, history, optional docs note, and TODO removal (PR 2):**
  - Update `CONTRACT/direct-agents.md` (`R-QHC43` detail, plus `enforced_by` if the e2e test is renamed),
    `CONTRACT/sessions-lifecycle.md` (`R-RXD4A` summary and detail),
    `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BQ832`, `R-K32D7`),
    `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`R-CMP9H`), and `spec-lore/HISTORY.md` (recording the
    2026-12-19 maintainer reversal of the 2026-12-11 decision and Q1–Q5 answers per `R-SMCM7`/`R-4DGJ9`).
  - Do not edit user-facing docs under `website/src/content/docs/` (`website/AGENTS.md`); optionally drop a brief
    factual pointer note in `website/docs-notes.d/` flagging that `stop-restart-resume.mdx`, `antigravity.md`, and
    `work-in-a-session.mdx` still state that Restart resets `/model` and `/effort` to launch settings.
  - Remove the covered `Plan decisions to revisit` entry (`dec-29`) from `TODO.md`.
- **Tests (PR 2):**
  - Update `crates/farhelm/tests/e2e/direct_agents.rs::a_restart_starts_again_from_the_launchs_model_and_effort` (rename
    if clearer and update `R-QHC43` `enforced_by` to match) and add unit + e2e coverage for:
    - Plain UI Restart preserving mid-session `/model` and `/effort` (paired snapshot);
    - Plain Restart after simulated host reboot (`entry.direct` is `None`, fresh supervisor loaded from `supervisor.db`)
      preserving persisted choices;
    - `farhelm agent restart` parity preserving persisted choices (`R-KJ5VF`, `R-1QASV`);
    - Unavailable persisted choice on Restart and `/clear` warning, keeping agent's setting, and updating
      `direct_config_overrides` so a second Restart does not repeat the warning (including when the agent drops the
      effort option);
    - `Restart with` (including with settings identical to `entry.info.launch`) clearing `direct_config_overrides`, with
      definitive abort restoring them (including a just-accepted switch committed before `begin_relaunch_named`) and
      ambiguous failure keeping them cleared;
    - `Replace`, `Replace with`, `Clone`, and launcher defaults staying on original `session_launch`;
    - Ticker pass with `settled_config_overrides() == None` never erasing stored DB overrides and emitting no
      `SessionsChanged` hint (`R-MQYER`).

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a `.git` file counts) has
a remote pointing at `github.com/scode/farhelm` (comparing host, owner, and repo across SSH and HTTPS). If it does not,
stop before writing anything (including any log) and tell the user to run from a Farhelm checkout. Never try an
enclosing checkout. Every repository file path in this goal file is relative to the checkout the executing session runs
in.

Right after verifying the checkout, invoke `agent-resumeable` with the absolute path of `log.md` inside the directory
printed by `cargo xtask records path plan/acp-restart-model-effort` (after claiming per
`plans/.agents/outside-files.md`, "Files outside the repository" and "When records are pushed"). If `log.md` does not
exist, this is a fresh start. If it exists, read the entire log and `notes/`, cross-check against actual jj/Git state
and open `plan/acp-restart-model-effort/*` PRs on GitHub, and resume from where the prior session stopped per
`plans/.agents/executing.md`, "Executing one plan" (including the step 7 resume check). Always read the latest plan file
and any `## Decisions` from `main@origin` (`## Decisions` supersede the body). Log consequential implementation choices
in the working log with a scannable `DECISION` label and the alternatives considered.

### Resource watchdog

Right after the resume protocol and before any delegation, resolve `scripts/watchdog` beside the installed
`scode-build-goal` skill using `realpath` and run its Deno watchdog for the whole run. Put the status file at
`farhelm-plan-acp-restart-model-effort-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`'s "Placing the files", never inside the record directory). If the status file's heartbeat is already
fresh, stop the earlier session's monitors (via recorded handles or its verified PID) before starting yours; never run
two samplers against one status file. Record handles, status path, watched paths, delivery mechanism, and state in the
log and every handoff. Ignore callbacks from runs this session did not arm.

Watch `--interval 60` with `--path` for: the executing checkout root, `$HOME`, `/tmp`, the status file's directory, your
session scratch directory, and any extra worktree or build directory on another filesystem (restart to add it). Keep
default thresholds (disk under 5 GiB or a quarter on <20 GiB disks, or under both 10% and 20 GiB; memory including
cgroup under both 10% and 4 GiB; repeat per further quarter lost and once on recovery). Arm `observe --status <file>`
first, then `sample --status <file>`.

- **Claude Code:** Paired 30-minute `Monitor` tools (`observe` first, then `sample`). Rearm both together on expiry or
  restart (`observe` first), then run `check`. Unexpected exit is a monitoring failure.
- **Codex (connected interactive):** Separate `skillette-codex-wake-on-exit` runs (`observe --exit-on-event` first, then
  `sample`), then `check`. Acknowledge matching callbacks at turn boundaries; rearm `observe` on exit 10; on `STALE`,
  stop the hung sampler by handle, inspect its stdout for alerts, and restart both.
- **Verification:** Once per session before real monitoring, prove the mechanism on throwaway scratch status files with
  `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing a sampler by its status PID reports exit, and
  `--stall-after 2` with an observer armed first delivers `STALE` within two intervals. Stop throwaway runs afterward.
  If neither mechanism is available or verification fails (including one-shot Codex), log why and run `sample` as a
  plain background process with boundary `check` calls (no timed polling or longer interval). Without `deno`, launches
  pause until installed.

Run `watchdog check --status <file>` after arming, before every workload launch (including resume), when delegates
return, at PR boundaries, and at handoff. On `ALERT`, `WORSE`, shortage, `STALE`, `ERROR`, unexpected exit, or
unreadable status: pause new launches, free owned worktrees/caches or restore monitoring until `check` passes, and log
unresolved shortages/failures as blockers. Stop owned monitors when closing.

### Execution mode, scope reassessment, and unattended fallback

No-workhorse mode (explicit repository rule). Never invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` (if already active, stop it immediately). Never send any unit of your own decomposition to a
weaker model or lower effort. Same-model, same-effort subagents (isolated in separate worktrees or jj workspaces for
conflicting writes) are fine when useful; you own the stack and integration. Launch any subagent whose demanded model is
unavailable natively via `scode-harness-shellout`. The required subagents listed in `plans/AGENTS.md`, "Sub-agents this
file requires" (resume check, cold reads of blocks/reports, spec-compliance review, final user-facing text review) and
the per-PR review gate below keep their own model/charter rules and are exempt from any delegation ban.

Before implementing a substantial departure from the outline (e.g., wire protocol / `SessionInfo` changes, GUI edits,
new shared framework, or repeated corrective review rounds on the same component), run a fresh-context reassessment at
your own model and effort (reusing a suitable independent checkpoint where available) with the original request,
decisions, outline, current diff, proposed departure, reason, simpler alternative ruled out, and a private findings
file, using this charter:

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

Give subagents bounded units within the outline; unapproved new mechanisms are outside their scope and must be reported
honestly rather than built to pass a checkpoint.

**Unattended fallback (`plans/AGENTS.md`, "Unattended means no questions"):** Never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional offers. Resolve routine in-scope implementation forks,
log consequential choices as `DECISION`, and remove unnecessary planner-invented machinery when agreed behavior and
specs still hold. Any material scope expansion, weakened guarantee, omitted requirement, or unlisted spec change
requiring maintainer approval (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block per
`plans/.agents/executing.md`, "Executing one plan", step 10 (never authorize it in the log). Things the maintainer
should know and optional follow-ups go into the final report.

### PR discipline, validation, and review gate

Follow `jjstack` and `plans/.agents/executing.md`, "Executing one plan", steps 6–12. Build a linear stack of small,
coherent draft PRs on the step-6 base (`main@origin` or this plan's resumed PRs only; never rebase onto `main@origin`
mid-stack or before delivery). Name bookmarks `plan/acp-restart-model-effort/<nn>-<short-name>`. Restructure fixes into
the owning PR (including resumed PRs) rather than stacking fixups on top. Follow root `AGENTS.md` ("Conventional
Commits", "Changelog fragments", "Tests and validation", "The live install is off-limits", "Agent scratch space"),
`.agents/test-authoring.md` (provide verbatim to test reviewers; never mutate test process environment variables),
`website/AGENTS.md` (do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`; an
optional brief pointer note in `website/docs-notes.d/` is fine), and never hand-edit `plans/`. Run
`python3 -B scripts/spec-for check` before pushing any PR that touches specs or manifests, and run
`python -B scripts/check-test-sleeps.py` per `docs/test-sleep-check.md` when changing Rust tests or helpers.

Before finishing each PR, require one fresh-context **Opus 5.5 at high effort** reviewer (natively or via
`scode-harness-shellout`; do not embed a hardcoded CLI invocation). Give the reviewer the actual checkout root, commit
range or bookmark, relevant acceptance criteria, and a private findings file in your scratch directory, with this
charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve findings before launching the step-8 spec-compliance review on that PR. Confirm your claim in `queue status` and
push records before every bookmark push (step 9). Never mark any PR ready and never merge.

**Done criterion:** Every PR in the linear stack exists as an open draft PR, passes its Opus 5.5 high review gate,
passes its required spec-compliance reviews and final step-11 whole-stack spec-compliance review (plus user-facing text
review if any user-visible in-app wording changed), removes the covered TODO entry in the last PR, and satisfies the
latest `## Decisions` entry (if any). Delivering the report (step 11) and closing (step 12) follow per
`plans/.agents/executing.md`.

## Spec compliance

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that requires maintainer
approval under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified
local text and spec corrections close locally without restarting ordinary code review, scope reassessment, or unaffected
runtime checks. Each edit under `### Must change` belongs in the PR whose code makes the old rule false.

### Must honor

- `R-STXSN` (`INTERNALS.md`): Product parts govern observable behavior; keep module specs aligned with
  `CONTRACT/direct-agents.md` and `CONTRACT/sessions-lifecycle.md`.
- `R-SMCM7`, `R-F64VS`, `R-4DGJ9` (`INTERNALS.md`): Record the maintainer's 2026-12-19 reversal and Q1–Q5 answers in
  `spec-lore/HISTORY.md` and keep module contracts and tests reconciled to them; leave 2026-12-13 confirmed
  `R-SEM24`/`R-X68AF` untouched.
- `R-48XTJ` (`INTERNALS.md`) & `R-CR9TC` (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Keep override
  tracking protocol-neutral behind the `DirectAgentDriver` / `AcpState` / `LaunchPlan` seam and generic
  `direct_config_overrides` column, with no per-harness branching in shared code.
- `R-S6GA7`, `R-CWTPV` (`INTERNALS.md`): Execute Restart and override commits inside supervisor-owned tasks.
- `R-RVEBF` (`INTERNALS.md`): Update and restore `direct_config_overrides` atomically in the same SQLite transactions as
  `begin_relaunch_named` / `abort_relaunch` and generation-fenced writes.
- `R-7NVTN` (`INTERNALS.md`): Add no startup sweep, inter-process lock, or ownership marker.
- `R-765KA`, `R-VVQ91`, `R-Y06B7`, `R-KJ5VF`, `R-0GZCQ`, `R-B9WN9` (`CONTRACT/global.md`): Keep session metadata durable
  on the supervisor, keep UI, bulk, and `farhelm agent restart` plain Restart identical, surface failures/warnings
  visibly, and leave raw PTY terminals untouched.
- `R-RRTQ6`, `R-0STE1`, `R-P2FZ3`, `R-ATSYP`, `R-VVYHG`, `R-0HQSX` (`CONTRACT/direct-agents.md`): Keep host-side
  durability, ready cue, local surface, prompt queue, bounded transcript, and post-exit transcript intact.
- `R-XF9CS`, `R-2YBBH`, `R-0B625`, `R-V600X`, `R-6S5D7`, `R-19H3A`, `R-Q07H8` (`CONTRACT/sessions-lifecycle.md`): Keep
  `Restart with` editing, held fields, pre-stop validation, and stop confirmation intact.
- `R-EFS5P`, `R-YXP5M`, `R-FHFW5`, `R-QK6P5`, `R-VXX1F`, `R-FZD2N` (`CONTRACT/sessions-lifecycle.md`), `R-DTKM4`,
  `R-QH23V`, `R-DMGBE`, `R-TGTSF` (`CONTRACT/session-creation.md`), `R-JW1F1` (`CONTRACT/launch-agent-options.md`),
  `R-89YGK` (`CONTRACT/agent-cli-core.md`), `R-P3M2C` (`CONTRACT/agent-cli-launch.md`), `R-N7W3Q`
  (`crates/SHARED/agent-relay.md`): Replace, Replace with, Clone, `agent clone`, `--inherit-agent`, and templates must
  read original `session_launch` untouched and never inherit mid-session `/model` or `/effort`.
- `R-GGZXH`, `R-65SFS`, `R-EGCND`, `R-RMC2Y`, `R-T8V44`, `R-QGM1Z` (`CONTRACT/launch-agent-options.md`) & `R-0S4WZ`,
  `R-DA72H`, `R-T99SW` (`CONTRACT/launcher-flow.md`): Mid-session `/model` and `/effort` never modify global/recent
  launcher defaults or permission memory; plain Restart keeps stored permissions without re-asking YOLO.
- `R-SEM24`, `R-X68AF`, `R-X3YRS` (`CONTRACT/session-status-row.md`) & `R-R609P`, `R-MQYER`
  (`crates/farhelm-supervisor/src/service/CONTRACT.md`): Row hovers and details bar keep showing
  `"Requested at launch: …"`; supervisor emits no `SessionsChanged` hint when committing or clearing
  `direct_config_overrides`.
- `R-P951M`, `R-9K96Q`, `R-BDDCN`, `R-30RW7`, `R-FFRWB`, `R-CB51Q` (`CONTRACT/session-status-row.md`,
  `crates/farhelm-supervisor/src/service/status/CONTRACT.md`): Never persist permission mode or YOLO latch across
  Restart; only model and effort persist.
- `R-CRBR1`, `R-B9YFG`, `R-NBH5C`, `R-RAFEN` (`CONTRACT/agent-cli-core.md`), `R-KC3RE` (`crates/SHARED/agent-relay.md`),
  `R-1QASV` (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`): `farhelm agent restart` shares plain Restart's
  behavior on direct sessions without accepting replacement commands.
- `R-46TP5`, `R-1DHJ0`, `R-CTR2H`, `R-F7DP1` (`CONTRACT/session-view.md`), `R-3V5KZ`, `R-CH7N8`
  (`CONTRACT/session-list.md`): Keep Restart unavailability reasons, Restart with reachability, bottom-bar launch text,
  and bulk Restart/Replace semantics intact.
- `R-XFK4F`, `R-DKVDX`, `R-V0PFN` (`CONTRACT/hosts-provisioning.md`), `R-PWQWX`, `R-0DVA3`, `R-BPV4V`, `R-BP4V9`,
  `R-HSF8C`, `R-D2PVJ`, `R-ST22X`, `R-J3J0B`, `R-GYT7W` (`crates/farhelm-supervisor/src/store/CONTRACT.md`), `R-RGH57`,
  `R-5519D`, `R-RATX7`, `R-2DFP2`, `R-W0R12`, `R-XJFA6`, `R-5CAC5`, `R-HECB1`, `R-JS9B1`, `R-K25S1`, `R-7J8AC`,
  `R-W79B6`, `R-GYJQN` (`CONTRACT/durability-and-upgrades.md`): Schema 42 → 43 is atomic, non-destructive (`NULL`
  default), one-way, and wired through `SUPERVISOR_SCHEMA_VERSION` so older supervisors/helms refuse schema 43.
- `R-MD34X`, `R-W1XCE` (`crates/farhelm-supervisor/src/store/CONTRACT.md`), `R-Q543M`, `R-CWSC0`, `R-CDEEH`, `R-KXF2K`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-RASGT`, `R-3J0VK`, `R-AR07K`, `R-1F0W7`, `R-JB9SF`, `R-F9K19`,
  `R-8J5JV`, `R-QN0AS`, `R-VE4WN`, `R-PHAQ3`, `R-E8RX5`, `R-C0AHZ`, `R-8G7M0`, `R-FKKYZ`, `R-RG0ME`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), `R-G8JK3`, `R-2VF7V`, `R-MK6MW`, `R-JR4XM`
  (`crates/farhelm-supervisor/src/service/core/INTERNALS.md`), `R-75ND8`, `R-3XDE5`, `R-8NVQA`, `R-2S4A6`, `R-ZHVGQ`,
  `R-2AHS7`, `R-TK73X`, `R-RS0C3`, `R-BPTZ2`, `R-GC9N8`, `R-3VMY2`, `R-C7SQB`, `R-K9YVJ`, `R-S249S`
  (`CONTRACT/sessions-restart.md`): Keep `session_launch` immutable outside `Restart with`, preserve all create
  fingerprints and same-launch `continues_no_conversation` checks, and restore cleared overrides only on definitive
  relaunch failure.
- `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-AF6SM`, `R-KMQPJ`, `R-M429Y` (`crates/farhelm-proto/CONTRACT.md`), `R-MG4R6`,
  `R-5B6V2`, `R-119V8`, `R-6A50T` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-Y7NHS`, `R-86HKJ`, `R-43TD4`
  (`crates/farhelm-helm/src/sessions/CONTRACT.md`): No wire message, `SessionInfo`, `RestartSession`, or direct-agent
  stream shape changes; `PROTOCOL_VERSION` stays unchanged.
- `R-N0Z5E`, `R-KS6WW`, `R-HADPJ`, `R-PS4ZX`, `R-650Q4`, `R-2G0T3`, `R-GB1W8`, `R-3CZP5`, `R-ZE9PQ`, `R-HCKBW`,
  `R-D4659`, `R-S4ME6`, `R-ACCKR` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-KMFRF`, `R-QNCX4`,
  `R-05KGH`, `R-FTVTY`, `R-1PMHJ`, `R-BYFGV`, `R-4TAK1`, `R-45HRB`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-GXK7M`, `R-X38P6`, `R-JE2Q9`, `R-CGZ9J`, `R-C30Z4`,
  `R-7SXR6` (`CONTRACT/harness-antigravity.md`): Validate and bound format-4 choice IDs without panicking, stay well
  inside 12 MiB checkpoint budget, keep `#[serde(deny_unknown_fields)]`, update `Unreadable::is_newer_format()` to
  `> FORMAT_V4`, keep `CoreStatus` unchanged, apply Guarded before model/effort (failing closed without updating
  overrides), and ignore `R-2G0T3` gap-retired `SetConfig` replies.
- `R-VYRDE`, `R-RZ3CE`, `R-BB0YW`, `R-817Q5`, `R-KTME5`, `R-J75PP`, `R-B1H60`, `R-9A5TQ`, `R-SBF9G`, `R-NKQG2`
  (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`), `R-A2BX8`, `R-SNEXS`
  (`SHARED/running-sessions.md`), `R-02TNB`, `R-7ZG3F`, `R-D5JYH` (`crates/agent-host/CONTRACT.md`): Keep
  `crates/agent-host` untouched, keep older v1–v3 checkpoints adoptable, and preserve
  fresh-host/settle/no-carried-transcript-after-reboot rules.
- `R-A70GF`, `R-F20D9`, `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md`): Keep
  slash-command menu and editor behavior unaffected.

### Must change

- **`R-QHC43`** (`CONTRACT/direct-agents.md`, PR 2 — **confirmed with maintainer**, Q1/Q2/Q4/Q5):
  - **Current (detail paragraph):**
    `` `/model` and `/effort` change the session's advertised configuration options, and an unrecognized `/command` submitted with `Enter` is forwarded as a normal prompt. A `/model` or `/effort` choice lasts for the agent's run and carries over across `/clear` while the new conversation still offers that choice; if it does not, Farhelm warns and leaves the agent's own setting in place. Restart starts again from the launch's model and effort on the same terms (warning and leaving the agent's own setting if the restarted conversation does not offer it), and Restart with opens on those launch settings. ``
  - **Planned new text (detail paragraph; summary unchanged):**
    `` `/model` and `/effort` change the session's advertised configuration options, and an unrecognized `/command` submitted with `Enter` is forwarded as a normal prompt. An accepted `/model` or `/effort` choice persists for that session across `/clear` and plain Restart (including after a host reboot, where no live agent process remains) while the new or restarted conversation still offers that choice; if it does not, Farhelm warns, leaves the agent's own setting in place, and updates the persisted choice to what the agent kept. Replace, Replace with, Clone, and launcher defaults still use the session's original launch settings, never mid-session `/model` or `/effort` choices. Restart with opens on the session's launch settings and, when submitted, clears any persisted `/model` or `/effort` choices. ``
    (Also update `enforced_by` if the e2e test is renamed, and record the 2026-12-19 confirmation in
    `spec-lore/HISTORY.md`.)
- **`R-RXD4A`** (`CONTRACT/sessions-lifecycle.md`, PR 2 — **confirmed with maintainer**, Q2):
  - **Current (summary):**
    `The Restart with launcher shows current settings, marks edited fields, and keeps its primary action inactive until a setting changes or a conversation is entered.`
  - **Planned new text (summary):**
    ``The Restart with launcher shows the session's stored launch settings (for a directly integrated agent, launch settings rather than mid-session `/model` or `/effort` choices, and submitting it clears any persisted choices: R-QHC43), marks edited fields, and keeps its primary action inactive until a setting changes or a conversation is entered.``
  - **Planned new text (detail):**
    ``For a directly integrated agent, submitting Restart with replaces the launch and clears any persisted mid-session `/model` or `/effort` choices (R-QHC43).``
    (Record in `spec-lore/HISTORY.md`.)
- **`R-AE47K`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1 — **direct consequence** of settled
  behavior):
  - **Current (detail):**
    `Format 3 is what this build writes... A blob whose driver state does not fit its header's format, format 3's fields under an older header or an older format's under format 3's, is refused as unreadable (R-HADPJ), since no writer produced one.`
  - **Planned new text (detail; summary unchanged):** Prepend a Format 4 paragraph stating that Format 4 is what this
    build writes (extending format 3 with persisted model/effort choice-ID override fields on `LaunchPlan` and
    `AcpState`, `R-A6JEC`), formats 1–3 remain readable and adopted with untouched golden blobs (decoding as no
    persisted override; accepted upgrade-boundary gap that a pre-upgrade switch in a running host adopted from v1–v3 is
    not distinguished from launch defaults until switched again), v4 goldens are adopted against a real host, and
    raw-JSON format-fit checks refuse format-4 fields on `LaunchPlan` or `AcpState` under format 1–3 headers and format
    1–2 `open_tools` under format 3 or 4 (`R-HADPJ`). Update the Format 3 paragraph from
    `Format 3 is what this build writes.` to `Format 3 is still read and adopted.` Record in
    `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
- **`R-A6JEC`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1 — **direct consequence** of Q1/Q4/Q5):
  - **Current (summary):**
    `Apply mode, model and effort before the first turn and after /clear, and warn when the answer to any setting change, the user's own included, reports the option at another value or does not offer the value asked for; named starts continue by resume or load or fail (uncontinuable runs capture nothing new and withdraw Restart of that launch; unusable or >128 B opening IDs fail; load replay, superseded changes and answer order in detail).`
  - **Planned new text (summary):**
    ``Apply mode, model and effort before the first turn and after `/clear`, record accepted explicit mid-session `/model` and `/effort` choices as persisted `(model, effort)` overrides (applied by exact choice ID on plain Restart and updated to what the agent kept when unavailable on Restart or `/clear`), and warn when the answer to any setting change, the user's own included, reports the option at another value or does not offer the value asked for; named starts continue by resume or load or fail (uncontinuable runs capture nothing new and withdraw Restart of that launch; unusable or >128 B opening IDs fail; load replay, superseded changes and answer order in detail).``
  - **Planned new text (detail):** Clarify in the existing deferred-effort sentence that choice-ID-or-label matching
    applies to a launch's own selectors (whereas a plain Restart carrying persisted overrides matches both model and
    deferred effort by exact choice ID alone), and add a paragraph specifying: (a) when an explicit mid-session `/model`
    (`ConfigCategory::Model`) or `/effort` (`ConfigCategory::Effort`) `SetConfig` completes without being superseded
    (`setting_superseded`), without an RPC error, and without `setting_not_taken`, record the resulting active
    `(model, effort)` choice-ID pair (including `effort: None` when the active model offers no effort option) as the
    run's persisted overrides — never on transient opening defaults, `ConfigCategory::Other`, superseded replies, RPC
    errors, `setting_not_taken`, `R-2G0T3` lost-output retirements, or uncheckpointed `/clear` state; (b) on plain
    Restart carrying persisted overrides (`Some({ model, effort })`), those overrides replace both launch selectors (so
    a `None` field leaves the agent's own setting rather than falling back to `session_launch`) and apply model then
    deferred effort matched by exact choice ID alone, never label fallback; and (c) when a session carrying persisted
    overrides hits an unavailable or rejected persisted choice (not offered, `setting_not_taken`, or RPC error) during
    plain Restart startup or `/clear` setup, Farhelm warns, leaves the agent's own setting in place, and — once setup
    settles normally (not on Guarded failure, lost output, or broken stdin) — updates the persisted override to the
    resulting active `(model, effort)` pair the agent kept (including `Some({ model: None, effort: None })` if the agent
    advertises neither).
- **`R-BWGME`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1 — **direct consequence** of Q1/Q4 and
  `FORMAT_V4`):
  - **Current (detail excerpts):**
    `A Guarded launch's asking mode, then the model and effort, are applied to it (R-A6JEC); Guarded failing fails the run (R-3CZP5), and a model or effort the new conversation does not offer is a warning, leaving the agent's own.`
    and `a clear in progress is saved in the checkpoint (formats 2 and 3, R-AE47K)`.
  - **Planned new text (detail; summary unchanged):** Update the first sentence to:
    ``A Guarded launch's asking mode, then the model and effort, are applied to it (R-A6JEC); Guarded failing fails the run (R-3CZP5), and a model or effort the new conversation does not offer or does not take is a warning, leaving the agent's own. Settled persisted model/effort overrides survive `/clear` across `Phase::Clearing` into `Phase::Ready`; when the session carries persisted overrides and the new conversation does not offer or does not take a carried model or effort, once `/clear` setup settles normally (not when cut short by lost output or broken stdin, or failed on Guarded), Farhelm updates the persisted override to the `(model, effort)` pair the agent kept (`R-A6JEC`, `R-QHC43`).``
    And update `(formats 2 and 3, R-AE47K)` to `(from format 2 on, R-AE47K)`.
- **New rule** (`crates/farhelm-supervisor/src/store/CONTRACT.md` under `**Session launches**`, PR 1 — **direct
  consequence** of Submission 1, Q2, and Q4; executor mints a fresh rule ID):
  - **Current:** No current rule.
  - **Planned new text (summary):**
    ``Supervisor schema 43 stores a direct agent's persisted mid-session model and effort choice IDs in a nullable `direct_config_overrides` column separate from `session_launch` (default `NULL` on upgrade, distinct from a stored empty override), written generation-fenced, kept across plain Restart, cleared by Restart with in the generation-opening transaction and restored only on a definitive abort.``
  - **Planned new text (detail):** State that `direct_config_overrides` stores JSON choice IDs (`model`, `effort`)
    separately from `session_launch` so `session_launch` stays immutable outside `Restart with` (`R-E8RX5`) and
    Replace/Replace with/Clone/launcher defaults never inherit mid-session switches; existing rows default to `NULL`
    (distinct from `Some({ model: None, effort: None })`); writes fence on `(id, generation)`; `begin_relaunch_named`
    keeps `direct_config_overrides` on plain Restart (`replacement_launch.is_none()`) and clears it when `Restart with`
    is submitted (`replacement_launch.is_some()`, even when the submitted launch matches `session_launch`), saving the
    prior value in `PriorRun` so `abort_relaunch` restores it only on a definitive relaunch failure (`R-C0AHZ`). Record
    schema 43 in `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`.
- **`R-BQ832`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 2 — **direct consequence** of Submission
  1 & Q2):
  - **Current (summary):**
    `...starts a fresh host carrying the transcript and conversation, and ends the old host while keeping shell tabs (refusal and unwind matrix in detail).`
  - **Planned new text (summary):**
    `...starts a fresh host carrying the transcript, conversation and (on plain Restart; Restart with clears them) any persisted model/effort overrides, and ends the old host while keeping shell tabs (refusal and unwind matrix in detail).`
    (Detail adds that plain Restart passes persisted `direct_config_overrides` from durable state after decision-time
    commit — working identically after reboot with no live runtime — into `LaunchPlan`, cutting off mid-settle switches
    at decision time parallel to `R-BPTZ2`, while `Restart with` clears persisted overrides whenever
    `restart_with.is_some()` and restores them only on definitive failure per `R-C0AHZ`.)
- **`R-K32D7`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 2 — **direct consequence** of Submission
  1 & Q1/Q4):
  - **Current (summary):**
    `Ticker and Restart commit protocol-reported conversations under the capture claim (generation-fenced, once per value except store retries, never from a restored core still catching up (detail) or an uncheckpointed clear, hook reports refused); uncontinuable runs capture nothing new and withdraw Restart of that launch (detail).`
  - **Planned new text (summary):**
    `Ticker and Restart commit protocol-reported conversations and settled mid-session model/effort overrides under the capture claim (generation-fenced, once per value except store retries, never from a restored core still catching up (detail) or an uncheckpointed clear, hook reports refused); uncontinuable runs capture nothing new and withdraw Restart of that launch (detail).`
    (Detail adds that settled `direct_config_overrides` commit under the capture claim on ticker and Restart decision
    time — re-sampled under the claim, generation-fenced, gated on `Phase::Ready`, caught-up, and `!opening_unsaved()`,
    retrying on store errors, never erasing an existing stored override when a runtime reports `None`, emitting no
    `SessionsChanged` hint, with the `R-0DVA3`/`R-GC9N8` abrupt-crash window.)
- **`R-CMP9H`** (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`, PR 2 — **direct consequence** of Submission 1
  & Q2):
  - **Current (summary):**
    `Ordinary restarts that resume keep the captured identity, its source and its ownership version; launch-provenance columns clear, among them the shared report pin (codex_report_pin) and OMP's reporter asset and launch program (a fresh Claude start clears the capture too, R-XV9Y4).`
  - **Planned new text (summary):**
    `Ordinary restarts that resume keep the captured identity, its source, its ownership version and any persisted direct-agent model/effort overrides (Restart with clears the overrides); launch-provenance columns clear, among them the shared report pin (codex_report_pin) and OMP's reporter asset and launch program (a fresh Claude start clears the capture too, R-XV9Y4).`
    (Detail notes `Restart with` clears it in the generation-opening transaction and restores it only on a definitive
    abort per `R-C0AHZ`, `R-BQ832`.)
- **Manifest updates (PR 1 — `fix in this work`, no maintainer approval needed):**
  - `crates/farhelm-supervisor/src/store/CONTRACT.md`: add `"direct-agents"` to `implements`.
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: add `"crates/farhelm-proto/src/launch"` to `depends`, and
    add per-file `[[owns]]` entries for every new
    `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/*` golden file.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** No — only `SUPERVISOR_SCHEMA_VERSION` 42 → 43 changes in
  `crates/farhelm-proto/src/lib.rs` (a supervisor DB schema constant, not a wire message, `SessionInfo`,
  `RestartSession`, or `PROTOCOL_VERSION` change); opened `crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/launch/CONTRACT.md`, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`,
  `crates/farhelm-helm/src/sessions/CONTRACT.md`.
- **`R-6D400` (terminal/agent host wire & checkpoints):** Yes — bumps direct-agent checkpoint format to `FORMAT_V4` with
  v4 goldens while keeping v1–v3 readable and adoptable (`R-AE47K`, `R-HADPJ`); opened
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `crates/agent-host/CONTRACT.md`,
  `SHARED/running-sessions.md`, `CONTRACT/durability-and-upgrades.md`.
- **`R-RDJKN` (release site / web):** No.
- **`R-ZM4W8` (persisted state):** Yes — bumps `SUPERVISOR_SCHEMA_VERSION` 42 → 43 with nullable
  `sessions.direct_config_overrides` (`NULL` default on existing rows, atomic one-way upgrade refused by older
  supervisors/helms per `R-BPV4V`, `R-XFK4F`, `R-DKVDX`); opened `crates/farhelm-supervisor/src/store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`, `CONTRACT/hosts-provisioning.md`.
- **`R-QMPWJ` (running sessions):** Yes — running hosts from older builds hold v1–v3 checkpoints and existing DB rows
  have `direct_config_overrides = NULL`; both adopt cleanly (`R-AE47K`) and use launch settings on Restart until a
  mid-session `/model` or `/effort` switch occurs; opened `SHARED/running-sessions.md`,
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`.
- **`R-C5698` (installer / updater layout):** No.
- **Additional path-independent checks:** Wire/persisted formats and snapshot fixtures: Yes (schema 43 + checkpoint
  `FORMAT_V4` + v4 goldens, v1–v3 goldens frozen). What survives restarts/updates: Yes (mid-session `/model` and
  `/effort` now survive supervisor restart and host reboot + plain Restart). Installer/updater/Mac bundle/release site:
  No. Agent CLI surface / terminal view: No CLI flag/output change (`farhelm agent restart` transparently shares plain
  Restart's behavior). Outbound connections / credentials / trust / destructive actions: No. Per-harness/per-provider
  branch outside `AGENTS.md`, "Code rules": No.

## Release note

No release note needed.
