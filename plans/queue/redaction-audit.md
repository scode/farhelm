# Audit and relax overzealous redaction

Depends on `host-connection-diagnostics.md` (must land after `host-connection-diagnostics.md`, which already updates
`R-9242Z` and `R-9AFPY` for host connections).

## Goal

Reevaluate and relax overzealous redaction and error-suppression rules across Farhelm so ordinary operational failures
surface real, actionable error details (bounded, control-escaped command stderr and exit status, OS I/O errors, local
SQLite storage errors in logs, sanitized HTTP transport causes, structural parse locations, and non-secret paths)
instead of generic placeholders, while preserving strict protection for Farhelm-managed secrets and cross-session
disclosure boundaries.

Verbatim TODO entry addressed (remove from `TODO.md` in the last PR):

> **Audit the entire codebase for overzealous redaction decisions.** I was just planning some stuff with an agent, and
> it kept trying to make ridiculous behavioral decisions because of redaction concerns. Oh my god, SSH might print back
> the password after an authentication failure, so we can't give the user the actual fucking error that happened. This
> is insane, and I want to retroactively go and see where we are redacting things that make things harder to debug,
> harder for the user to understand what went wrong, etc., and reevaluate those cases.

## Settled decisions (confirmed with maintainer on 2026-12-19)

1. **Global redaction boundary (`R-BN9KY`):** Approved exact clarification in `CONTRACT/global.md` — Farhelm's
   secret-redaction promises hold even against senders with local authority for Farhelm-managed secrets (saved
   credentials, API keys, ntfy tokens and topics, SSH sign-in answers, untrusted cross-boundary bundles, secret-bearing
   request bodies), without justifying discarding ordinary operational error evidence (including non-secret paths) out
   of hypothetical echo fear.
2. **Setup/provisioning interactive SSH sign-in (`R-9242Z`, `R-9AFPY`):** Approved extending
   `host-connection-diagnostics.md`'s post-question SSH stderr exception to all interactive SSH sign-in uses (Add host,
   Setup, Update, and Uninstall preflights), reusing existing GUI error displays (no new Copy buttons in setup dialogs)
   and keeping post-question stderr out of logs (including automatic-update warning logs), persistent state, and agent
   replies.
3. **Credential delivery non-secret commands & settings parse errors (`R-JP9V3`, `R-JS8RW`, `R-4TX2C`):** Approved
   preserving bounded, control-escaped command stderr/exit status on non-secret delivery steps and structural error
   kind + line/column (never quoting file contents or secret values) on agent settings parse failures, reflected in Host
   details and `SavedCredential.delivery_failures`.
4. **Podman probes & build stderr proxy masking (new rule beside `R-FV4SS`):** Approved keeping raw user-manager
   environment output (`busctl` / `systemctl --user show-environment`) private, surfacing real bounded
   stderr/exit/OS/timeout errors on all other Podman probe/place/build commands, and masking only authenticated proxy
   URL userinfo/passwords (when at least 4 characters) plus Farhelm-supplied secrets, leaving `no_proxy` and
   unauthenticated proxy hostnames readable.
5. **Desktop startup login-shell PATH (`R-H3HCV`, paired with `R-GNYSX`):** Approved showing the shell path, exit
   status, full OS spawn `io::Error`, and a bounded single-line control-escaped stderr excerpt on desktop startup PATH
   failure (omitting stdout and environment contents, preserving `R-8A7GJ`'s single-line stderr contract).
6. **Supervisor agent home probe (`R-JNRYZ`):** Approved capturing bounded stderr and exit status on unanswered agent
   home probes (e.g. `codex app-server`) and including exit status and bounded, control-escaped stderr (never stdout) in
   the launch refusal sentinel; answered probes continue ignoring exit status.
7. **Managed credential file OS I/O errors (`R-4FXJF`, `R-FXQYA`, `R-EWAC4`):** Approved reporting OS `io::Error` (error
   kind / errno, never file contents) on unreadable/unwritable credential files and `SyncCredentialFile` I/O failures,
   while keeping authority, order-zero, empty, invalid-UTF-8, NUL, and malformed-content refusals fixed.
8. **Local helm storage logging & non-secret JSON decode diagnostics (`R-TD045`, `R-M6FBY`, `R-W991D`):** Approved
   logging local SQLite/OS I/O errors (without stored secret values) to local helm `tracing::warn!` while keeping HTTP
   500s, untrusted config-bundle import refusals, and secret-bearing request JSON rejections fixed; approved JSON decode
   diagnostics on `PUT /api/hosts/{id}/credentials`, recipe create/update requests, and undecodable stored recipe rows.
9. **ntfy & Tensorlake HTTP diagnostics (`R-KWMXF`, `R-PX0ES`, `R-C4SMG`):** Approved **Option B** — sanitized transport
   causes (DNS/TLS/connect/proxy/timeout, URLs stripped, secrets masked before truncation) everywhere for both
   Tensorlake and ntfy; bounded, token-and-topic-masked HTTP error response bodies shown inline on ntfy **Send test**
   only while background ntfy alert sends keep ignoring response bodies (`R-C4SMG` unchanged); raise Tensorlake's masked
   HTTP error body cap from 300 to 512–1024 chars.
10. **What stays strictly protected (never relaxed):** Write-only credential/API-key/token storage and Settings GET
    routes; `Debug` masking on secret structs and generic UI/channel request bodies; WebSocket auth-header log
    suppression; stdin-only credential delivery to agents; cross-session agent CLI redaction boundaries (`R-RMDS0`,
    `R-TQG7C`); GUI invisible/bidi escaping (`R-07RYQ`); untrusted configuration-bundle fixed refusals (`R-GTD84`,
    `R-XQSR9`); historical login PATH notice rule (`R-359X4`); existing SSH stderr line cap and depth (`R-SGMFC`,
    `R-S0XTZ`).
11. **Per-PR review gate:** Fresh-context **Opus 5.5 at high effort** with the general review charter below.
12. **Release note:** `No release note needed.`

## Implementation outline and requirement sources

Requirements come from three distinct sources: (a) the maintainer's verbatim TODO and 2026-12-19 settled decisions
above, (b) binding repository constraints in `CONTRACT/`, `INTERNALS.md`, and module contracts listed under
`## Spec compliance`, and (c) planner-proposed PR slicing and helper reuse below.

Reuse existing error-bounding, escaping, and capture helpers (`HostText` / `peer_text`, `BackendFailure::rendered()`,
`tensorlake::shell::shown`, `login_path.rs`'s `NamedTempFile`, `anyhow::Error::new(error.without_url())`,
`farhelm_proto::text::is_presentation_unsafe`) rather than inventing parallel sanitization frameworks. When editing
touched files, update local comments that restate old cross-cutting redaction rationales so they explain local behavior
and cite the updated rule IDs.

### PR 1: SSH sign-in and non-secret credential-delivery diagnostics

Touched areas: `crates/farhelm-helm/src/ssh_sign_in.rs`, `crates/farhelm-helm/src/provisioning/setup_sign_in.rs`,
`crates/farhelm-helm/src/provisioning/automatic.rs`, `crates/farhelm-helm/src/provisioning/service.rs`,
`crates/farhelm-helm/src/provisioning/backend.rs`, `crates/farhelm-helm/src/provisioning/credential_delivery.rs`,
`crates/farhelm-helm/src/provisioning/tensorlake_backend.rs`, `crates/farhelm-helm/src/provisioning/agent_endpoints.rs`,
`crates/farhelm-proto/src/ui_channel.rs` (redacted `Debug` on `SshSignInOutcome`), plus matching specs and `spec-lore/`
history.

- **Interactive setup SSH sign-in (`R-9242Z`, `R-9AFPY`):** Build on `host-connection-diagnostics.md` by lifting its
  `Provisioning` post-question cutoff on `InteractiveChild`'s existing stderr drain and formatting the snapshot in
  `setup_sign_in.rs::wait`, so Add host, Setup, Update, and Uninstall preflights surface bounded, control-escaped SSH
  stderr and exit status in existing GUI displays (no new Copy buttons in setup dialogs). Make `SetupSettlement`
  (consumed only by `AutomaticSignIn` / `provisioning/automatic.rs` for `tracing::warn!`) carry only the log-safe
  summary (`Ready` / `Failed(String)`), while `Completion.view.outcome` (`SshSignInOutcome::Failed { reason }`) carries
  the local GUI diagnostic; give `SshSignInOutcome` a manual `Debug` implementation that omits `reason` so logs never
  leak post-question stderr.
- **`ssh -G` inspection (`ssh_sign_in.rs::control_path`):** Capture bounded stderr (drained concurrently with stdout via
  `tokio::try_join!`) and exit status from `ssh -G` instead of `Stdio::null()` (never include `ssh -G` stdout
  configuration in errors). Leave `ssh -O check` (`control_is_live`) unchanged since non-zero exit is its expected
  `Ok(false)` path.
- **Non-secret credential delivery & agent settings parse errors (`R-JP9V3`, `R-JS8RW`, `R-4TX2C`, `R-VH8QE`):** Delete
  `BackendFailure::redacted()` (all four existing callers are non-secret commands) and reuse
  `BackendFailure::rendered()` across all non-secret delivery commands (`host_home`, `read_agent_file`,
  `ensure_directories`, `remove_owned_file`, `setup_github_git`, `settings_home`, `read_small_file`). Keep
  `BackendFailure::redacted_reason()` unchanged solely for secret-bearing stdin uploads (`agent-credentials`,
  `github-token`, `90-farhelm-proxy.conf`, and raw-bytes upload errors in `merge_settings`). Distinguish
  symlink/non-regular `~/.claude.json` from `DESTINATION_CHANGED` so `R-VH8QE` names the symlink/non-regular cause
  directly (and skips the redundant immediate `R-17FTZ` concurrent-edit retry, aligning `R-VH8QE`'s detail accordingly).
  On `~/.claude.json`, `~/.claude/settings.json`, and `~/.codex/config.toml` parse errors, report structural error kind
  and line/column (computed from byte spans for TOML rather than rendering `toml_edit` source snippets, never quoting
  raw file content or secret values).
- **Specs & history:** Update `R-BN9KY`, `R-9242Z`, `R-9AFPY`, `R-JP9V3`, `R-JS8RW`, `R-4TX2C`, `R-VH8QE` with the
  approved wording below and record `R-SMCM7` confirmations in `spec-lore/`. Verify
  `crates/farhelm-helm/src/client/CONTRACT.md` already has its `depends` from predecessor
  `host-connection-diagnostics.md` (add if absent).
- **Tests:** Prove post-question setup stderr appears in GUI completion while `automatic.rs` emits zero tracing events
  containing it and `SshSignInOutcome`'s `Debug` omits `reason`; `ssh -G` stderr surfaces without stdout; non-secret
  delivery commands preserve bounded stderr while secret-bearing uploads stay redacted; symlink `~/.claude.json` names
  the cause; JSON/TOML parse errors include line/column without quoting file content or secrets.

### PR 2: Podman capability probes and build stderr proxy masking

Touched areas: `crates/farhelm-helm/src/environment/podman_probe.rs`, `crates/farhelm-helm/src/environment/podman.rs`,
plus `crates/farhelm-helm/src/environment/INTERNALS.md` and `spec-lore/crates/farhelm-helm/src/environment/HISTORY.md`.

- **Podman probes & place commands:** Keep `busctl` and `systemctl --user show-environment` raw output strictly private
  (`R-FV4SS`) by keeping `read_proxy()` off the unredacted `probe_inner` `run()` helper. Across all other probe, place,
  and container setup commands (`uname`, `command -v podman`, `podman info --format=json`, `systemd-run --user --scope`,
  `machine-id`, `SystemPlaceCommands::run`/`execute`, `script_with_proxy`, and `backend.restart` via
  `error.rendered()`), preserve bounded, control-escaped command stderr (reusing `crate::tensorlake::shell::shown` in
  `podman_probe.rs`), exit status, and OS/timeout errors instead of replacing them with fixed guesses. Preserve
  `SessionLimitRefusal`, `R-M94MJ`, and `R-PZCF1` proof rules (never include raw machine-ID/UID or check/proof digests
  in errors).
- **Narrow proxy masking (`script_failure_output`):** Remove whole-value masking (`secrets.push(value)`) and skip
  `no_proxy`/`NO_PROXY` keys, masking only the userinfo and password (when at least 4 characters) of authenticated proxy
  URLs so `no_proxy` entries and unauthenticated proxy hostnames/ports stay readable (no speculative extra-secrets
  parameter). Apply `script_failure_output` on both non-zero exit and `command_with_input`'s transport/timeout error
  branch so timed-out scripts still mask proxy credentials.
- **Specs & history:** Add the approved new rule beside `R-FV4SS` in `crates/farhelm-helm/src/environment/INTERNALS.md`
  and record the `R-SMCM7` confirmation in `spec-lore/crates/farhelm-helm/src/environment/HISTORY.md`.
- **Tests:** Verify authenticated proxy userinfo/passwords are masked while `no_proxy` and plain proxy host/port stay
  readable, raw `systemctl --user show-environment` / `busctl` failures never leak environment values, and Podman
  probe/restart/place failures surface real stderr and exit status.

### PR 3: Desktop login PATH, supervisor home probe, BROWSER log, and credential/key OS I/O errors

Touched areas: `crates/farhelm-desktop/src/login_path.rs`, `crates/farhelm-supervisor/src/launch.rs`,
`crates/farhelm-supervisor/src/bounded_command.rs`, `crates/farhelm-common/src/recipe_credentials.rs`,
`crates/farhelm-common/src/github_token.rs`, `crates/farhelm-supervisor/src/service/credential_files.rs`,
`crates/farhelm-helm/src/provisioning/credential_delivery.rs` (`sync_over_connection`),
`crates/farhelm-helm/src/tensorlake/ssh_key.rs`, plus matching specs and `spec-lore/` history.

- **Desktop startup login-shell PATH (`R-H3HCV`, `R-GNYSX`, `R-8A7GJ`):** Reuse `login_path.rs`'s existing
  `NamedTempFile` pattern for stderr (keeping stdin and stdout on `/dev/null`, with zero backgrounded-descendant
  pipe-hold hangs). On failure, read a bounded prefix from the stderr temp file and format the shell path, exit status,
  full OS spawn `io::Error`, and control-escaped stderr (reusing `farhelm_proto::text`) onto a **single plain-text
  line** (`R-8A7GJ`, preserving macOS Console/alert escaping, omitting stdout and environment contents). Leave
  historical `R-359X4` notices untouched.
- **Supervisor agent home probe (`R-JNRYZ`):** Keep `GroupChild::finish` / `Ended` unchanged (used by 7 callers with
  strict hard-cap semantics). Extend only `run_until_answered` / `Asked::Unanswered` (1 caller: `ask_profile_home`) to
  drain stderr past a small capture cap without failing an answered probe on `OutputOverCap`. When a probe fails to
  produce a usable answer, include the observed exit status (when available) and bounded, control-escaped stderr (never
  stdout) in the launch refusal sentinel alongside the existing reason and advice. Answered probes still ignore exit
  status.
- **Supervisor `BROWSER` refusal log (`R-RRG5H`, grounded in Decision #1 `R-BN9KY` "non-secret paths"):** Log Farhelm's
  own control-escaped executable path and which constraint or character caused omission in the local supervisor
  `tracing::warn!` log.
- **Managed credential file & Tensorlake SSH key OS I/O errors (`R-FXQYA`, `R-4FXJF`, `R-EWAC4`, `R-XJC7V`):** Preserve
  OS `io::Error` (error kind / errno, never file contents or private key bytes) on file
  open/read/write/remove/chmod/rename/spawn failures in `recipe_credentials.rs`, `github_token.rs` (switch to
  `std::fs::read` + `String::from_utf8` so OS I/O errors surface while invalid UTF-8 stays a fixed refusal),
  `credential_files.rs`, and `tensorlake/ssh_key.rs`. In `credential_delivery.rs::sync_over_connection`, propagate the
  supervisor's bounded, control-escaped `Error` reply instead of replacing it via `.map_err(|_| failed)?` (treating it
  as untrusted remote text per `R-BN9KY`/`R-07RYQ`, while keeping `settle_take_over`'s local take-over failure logs
  fixed per `R-VFXDK`). Keep authority, order-zero, empty, invalid-UTF-8, NUL, and malformed-content refusals fixed.
- **Specs & history:** Update `R-H3HCV`, `R-GNYSX`, `R-JNRYZ`, `R-RRG5H`, `R-FXQYA`, `R-4FXJF`, `R-EWAC4` and record
  `R-SMCM7` confirmations in `spec-lore/`.
- **Tests:** Cover single-line login-shell stderr refusal and non-hanging descendant stderr; unanswered home probe
  stderr/exit status without stdout and answered probe ignoring exit status; `BROWSER` log showing escaped path and
  cause; OS I/O error preservation vs fixed malformed-content/invalid-UTF-8 refusals in `github_token`,
  `recipe_credentials`, `credential_files`, `sync_over_connection` (plus `settle_take_over` fixed logs under `R-VFXDK`),
  and `ssh_key`.

### PR 4: Local helm storage logging, non-secret decode errors, HTTP diagnostics, and TODO removal

Touched areas: `crates/farhelm-helm/src/config_routes.rs`, `crates/farhelm-helm/src/store/config_bundle.rs`,
`crates/farhelm-helm/src/credentials.rs`, `crates/farhelm-helm/src/tensorlake/config.rs`,
`crates/farhelm-helm/src/tensorlake/mod.rs`, `crates/farhelm-helm/src/tensorlake/recipes.rs`,
`crates/farhelm-helm/src/tensorlake/http.rs`, `crates/farhelm-helm/src/tensorlake/api.rs`,
`crates/farhelm-helm/src/hosts.rs`, `crates/farhelm-helm/src/ntfy.rs`, `crates/farhelm-helm/src/store.rs`, `TODO.md`,
plus matching specs and `spec-lore/` history.

- **Local helm storage logging (`R-TD045`, `R-GTD84`):** Log actual SQLite / OS `io::Error` details (never stored secret
  values or raw secret-column JSON) via `tracing::warn!` on local storage failures in `config_routes.rs`,
  `credentials.rs`, `tensorlake/config.rs`, `tensorlake/mod.rs`, `ntfy.rs`, and schema migrations in `store.rs`. Keep
  HTTP 500 storage replies fixed text and keep untrusted config-bundle import refusals
  (`ConfigBundleError::Malformed`/`Invalid`) fixed sentences carrying no bundle values or bundle SQLite/decode
  diagnostics (`R-XQSR9`, `R-GTD84`).
- **Non-secret JSON decode diagnostics (`R-M6FBY`, `R-W991D`):** Return JSON decode diagnostics on
  `PUT /api/hosts/{id}/credentials`, recipe create/update requests, and undecodable stored recipe rows (all carry
  credential names/URLs only, never secret values). Keep secret-bearing request JSON rejections fixed (`R-TD045`,
  `R-BVBT7`, `R-8FS5D`).
- **Tensorlake & ntfy HTTP diagnostics (`R-KWMXF`, `R-PX0ES`, `R-XYM7C`, `R-CMWQX`):** Keep `notices` independent of
  `tensorlake` (do not import `tensorlake/http.rs` from `ntfy.rs`; keep small local helpers in each module reusing
  `anyhow::Error::new(error.without_url())` and `farhelm_proto::text::is_presentation_unsafe`, or place a tiny pure
  helper only in a module both already depend on).
  - Tensorlake: strip URLs (`without_url()`), mask the saved API key _before_ truncation, surface sanitized transport
    causes (DNS, TLS, connect, proxy, timeout) in logs and UI errors, and expand `MAX_ERROR_CHARS` from 300 to 512–1024
    chars.
  - ntfy (Option B): strip URLs and mask token, topic, and alert title in sanitized transport causes across both Send
    test and background logs; on **Send test** only, read non-success response bodies under a small byte cap and surface
    a bounded, control-escaped, token-and-topic-masked excerpt inline; keep background alert sends ignoring response
    bodies so `R-C4SMG` stays unchanged and session titles can never echo from server bodies into logs.
- **Specs, manifests, history, and TODO:** Update `R-TD045`, `R-M6FBY`, `R-W991D` (summary, heading, `Why`, and
  `enforced_by`), `R-KWMXF`, `R-PX0ES` and record `R-SMCM7` confirmations in `spec-lore/`. Add missing `depends`
  `"crates/farhelm-helm/src/session_list"` and `"crates/farhelm-proto"` to
  `crates/farhelm-helm/src/notices/CONTRACT.md`, and `"crates/farhelm-helm/src/credentials"` to
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md`. Remove the covered Immediate TODO entry from `TODO.md`.
- **Tests:** Verify local storage errors log SQLite/OS causes while `refusals_never_echo_bundle_values` stays green;
  non-secret recipe/host-cred decode diagnostics surface; Tensorlake/ntfy transport causes surface without
  URLs/keys/topics/titles; ntfy Send test shows bounded masked error bodies while background alert sends ignore bodies
  and keep `[TOKEN, TOPIC, TITLE]` absent from logs.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a `.git` file counts) has
a remote pointing at `github.com/scode/farhelm` (comparing host, owner, and repo across SSH and HTTPS). If it does not,
stop before writing anything (including any log) and tell the user to run from a Farhelm checkout. Never try an
enclosing checkout. Every repository file path in this goal file is relative to the checkout the executing session runs
in.

Right after verifying the checkout, invoke `agent-resumeable` with the absolute path of `log.md` inside the directory
printed by `cargo xtask records path plan/redaction-audit` (after claiming per `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed"). If `log.md` does not exist, this is a fresh start. If it exists,
read the entire log and `notes/`, cross-check against actual jj/Git state and open `plan/redaction-audit/*` PRs on
GitHub, and resume from where the prior session stopped per `plans/.agents/executing.md`, "Executing one plan"
(including the step 7 resume check). Always read the latest plan file and any `## Decisions` from `main@origin`
(`## Decisions` supersede the body). Log consequential implementation choices in the working log with a scannable
`DECISION` label and the alternatives considered.

### Resource watchdog

Right after the resume protocol and before any delegation, resolve `scripts/watchdog` beside the installed
`scode-build-goal` skill using `realpath` and run its Deno watchdog for the whole run. Put the status file at
`farhelm-plan-redaction-audit-watchdog.json` in the parent directory of the executing checkout (derived per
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

Before implementing a substantial departure from the outline (e.g., new shared framework, subsystem, protocol/schema
change, or repeated corrective review rounds on the same component), run a fresh-context reassessment at your own model
and effort (reusing a suitable independent checkpoint where available) with the original request, decisions, outline,
current diff, proposed departure, reason, simpler alternative ruled out, and a private findings file, using this
charter:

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
mid-stack or before delivery). Name bookmarks `plan/redaction-audit/<nn>-<short-name>`. Restructure fixes into the
owning PR (including resumed PRs) rather than stacking fixups on top. Follow root `AGENTS.md` ("Conventional Commits",
"Changelog fragments", "Tests and validation", "The live install is off-limits", "Agent scratch space"),
`.agents/test-authoring.md` (provide verbatim to test reviewers; never mutate test process environment variables),
`website/AGENTS.md` (do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`; an
optional pointer note in `website/docs-notes.d/` is fine for the `R-9AFPY` / `R-BN9KY` change if helpful), and never
hand-edit `plans/`. Run `python3 -B scripts/spec-for check` before pushing any PR that touches specs or manifests.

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
passes its required spec-compliance reviews and final step-11 whole-stack spec-compliance and user-facing text reviews,
removes the covered TODO entry in the last PR, and satisfies the latest `## Decisions` entry (if any). Delivering the
report (step 11) and closing (step 12) follow per `plans/.agents/executing.md`.

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`,
"Repeating a review". Any unlisted rule change requiring maintainer approval under `.agents/spec-compliance-review.md`,
"Rules that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary
code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9` — Product parts govern observable behavior; record every 2026-12-19
  maintainer confirmation in `spec-lore/` history and reconcile all detailed contracts and tests.
- `R-KT45S`, `R-R73TB`, `R-YNDD0`, `R-AC1JV`, `R-RJVZX`, `R-7NVTN` — Keep supervisor trust scoped to its host, explicit
  per-layer error mapping, structured stderr-only `tracing`, safe session IDs in logs, and no new startup sweeps or
  locks.
- `R-0GZCQ`, `R-X0VQ2`, `R-0T985`, `R-569FE`, `R-DCCV6`, `R-CZJE4`, `R-S4PS3`, `R-039HR`, `R-3EAYV`, `R-RCF9H`,
  `R-X654M`, `R-765KA` — Surface concrete actionable errors; preserve trust boundaries, fault model, UTF-8 path refusal,
  no vendor OAuth shipping, and outbound-connection inventory.
- `R-XYM7C` — Keep Tensorlake API requests redirect-free and retry-free; strip URLs and mask the API key before
  truncation so it never appears in ordinary replies, errors, or logs.
- `R-TJ3KT`, `R-C4SMG`, `R-FN3SH`, `R-YAFDH`, `R-12B3A`, `R-P1H0N`, `R-8FS5D`, `R-KHFA2`, `R-7YYNM`, `R-DGH04`,
  `R-4HTJ2`, `R-SS16D` — Keep ntfy redirect-free, token write-only, `PUT /api/ntfy-alerts` validation/JSON refusals
  fixed, waiting-policy logs title-free, and background alert sends body-free with `[token, topic, title]` absent from
  logs.
- `R-GTD84`, `R-XQSR9`, `R-YDKKK`, `R-YQD2C`, `R-KYHFQ`, `R-TV26A`, `R-DRTZS`, `R-CC2S1` — Keep config export/import
  desktop-only, default secret exclusion, mode `0600` on credential opt-in, HTTP 500 storage replies fixed text, and
  untrusted config-bundle import refusals fixed sentences carrying no bundle values or bundle SQLite/decode diagnostics.
- `R-XJC7V`, `R-0S9GY`, `R-DMAPJ`, `R-6NSQC`, `R-C7RGH`, `R-31RCP`, `R-KKHBA`, `R-M3X3G`, `R-KXZ37`, `R-DG6BQ`,
  `R-RAVMJ`, `R-QAZZH`, `R-DHQA5`, `R-MB905`, `R-BVBT7`, `R-RDVMT`, `R-1T7K3`, `R-BXTG1`, `R-CMWQX`, `R-Z8CBT`,
  `R-K9DPW`, `R-DCCVX` — Keep Tensorlake SSH key private (0600), non-regenerating, and free of key bytes in I/O errors;
  keep Tensorlake API key write-only and `/api/tensorlake` account JSON/validation refusals fixed.
- `R-07RYQ`, `R-ZTSHZ` — Escape invisible and direction-changing characters in every newly surfaced external/host text
  shown in the GUI (including accessible names); keep compared identities unambiguous.
- `R-2CQ24`, `R-4MRGE`, `R-Q11V7`, `R-6DKB4`, `R-R70J7`, `R-75P3H`, `R-2RE4K`, `R-QC2AG`, `R-NBT3T`, `R-AN2WP`,
  `R-MX8V1`, `R-PHRDP`, `R-RXWXY`, `R-QH4C2`, `R-DP4DG`, `R-D2FPQ`, `R-RXATZ`, `R-0RTR8`, `R-HPHZ9`, `R-PDQWA`,
  `R-1X954` — Preserve file permissions, copyable-command trust boundaries, transports, SSH options, loopback/auth
  guards, and client hardening.
- `R-SGMFC`, `R-S0XTZ`, `R-PY2WX`, `R-GZX6D`, `R-V5KSH`, `R-18MN3`, `R-WAPH7`, `R-9T0QR`, `R-1CMJN`, `R-W88EW`,
  `R-TEF1W`, `R-9RGY3`, `R-Q7XMP`, `R-MX1T3`, `R-V0EFW`, `R-REZPK`, `R-K0SBY`, `R-Q2R2Z`, `R-17698`, `R-V13MW`,
  `R-X5NMP`, `R-SWJ9D`, `R-8R68W`, `R-NNKM3`, `R-6F85B`, `R-2TYD7`, `R-6GT58`, `R-JSRGA`, `R-231M2`, `R-26B5T`,
  `R-3WMEJ`, `R-A4PAR` — Preserve SSH stderr caps and relay, askpass rendezvous, cancellation kill, sign-in freezes,
  `SessionLimitRefusal`, `umask 077` uploads, exclusion of `ssh -G` stdout, and isolation of post-question stderr from
  `automatic.rs` logs, persistent state, and agent replies.
- `R-4G1V6`, `R-52Y2H`, `R-4Z3DG`, `R-865TB`, `R-YR3Z7`, `R-JGYNP`, `R-2DMB9`, `R-3241S`, `R-GNY02`, `R-42X20`,
  `R-F1MV9`, `R-4NBG4`, `R-ZB1PF`, `R-2SZX8`, `R-FBY6W`, `R-0FYHC`, `R-VFXDK`, `R-HK5RP`, `R-GEKT5`, `R-NKVFJ`,
  `R-RACCN`, `R-5QXB1`, `R-17FTZ`, `R-3BGMC`, `R-QK8V7`, `R-B3HPR`, `R-2HNFA`, `R-AY2M8`, `R-PTR5G`, `R-WA32Z`,
  `R-D2WRD`, `R-C4P1G`, `R-Q5FB2`, `R-EAJ19`, `R-7TQEK`, `R-YRX91`, `R-T1DS6`, `R-H8X3D`, `R-5MTN3`, `R-KRECB`,
  `R-X423Y`, `R-NHFCJ`, `R-GS2BM`, `R-XT92Q`, `R-64NN4`, `R-ZT96Z`, `R-VY8PB`, `R-XAR5F`, `R-M2496` — Keep catalog
  secrets write-only, transient (`ResolvedEndpoint` without `Debug`/`Serialize`), `SecretText` `Debug`-masked,
  stdin-only launch credential injection, local take-over settlement failure logs fixed text (`R-VFXDK`), and
  secret-free delivery/validation state.
- `R-FV4SS`, `R-M94MJ`, `R-PZCF1`, `R-2CNX9`, `R-QXJ36`, `R-G3FTE`, `R-ARS4Z`, `R-8A4M7`, `R-CNTV1`, `R-CWJ7Q`,
  `R-XJNJ2`, `R-W0PQ8`, `R-RQ73C`, `R-HH78C`, `R-8HYVR` — Keep user-manager proxy output private, private build-proxy
  input, image proxy scrubbing, and Podman proof validation without leaking raw machine-ID/UID or proof digests.
- `R-8A7GJ`, `R-0Q0JE`, `R-FG4ZV`, `R-PH6ZJ`, `R-359X4`, `R-4XSVF`, `R-GX2M8`, `R-R41H3` — Keep pre-window desktop
  refusals on a single plain-text `farhelm-desktop: ...` stderr line (folding/escaping login-shell stderr), preserve the
  30-second lookup limit, and leave historical login PATH notices untouched.
- `R-T7RS3`, `R-158VX`, `R-0WZW2`, `R-9GVWJ`, `R-R2YMX`, `R-HWJTJ`, `R-1N0VC`, `R-SSCZG`, `R-ZVWEX`, `R-SQYV8`,
  `R-N26NZ`, `R-BCPHA`, `R-KG8T1`, `R-65KE4`, `R-BYMTZ`, `R-S89FH`, `R-EEXD3`, `R-BEPWX`, `R-DJAXT`, `R-3TB7V`,
  `R-QRTWV`, `R-XM628`, `R-C9DAM` — Keep unanswered Codex home probe failing as Error via sentinel without fallback,
  launch specs private, and `BROWSER` omission criteria intact.
- `R-RMDS0`, `R-TQG7C`, `R-R1PFW`, `R-S521F`, `R-G8KPB`, `R-P0WHH`, `R-DQY5W`, `R-6DFVM`, `R-VS22Y`, `R-HPPNW`,
  `R-85V5V`, `R-SCV1R`, `R-SKZ9H`, `R-NH767`, `R-ZE16Y`, `R-MBSGY`, `R-57E84`, `R-BZN5Z`, `R-CGPVE`, `R-QG53M`,
  `R-NBDPZ`, `R-7RRYK`, `R-9ZQ3Y`, `R-JPHQX`, `R-QSNZS`, `R-5YFKT`, `R-818J3`, `R-ZAXXN`, `R-D49ES`, `R-5J4XP`,
  `R-DS5H8`, `R-QXVS1`, `R-TXR86`, `R-C3KTG`, `R-07KG1`, `R-9ET1B`, `R-PYF94`, `R-8F135`, `R-WKWRY`, `R-MVW53`,
  `R-27A42` — Preserve agent CLI discovery/confinement boundaries, uniform non-connected session refusals,
  Hosts/settings UI rules, and crate/lint rules.

### Must change

#### Confirmed with maintainer on 2026-12-19 (use approved wording verbatim; record `R-SMCM7` confirmations in matching `spec-lore/` history files)

**PR 1**

1. **`R-BN9KY`** (`CONTRACT/global.md`):
   - Current summary: "A supervisor trusts its owning helm, not the reverse: the helm and GUI treat remote supervisor
     messages and agent-controlled output as untrusted, a remote host must not gain unauthorized execution or access to
     secrets on the helm's machine or another host through Farhelm, and redaction holds even against senders with local
     authority."
   - New summary: "A supervisor trusts its owning helm, not the reverse: the helm and GUI treat remote supervisor
     messages and agent-controlled output as untrusted, a remote host must not gain unauthorized execution or access to
     secrets on the helm's machine or another host through Farhelm, and Farhelm's secret-redaction promises hold even
     against senders with local authority without discarding ordinary operational error evidence."
   - New detail closing paragraph: "Secret-redaction promises for Farhelm-managed secrets (saved credentials, API keys,
     ntfy tokens and topics, SSH sign-in answers, and untrusted cross-boundary bundles or secret-bearing request bodies)
     remain requirements even where the sender already has local account authority. Those protections do not justify
     discarding ordinary operational error evidence — such as bounded, control-escaped command stderr and exit status on
     non-secret commands, OS I/O errors, local SQLite storage errors in logs, sanitized HTTP transport causes,
     structural parse error locations, or non-secret paths — out of hypothetical fear that an external program or user
     file might echo sensitive text; cross-session and agent-CLI disclosure boundaries still apply."

2. **`R-9242Z`** (`crates/farhelm-helm/src/client/INTERNALS.md`):
   - Current (after `host-connection-diagnostics.md`): "For a failed host connection, show interactive SSH's error text
     in the local GUI and Copy even after the first question. Use the same bounds and escaping as for other SSH errors.
     Keep this output out of logs, persistent state and agent replies. Continue discarding post-question output for
     other uses."
   - New: "For a failed interactive SSH sign-in (host connections and Add host, Setup, Update, or Uninstall preflights),
     show interactive SSH's error text and exit status in the local GUI (and Copy where offered) even after the first
     question. Use the same bounds and escaping as for other SSH errors. Keep post-question output out of logs
     (including automatic-update failure logs), persistent state, and agent replies."

3. **`R-9AFPY`** (`CONTRACT/hosts-connection.md`):
   - Keep `host-connection-diagnostics.md`'s approved summary verbatim ("Farhelm sends answers to SSH without saving,
     logging or adding them to diagnostics. If SSH itself prints an answer in its error text, that text can appear in
     the local GUI and in what the user copies. Farhelm does not keep answers to search for them in command output."),
     and add detail: "This applies to interactive SSH sign-in for both host connections and setup preflights (Add host,
     Setup, Update, and Uninstall); post-question SSH error text stays in local GUI display (and Copy where offered)
     only, never in logs, persistent state, or agent replies."

4. **`R-JP9V3`** (`CONTRACT/environments-recipes.md`):
   - Current summary: "A failed credential delivery leaves the connection usable, turns the host's status and mark amber
     (a blocking red phase keeps its red, R-X5SGW) with a sanitized reason, and retries only on next connection or
     replacement."
   - New summary: "A failed credential delivery leaves the connection usable, turns the host's status and mark amber (a
     blocking red phase keeps its red, R-X5SGW) with a bounded, control-escaped, secret-free reason, and retries only on
     next connection or replacement."
   - New detail opening sentence: "The reason shows in the host's details: non-secret preparation, check, and helper
     steps preserve bounded, control-escaped command stderr and exit status, and settings parse failures report the
     structural error kind and location without quoting file contents or secret values; steps that carry Farhelm-managed
     secret bytes never include those secret values."

5. **`R-JS8RW`** (`crates/farhelm-helm/src/credentials/CONTRACT.md`):
   - Current summary: "Read and parse failures of agent settings omit file contents and parser details, so tokens stay
     out of progress."
   - New summary: "Read failures of agent settings report bounded, control-escaped command stderr and exit status (never
     file contents); parse failures report the structural error kind and line/column without quoting file content or
     secret values."
   - New detail: "Read commands carry no Farhelm-supplied secret bytes on stdin and never print file contents on stderr.
     Parse diagnostics for ~/.claude.json, ~/.claude/settings.json and ~/.codex/config.toml may name the structural
     error kind and line/column (computed from byte spans for TOML rather than rendering toml_edit source snippets) but
     must never quote raw file contents or values."

6. **`R-4TX2C`** (`crates/farhelm-helm/src/credentials/CONTRACT.md`):
   - Current summary: "A replacement's `SavedCredential` reply acknowledges the committed metadata plus fixed per-host
     failure reasons; create returns the metadata directly."
   - New summary: "A replacement's `SavedCredential` reply acknowledges the committed metadata plus per-host failure
     reasons (including bounded non-secret command diagnostics, OS I/O errors or parser locations, never secret values
     or raw file content); create returns the metadata directly."

**PR 2**

7. **New rule beside `R-FV4SS`** (`crates/farhelm-helm/src/environment/INTERNALS.md`, mint new ID):
   - Current: no current rule.
   - New summary: "Raw user-manager environment output (`busctl` / `systemctl --user show-environment`) stays private;
     Podman probe, place, and build failures surface bounded, control-escaped command stderr, exit status, and
     OS/timeout errors with proxy URL userinfo/passwords (and any Farhelm-supplied secrets) masked, leaving `no_proxy`
     and unauthenticated proxy hosts readable."
   - New detail: "In `script_with_proxy` (on both non-zero exit and transport/timeout failure), mask the userinfo and
     password (when at least four characters) of every authenticated proxy URL passed to the script, plus any
     Farhelm-supplied secret, rather than masking `no_proxy`/`NO_PROXY` entries or unauthenticated proxy hostnames.
     Accepted gap: exact-string masking cannot catch a tool that prints a transformed credential (for example,
     percent-decoded). Verified place commands keep `R-M94MJ`'s and `R-PZCF1`'s proof rules and never include raw
     machine-ID/UID values or check/proof digests in errors."

**PR 3**

8. **`R-H3HCV`** (`crates/farhelm-desktop/INTERNALS.md`):
   - Current summary: "The app gives the interactive login shell 30 seconds. On timeout it sends SIGKILL to the shell's
     process group and reaps the shell in the background if needed. A lookup error, unusable PATH or timeout refuses
     startup before bootstrap through R-8A7GJ. The refusal gives the reason, remedy and, on timeout, the limit, without
     shell output or environment contents."
   - New summary: "The app gives the interactive login shell 30 seconds. On timeout it sends SIGKILL to the shell's
     process group and reaps the shell in the background if needed. A lookup error, unusable PATH or timeout refuses
     startup before bootstrap through R-8A7GJ. The refusal gives the reason, shell path, exit status and full OS spawn
     error when applicable, bounded single-line control-escaped stderr, remedy and, on timeout, the limit, without
     stdout or environment contents."
   - New detail closing sentence: "On failure the refusal may include the shell path, exit status, OS spawn io::Error
     and a bounded, control-escaped single-line excerpt of stderr (preserving R-8A7GJ's single-line stderr contract),
     while omitting stdout and environment contents."

9. **`R-JNRYZ`** (`crates/farhelm-supervisor/src/launch/CONTRACT.md`):
   - Current summary: "A profile's home probe runs the given argv with one request line on stdin, in the agent's
     directory and environment minus the session token and supervisor socket, as its own process group with stdout
     capped and one deadline; no usable answer refuses the launch through the sentinel, naming the agent, the reason and
     the probe's advice but never the probe's output, and writes no profile and no record (detail)."
   - New summary: "A profile's home probe runs the given argv with one request line on stdin, in the agent's directory
     and environment minus the session token and supervisor socket, as its own process group with stdout and stderr
     capped and one deadline; no usable answer refuses the launch through the sentinel, naming the agent, the reason,
     exit status when available, bounded control-escaped stderr (never stdout) and the probe's advice, and writes no
     profile and no record (detail)."
   - Detail updates: capture a bounded excerpt of stderr instead of discarding it; keep ignoring exit status when a
     usable answer line arrives while reporting observed exit status on an unanswered probe; include exit status and
     bounded, control-escaped stderr (never stdout) in the sentinel.

10. **`R-4FXJF`** (`crates/farhelm-supervisor/src/service/CONTRACT.md`):
    - Current summary: "`SyncCredentialFile` is full-authority and declared-helm only, serialized off the reader behind
      a monotonic delivering-connection fence (`CredentialFileReplaced`) and per-slot nonzero order
      (`CredentialFileBehind`), writing or removing only its slot atomically (0600) with fixed refusals and never
      logging or echoing content (detail)."
    - New summary: "`SyncCredentialFile` is full-authority and declared-helm only, serialized off the reader behind a
      monotonic delivering-connection fence (`CredentialFileReplaced`) and per-slot nonzero order
      (`CredentialFileBehind`), writing or removing only its slot atomically (0600), keeping authority and
      content-validation refusals fixed while reporting OS I/O errors on write/remove failures, and never logging or
      echoing content (detail)."
    - Detail update: replace "Every refusal is fixed text, and the log records only the I/O error, never the content
      (R-4Z3DG)." with "Authority, order-zero, and content-validation refusals are fixed text so credential content is
      never echoed; file write/remove I/O failures may include the OS I/O error (error kind / errno, never content) in
      both the log and the Error reply (R-4Z3DG)."

11. **`R-FXQYA`** (`crates/farhelm-supervisor/src/launch/CONTRACT.md`):
    - Current summary: "A missing credentials snapshot leaves the composed environment unchanged; a malformed one
      refuses the spawn with fixed diagnostics."
    - New summary: "A missing credentials snapshot leaves the composed environment unchanged; an unreadable one refuses
      the spawn with the OS I/O error (never file contents), and a malformed one refuses with fixed diagnostics."

12. **`R-EWAC4`** (`crates/SHARED/agent-credentials.md`):
    - Current summary: "The supervisor's token reader trims the file and rejects empty, NUL-containing or unreadable
      values with fixed errors; a missing file leaves the child environment ordinary."
    - New summary: "The supervisor's token reader trims the file, rejects an unreadable file with the OS I/O error
      (never file contents) and empty, NUL-containing or invalid-UTF-8 values with fixed errors; a missing file leaves
      the child environment ordinary."
    - Detail update: align detail with summary.

**PR 4**

13. **`R-TD045`** (`crates/farhelm-helm/src/credentials/CONTRACT.md`):
    - Current summary: "Credential decoder and database diagnostics never reach responses or logs; secret-bearing
      request types have no Debug, and the GUI and UI channel's generic commands omit request bodies from Debug."
    - New summary: "Credential JSON decoder diagnostics never reach responses or logs, and database diagnostics never
      reach HTTP responses; local helm logs may record SQLite/OS I/O errors without stored secret values. Secret-bearing
      request types have no Debug, and the GUI and UI channel's generic commands omit request bodies from Debug."
    - Detail update: specify that secret-bearing JSON decoder diagnostics stay out of responses and logs, HTTP 500
      storage responses stay fixed text, and local helm `tracing` logs may record SQLite/OS I/O errors without logging
      raw secret-column values.

14. **`R-M6FBY`** (`crates/farhelm-helm/src/credentials/CONTRACT.md`, detail):
    - Current detail sentence: "A body that does not decode (including an omitted identity) gets a fixed 400."
    - New detail sentence: "A body that does not decode (including an omitted identity) gets 400 with the JSON decode
      diagnostic, since the route carries only credential names and endpoint URLs, never secret values."

15. **`R-W991D`** (`crates/farhelm-proto/CONTRACT.md`):
    - Current summary: "An undecodable recipe request is refused with a fixed message, and an undecodable stored row
      fails the listing without quoting its content."
    - New summary: "An undecodable recipe request is refused 400 with its JSON decode diagnostic, and an undecodable
      stored row fails the listing with its decode diagnostic (recipes store credential names, never secret values)."
    - Detail update: rename heading from `### R-W991D: Undecodable recipes are never quoted` to
      `### R-W991D: Undecodable recipe diagnostics`, replace `Why: serde's diagnostic can quote submitted text.` with
      `Recipes store credential names and endpoint URLs, never secret values, so JSON decode diagnostics on write requests and stored rows are safe to surface.`,
      and update `enforced_by` when `an_unreadable_row_fails_the_listing_without_quoting_it` in
      `crates/farhelm-helm/src/tensorlake/recipes_tests.rs` is updated or renamed.

16. **`R-KWMXF`** (`crates/farhelm-helm/src/notices/INTERNALS.md`, Option B):
    - Current summary: "ntfy failure reasons are fixed words or an HTTP status; URLs are stripped from errors, cause
      chains never shown, and no diagnostic includes the topic, token or title."
    - New summary: "ntfy failure reasons carry a sanitized transport cause (URLs stripped) or an HTTP status, never
      including the topic, token or title; Send test also shows a bounded, token-and-topic-masked excerpt of an HTTP
      error response body inline, while background alert logs omit response bodies."
    - Detail update: align with summary (URLs stripped before use; transport causes sanitized and masked against token,
      topic, and alert title; Send test error bodies capped, control-escaped, and masked for token and topic).

17. **`R-PX0ES`** (`crates/farhelm-helm/src/notices/INTERNALS.md`, Option B):
    - Current summary: "Each ntfy HTTP request has a five-second timeout, no redirects and no retries, and its response
      body is ignored."
    - New summary: "Each ntfy HTTP request has a five-second timeout, no redirects and no retries; background alert
      sends ignore response bodies, and Send test reads non-success response bodies under a small byte cap for bounded
      masked inline display (R-KWMXF)."

#### Direct consequences of the settled behavior (no separate maintainer question needed)

- **PR 1 — `R-VH8QE`** (`crates/farhelm-helm/src/credentials/CONTRACT.md`): Replace "with the generic agent-settings
  read or install warning" with "with a warning naming that cause (symlink or non-regular file prevents seeding)", and
  drop the redundant immediate concurrent-edit retry (`R-17FTZ`) for symlink/non-regular destinations.
- **PR 3 — `R-GNYSX`** (`crates/farhelm-desktop/INTERNALS.md`, detail, paired with `R-H3HCV`): Replace "standard input,
  output and error on `/dev/null`" with stdin and stdout on `/dev/null` and bounded stderr capture via private temp file
  that cannot be held open by backgrounded descendants.
- **PR 3 — `R-RRG5H`** (`crates/farhelm-supervisor/src/launch/CONTRACT.md`, grounded in Decision #1 `R-BN9KY`
  "non-secret paths"): Replace "logging a generic reason without the path" / "does not expose the path" with logging the
  control-escaped executable path and which constraint or character caused rejection.
- **PR 4 — Manifest repairs:** Add `"crates/farhelm-helm/src/session_list"` and `"crates/farhelm-proto"` to `depends` in
  `crates/farhelm-helm/src/notices/CONTRACT.md`; add `"crates/farhelm-helm/src/credentials"` to `depends` in
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md`.

### Concerns

- **`R-3BX7G` (supervisor wire):** No wire schema, framing, hello, stream, or stored-launch format change
  (`SyncCredentialFile` keeps its wire shape and `SecretText` `Debug` masking; `R-EWAC4` and `R-4FXJF` co-change for OS
  I/O error text). `SshSignInOutcome` keeps its JSON wire shape in `farhelm-proto/src/ui_channel.rs` and only changes
  its `Debug` implementation.
- **`R-6D400` (terminal and agent host wire):** No.
- **`R-RDJKN` (release site and web):** No.
- **`R-ZM4W8` (persisted state):** No schema version bump, file format change, or changed default.
- **`R-QMPWJ` (running sessions):** No.
- **`R-C5698` (installer and updater layout):** No.
- **Disclosure / trust / credentials:** Yes (no new outbound connections, credential flows, destructive actions, sweeps,
  locks, or per-harness/per-provider branches) — opened `CONTRACT/global.md`, `CONTRACT/security.md`,
  `CONTRACT/hosts-connection.md`, `CONTRACT/environments-recipes.md`, `CONTRACT/environments-containers.md`,
  `CONTRACT/environments-credentials.md`, `CONTRACT/notifications-alerts.md`, `CONTRACT/open-url-and-tunnels.md`,
  `crates/SHARED/agent-credentials.md`, and all touched module specs.

## Release note

No release note needed.

## Decisions

### 2026-12-19: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-19 (claim 74ad9a).
>
> ### Startup PATH lookup: background jobs from login startup files can now be killed
>
> The landing monitor blocked this plan at landing. None of its four PRs has merged, and main holds none of its work.
>
> **What this is about.** When the desktop app starts, it runs your login shell once to learn your PATH. If that lookup
> fails, the app refuses to start. Before this plan the refusal only said that the lookup failed, and whatever the shell
> printed to its error output was thrown away. At planning you decided (decision 5) that the refusal should also show
> the shell's path, its exit status, any error starting it, and a short single-line excerpt of the shell's error output.
> The plan said to collect that excerpt in a private temporary file, the way the lookup already collects the PATH value,
> so that the lookup never waits on background jobs that keep the shell's output open.
>
> **What execution did instead.** The executor collected the error output through a pipe that the app reads only while
> the shell runs and closes as soon as the shell exits. It rejected the temporary file for this reason: a background job
> that your login startup files start during the lookup inherits the shell's error output, and if that job kept writing,
> the deleted temporary file would keep growing on disk for as long as the job lives.
>
> **The side effect nobody approved.** Closing that pipe changes what happens to such background jobs. Before this plan,
> their error output was discarded. Now, if a job started by your startup files during the app's lookup writes error
> output after the lookup shell has exited, the write fails, and by default the operating system kills the job. This can
> happen on every app start, not only when the lookup fails. It affects only jobs started by the app's own lookup shell,
> not shells you open in a terminal, and not daemons that send their own output elsewhere, as most do. Nobody knows how
> common an affected job is. The plan's spec text states this as an accepted limitation (rule R-GNYSX), and its design
> history entry presents it as something you confirmed. You did not; decision 5 covered only what the refusal shows.
>
> **Question.** Is it acceptable that a background job started from your login startup files during the app's PATH
> lookup can be killed if it later writes error output?
>
> 1. Accept it as built. Only the history entry is corrected. Risk: a user whose startup files start a long-lived job
>    that occasionally writes errors sees that job die after the app starts, with nothing pointing at the app.
> 2. Use the temporary file the plan described. Such jobs keep running, and their error output goes to a deleted file
>    whose disk space is freed only when the job exits. A job that writes a lot uses disk without limit for as long as
>    it lives.
> 3. Keep the pipe, and once the app has finished setting its PATH, keep reading it in the background and discard what
>    arrives until every job has closed it. Jobs behave as they did before this plan (their writes succeed and the
>    output is discarded), nothing grows on disk, and the lookup still never waits for them. Cost: a little more code,
>    and one idle background reader for as long as such a job lives. Nothing reads the pipe between the end of the
>    lookup and the point where the app has set its PATH (that step must run on a single thread). A job that writes more
>    than a small buffer in that short window pauses until reading resumes; it is not killed.
>
> All three options make the refusal show everything decision 5 asked for; they differ only in what happens to
> background jobs.
>
> Recommendation: option 3. It keeps the behavior users had before this plan and avoids both the killed job and the
> growing file.
>
> The landing review's other findings are small text and logging fixes that follow from decisions already made; they
> need no decision and will be listed in the answer.

The maintainer's answer:

### Answer from the landing monitor, on the maintainer's behalf

The landing monitor answered this block on the maintainer's behalf. The maintainer delegated every block that is not a
huge issue to it (`plans/.agents/landing.md`, "Answering blocks"). This one is not huge: the choice is reversible, no
user data is at risk, and no security guarantee changes. The call is recorded in TODO.md's "Plan decisions to revisit"
bucket. If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**Decision: option 3.** Background jobs started by the login startup files during the app's PATH lookup behave as they
did before this plan: their writes to error output succeed and the output is discarded. The lookup still never waits for
them, and nothing they write builds up on disk.

- Keep collecting the shell's error output through the pipe while the shell runs. The refusal keeps the same bounded,
  escaped single-line excerpt.
- Do not close the app's end of the pipe when the shell exits. Once the app has finished setting its PATH (the step that
  must run on a single thread), start one background reader that reads and discards until every holder has closed the
  pipe, then ends. A job that writes more than the pipe's small buffer before that reader starts pauses until reading
  resumes; that pause is accepted. When the lookup fails, the app refuses to start and exits, so it needs no reader.
- Add a test that pins this: a job the startup fixture puts in the background, which writes error output after the
  lookup has returned and the discarding reader has started, keeps running and its writes succeed.
- Rewrite the detail of the login-PATH rule (R-GNYSX) to describe this behavior, with no accepted broken-pipe or SIGPIPE
  limitation, and update the report's bullet about it.
- Replace the desktop design-history entry for this change with two entries. The first records the maintainer's
  confirmation of what a startup refusal shows (R-H3HCV): the shell path, exit status, OS spawn error and a bounded,
  escaped single-line stderr excerpt, with decision 5 of this plan as the source. The second (R-GNYSX) says it is not a
  maintainer confirmation. The landing monitor chose drain-and-discard on the maintainer's behalf on 2026-12-19, when it
  answered this plan's landing block. The rejected alternatives were a private temporary file, which a background job
  could grow without limit after it is deleted (R-CH45P), and closing the reader when the shell exits, which can kill
  such a job on its next write.

If this cannot be built as described, block again and say what stands in the way. Do not fall back to either rejected
alternative without an answer.

#### Other landing-review findings: fixes that need no decision

1. The credentials contract's summary line for keeping secrets out of diagnostics (R-TD045, in
   `crates/farhelm-helm/src/credentials/CONTRACT.md`) says decoder diagnostics on credential JSON never reach responses
   or logs. That contradicts the approved rule that a host credential choice that will not decode can show its text
   (R-M6FBY). Replace the summary line with: "R-TD045: Decoder diagnostics on secret-bearing credential JSON never reach
   responses or logs (host credential choices carry names and URLs only, R-M6FBY), and database diagnostics never reach
   HTTP responses; local helm logs may record SQLite/OS I/O errors without stored secret values. Secret-bearing request
   types have no Debug, and the GUI and UI channel's generic commands omit request bodies from Debug."
2. The host-connection summary line for SSH sign-in answers (R-9AFPY, in `CONTRACT/hosts-connection.md`) does not say
   where SSH's own error text, which can echo an answer, may not go. Its approved detail does. Replace the summary line
   with: "R-9AFPY: Farhelm sends answers to SSH without saving, logging or adding them to diagnostics. If SSH itself
   prints an answer in its error text, that text can appear in the local GUI and in what the user copies, but never in
   logs, persistent state or agent replies. Farhelm does not keep answers to search for them in command output."
3. The supervisor's warning when it cannot save an agent's model and effort choice (in
   `crates/farhelm-supervisor/src/service/ticker.rs`, which reached main after this plan's base) logs only the top-level
   message and drops the storage cause. This plan's change to the "errors explain their cause" rule (R-BN9KY) asks for
   the cause. Log the full error chain, as the plan's other storage warnings do (`error = %format!("{error:#}")`).

The landing found nothing else that blocks. Rebasing onto the current main needs one TODO.md merge: keep both sides.
