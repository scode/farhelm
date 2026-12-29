# Agent CLI pre-approval validation and spawn manual

Make five focused ergonomics fixes to the in-session agent CLI (`farhelm agent` and `farhelm spawn`), the wire error
classification for unconsented working restarts, and the helm's agent-request handlers so agents and users get the right
command spelling, realistic build-wait expectations, early pre-approval refusals for invalid folders and working
restarts, and CLI-native remedies instead of desktop-launcher terminology.

## Project identity and checkout check

This plan targets GitHub repository `scode/farhelm`. Run inside the nearest Git worktree or Jujutsu workspace containing
your working directory (a `.git` file counts as well as a `.git` directory; never fall back to an enclosing checkout).

Before doing anything else — including creating or touching any log file — verify that at least one remote of this
nearest checkout points at `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs with or
without `.git` all match). If it does not, stop immediately, write nothing, and report that the plan must run from a
checkout of `scode/farhelm`.

All repository file paths below are relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after the checkout check passes, invoke the `agent-resumeable` skill with the plan's working log: `log.md` in the
directory printed by `cargo xtask records path plan/agent-cli-ergonomics` (never beside the checkout; see
`plans/.agents/outside-files.md`, "Files outside the repository").

If that `log.md` already exists, read it in full and cross-check it against GitHub (open `plan/agent-cli-ergonomics/*`
PRs) and VCS state per `plans/.agents/executing.md`, "Executing one plan", step 7, before continuing. If it does not
exist, start fresh.

## Execution mode

Run in **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or lower reasoning effort
than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If
`scode-galaxy-brain` is already active when this run starts, stop it — this goal file is the express instruction to run
without it.

Same-model sub-agents at your own reasoning effort are allowed and encouraged whenever independent investigation or
implementation work can finish sooner without hurting quality (using separate worktrees or jj workspaces if concurrent
writers would collide, with you owning integration and the `jjstack` stack). Launch sub-agents natively when your
harness supports the required model, or through `$scode-harness-shellout` when it does not.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
questions and reports, the whole-stack spec-compliance review at step 11, and the holistic user-facing text review on
`gemini-4-neon` at `high` effort via Antigravity at step 11), plus the per-PR review gate and any scope reassessment
review below, are explicitly exempt from any delegation restriction and keep their specified models and charters.

## Goal and acceptance criteria

Resolve the five `user-experience-tweaks` findings below (all verified against current `main`; four are open and one is
partially addressed already):

1. **`agent-manual-never-spells-spawn-command.md` (partial remainder):** Current `main` already names `farhelm spawn`
   and `farhelm spawn --inherit-agent --cwd DIR` in the prose of `crates/farhelm/src/agent_instructions.rs`, but the
   generated `"Available CLI verbs (the source of truth for actions):"` list walks only `AgentCmd` and omits
   `farhelm spawn`.
   - Derive `farhelm spawn`'s usage line directly from `Cmd::Spawn`'s clap definition with the same hidden-flag
     exclusion (`--parent`, `--profile-id`, and `--confirm-yolo` never appear) and include it in the generated
     `"Available CLI verbs"` list printed by `farhelm agent instructions` and `farhelm agent help`.
   - Because `Cmd::Spawn`'s required `spawn_launch` group is declared `.multiple(true)` (allowing launch flags to
     combine, unlike `AgentCmd`'s exclusive required groups), render a multiple-choice required group differently from
     an exclusive `(a | b)` group — for example `(at least one of: --inherit-agent, --template <NAME>, ...)` (note that
     clap's `ArgGroup::is_multiple` takes `&mut self`, so clone the group; the manual prose already says never to
     combine launch flags with `--inherit-agent`). Inspect the rendered line and keep `R-YJM85`'s 52-character alignment
     rule intact.
   - Update `crates/farhelm/src/agent_instructions.rs` module docs (which currently state the verb list comes only from
     `AgentCmd`).
   - Pin the rendered `farhelm spawn` line (verifying launch flags are not presented as mutually exclusive `|`
     alternatives) and the exclusion of hidden spawn flags in `agent_instructions.rs` unit tests.
   - Update `R-0M53W` (summary, detail, and `enforced_by`) in `crates/farhelm/src/agent/CONTRACT.md`.
   - Remove `efforts/user-experience-tweaks/agent-manual-never-spells-spawn-command.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

2. **`recipe-create-silent-while-building.md` (open):** `relay_request` in `crates/farhelm/src/agent_client.rs` prints
   the same 9-minute `APPROVAL_NOTICE` after 2 seconds for every acting verb, even when creating a new sandbox or
   container for which Farhelm waits up to 30 more minutes after approval.
   - Keep the single 2-second local stderr notice (`APPROVAL_NOTICE_DELAY`, written fallibly via `print_notice` per
     `R-MCNT4`; no protocol or relay change).
   - Keep **two** notices (the existing `APPROVAL_NOTICE` plus one environment-aware notice), selected by a small pure
     predicate on `&farhelm_proto::AgentVerb` in `crates/farhelm/src/agent_client.rs`:
     - Use the environment-aware notice for `AgentVerb::CreateEnvironment { .. }`, `AgentVerb::Clone { host: None, .. }`
       (an ordinary fleet clone without `--host` is refused immediately), and
       `AgentVerb::Create { host: None, spawn: None, templates, .. }` when `!templates.is_empty()` (which may resolve to
       a recipe template on the helm).
     - Word that single environment-aware notice conditionally and accurately against `R-J2P84`, `R-GX2TV`, and
       `R-6Y7V6` (never promising unconditionally that a session will appear before approval or if a build fails, and
       stating the 30-minute cap as the wait limit rather than the build duration): tell the caller that Farhelm waits
       up to 9 minutes for approval, that if this creates a new sandbox or container Farhelm waits up to 30 more minutes
       for it after approval, and that if this command stops after approval the build continues — check
       `farhelm agent sessions` once it is built (or before retrying).
     - Keep `APPROVAL_NOTICE` unchanged for ordinary fleet `Create` (with `--host` or no templates), `farhelm spawn`,
       `Clone` with `--host`, and all other acting verbs.
     - Do **not** unify this predicate with `AgentVerb::may_launch_environment` (`crates/farhelm-proto/src/lib.rs`),
       which is deliberately true for every create, clone, and spawn to size the relay timeout; narrowing it would
       change that contract.
   - Update `APPROVAL_NOTICE`'s doc comment in `crates/farhelm/src/agent_client.rs` (which currently describes one text
     for every verb).
   - Add unit tests in `crates/farhelm/src/agent_client.rs` covering notice selection across all verb shapes (do not add
     a redundant 3-second-sleep process test in `crates/farhelm/tests/agent_cli.rs`, since
     `crates/farhelm/tests/spawn_cli.rs::a_slow_answer_prints_one_waiting_line_on_stderr` already proves the 2-second
     delay, single stderr line, and clean stdout).
   - Update `R-M5C5G` (`CONTRACT/agent-cli-approvals.md`) and `R-B227N` (`crates/SHARED/agent-relay.md`) with the exact
     texts under `## Spec compliance` (citing the new notice-selection unit test in `enforced_by`).
   - Remove `efforts/user-experience-tweaks/recipe-create-silent-while-building.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

3. **`agent-create-relative-folder-refused-late.md` (open):** `farhelm agent create --cwd ./api` (and `--cwd ~user`,
   `farhelm agent clone --cwd ./api`, a legacy relative-folder template, or `farhelm spawn --cwd ~user`) currently shows
   an approval card first and fails only after Allow with the supervisor's internal-phrasing error
   `"working directory is not absolute: ... (a relative path would resolve against the supervisor process, not the client)"`.
   - Extract the folder-spelling check from `check_template_save_values` in `crates/farhelm-proto/src/launcher.rs` into
     a small shared helper returning `Option<TemplateSaveIssue>` (accepting `/...`, `~`, or `~/...`, and returning
     `EmptyFolder`, `NamedHome`, or `RelativeFolder`; no new error type). Keep `check_template_save_values` and
     `check_template_shape` behavior unchanged (`R-V8RAK`, `R-A2R2Q`).
   - In `crates/farhelm-helm/src/agent_requests.rs`, validate the resolved folder spelling BEFORE any approval card (and
     before any target-host workspace-trust check, while keeping `confine_create` and `resolve_target` first per
     `R-P0J9P`) in:
     - `create_for_agent` (for ordinary non-checkout, non-environment creates, after `resolve_agent_create` and the
       managed-checkout / environment returns; this covers `farhelm spawn --cwd ~user` as well), and
     - `clone_for_agent` (for ordinary non-environment clones, right after choosing
       `request.cwd.unwrap_or(source.cwd)`).
   - Return `ErrorKind::InvalidRequest` reusing the existing `EmptyFolder`, `NamedHome`, and `RelativeFolder` remedies
     in `template_save_remedy` (`crates/farhelm-helm/src/agent_requests.rs`) — refining them in one shared helper if
     needed to clarify "on the target host" and avoiding blaming `--cwd` when `clone_for_agent` fell back to a bad
     folder stored on an old source session row (while still telling the caller to pass `--cwd` with an absolute path,
     `~`, or `~/path`). No special legacy-template-origin message is needed because the `--cwd` remedy already tells the
     caller how to override a legacy template. Cite `R-A9P49` in comments rather than restating it.
   - Keep existing behaviors intact: `farhelm spawn --cwd ./api` still resolves relative paths locally against the CLI
     process's working directory (`spawn_cwd`) before sending, and recipe launches (`--recipe` or recipe template) still
     go through `apply_template` and keep their recipe-specific `"--cwd must be the literal '~'..."` refusal
     (`R-9BKGJ`). Keep the supervisor's own `ensure_cwd_usable` check unchanged as the final host-side guard
     (`R-RASGT`).
   - Add helm unit tests in `crates/farhelm-helm/src/agent_requests.rs` verifying no approval card is shown and the
     actionable refusal is returned for `create --cwd ./api`, `create --cwd ~bob`, `clone --cwd ./api`, and a stored
     template with a relative folder.
   - Update `crates/farhelm-proto/src/launch/CONTRACT.md` manifest honesty: add `"R-A9P49"` and `"R-JH3ZF"` to
     `implements_rules` because the shared folder helper decides these rules for launches as well as template saves.
   - Update `R-K5YDV` (`CONTRACT/agent-cli-core.md`) with the exact text under `## Spec compliance`.
   - Remove `efforts/user-experience-tweaks/agent-create-relative-folder-refused-late.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

4. **`agent-restart-refusal-omits-stop-option.md` (open):** `farhelm agent restart` on a working session asks for
   approval first and then fails with the supervisor's generic client sentence
   `"... so confirm stopping it and send the restart again with that consent"`, without naming `--stop-if-running` and
   saying `"this session's agent"` (which reads like the caller's own session).
   - Add a typed wire variant `ErrorKind::RestartNeedsStopConsent` (serde `restart_needs_stop_consent`) in
     `crates/farhelm-proto/src/lib.rs`, following `ErrorKind::TakenOver` (`R-PSX9S`),
     `ErrorKind::DeleteNeedsUnconditional`, and `ErrorKind::DeleteNeedsForce` (`R-BE18C`) rather than matching an
     English sentence on `ErrorKind::Conflict` (`R-Y8JWQ`). Per `R-GHG95`, `R-62WE3`, and `R-Y8JWQ`, check at execution
     time whether the current `PROTOCOL_VERSION` has already shipped in a release tag: if it has shipped, bump
     `PROTOCOL_VERSION` by 1 (and update the pinned version assertion in `crates/farhelm-proto/src/lib.rs`); if it is
     still unshipped on `main`, `RestartNeedsStopConsent` may join it (or bump). Add a wire-spelling roundtrip test
     alongside the other `ErrorKind` tests.
   - Update `crates/farhelm-supervisor/src/service/core.rs::refuse_unconsented_stop_reading` to return
     `ErrorKind::RestartNeedsStopConsent` while keeping its exact existing refusal sentence unchanged so REST and GUI
     users read the exact same words. Update every test that asserts `ErrorKind::Conflict` for this refusal to assert
     `ErrorKind::RestartNeedsStopConsent`, and update any doc comment there that calls it a conflict (leaving message
     and process assertions intact):
     - `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`: the two tests around lines 6220 and 6390,
       and `restart_rechecks_background_work_at_close` (around line 6690);
     - `crates/farhelm-supervisor/src/service/core.rs`: `unconfirmed_restart_is_refused_only_while_the_agent_is_working`
       (around line 24460, plus its docstring);
     - `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`:
       `a_restart_without_consent_touches_no_program_of_a_working_host_agent` (around line 8317) and
       `a_restart_asks_again_for_consent_after_settling_earlier_starts` (around line 8394), plus their docstrings;
     - `crates/farhelm/tests/e2e/restart_with_resume.rs`:
       `restarting_a_working_session_without_consent_is_refused_and_kills_nothing` (around line 1026, plus its
       docstring);
     - `crates/farhelm/tests/e2e/restart_under_concurrency.rs`:
       `a_second_restart_cannot_reap_the_agent_the_first_one_just_launched` (around line 140);
     - `crates/farhelm/tests/e2e/host_relaunches.rs`: `assert_the_restarted_agent_is_found` (around line 1531, plus the
       docstring of `an_agent_restarted_after_the_restored_backup_is_found` around line 1573). Grep for any other
       `ErrorKind::Conflict` assertions on an unconsented Restart; leave Restart refusals for any other cause (damaged
       records, unreadable/foreign/unsettled hosts, non-resumable sessions) and Stop's own working refusal on
       `ErrorKind::Conflict`.
   - Add exhaustive arms for `ErrorKind::RestartNeedsStopConsent` in `crates/farhelm-supervisor/src/store.rs`
     (`error_kind_column` / `error_kind_from_column`, plus the roundtrip test) and map
     `ErrorKind::RestartNeedsStopConsent` to HTTP 409 (`axum::http::StatusCode::CONFLICT`) in both `helm_status` and
     `supervisor_reply_status` in `crates/farhelm-helm/src/lib.rs`, each in its own arm with its own reason (`R-CMWST`)
     — in `supervisor_reply_status`: the supervisor refuses to stop its own working session, clients only show the text,
     and a supervisor lying about it can only block a Restart on itself; add no marker or header (`R-YFS7C`) — so
     REST/GUI behavior is unchanged.
   - In `crates/farhelm-helm/src/agent_requests.rs::agent_restart`:
     - Read the full cached `SessionInfo` from `state.store.cached_session(target.host, &target.session_id)` instead of
       discarding everything except `.launch`. Keep comparing **only `.launch`** after approval (`R-QK3AE`) so status or
       activity changes while the card waits do not spuriously refuse the restart.
     - After `require_restartable_launch` and `check_launch_endpoint`, and BEFORE
       `authorize(ApprovalAction::Restart { .. })`: if
       `!stop_if_running && info.restart_offer == RestartOffer::Resume && info.reports_work()`, refuse immediately with
       `ErrorKind::Conflict` and CLI wording:
       `"the target session's agent is working; pass --stop-if-running to stop and restart it"`. Checking
       `info.restart_offer == RestartOffer::Resume` ensures a session that cannot resume (for example `NotCaptured`) is
       not falsely told to pass `--stop-if-running` (`R-0GZCQ`, `R-8J5JV`, `R-3XDE5`). Sessions whose listed status is
       idle, merely waiting without confirmed background work, `Unknown`, or ended continue without `--stop-if-running`
       (`R-CRBR1`, `R-ZHVGQ`).
     - If `do_restart_session` fails after approval with a supervisor-authored `ErrorKind::RestartNeedsStopConsent`
       while `!stop_if_running` (for example, the target started working while the approval card waited, or was listed
       as `Unknown` and turned out to be working on the host), translate that refusal to `SupervisorError::helm` with
       `ErrorKind::Conflict` and the same CLI message naming `--stop-if-running`. Record a brief comment at the
       translation citing `R-R73TB` explaining why this one supervisor refusal kind becomes the CLI `--stop-if-running`
       remedy and why all other errors pass through verbatim (`R-MBTTZ`).
   - Update `crates/farhelm/tests/e2e/direct_agents.rs` (around line 1068, where `farhelm agent restart` on a working
     session currently asserts `message.contains("confirm stopping it")`) to assert the new `--stop-if-running` refusal
     wording.
   - Add helm unit tests in `crates/farhelm-helm/src/agent_requests.rs` proving: (a) a cached resumable `Running`
     session and a cached resumable `Waiting` session with `has_background_work: true` are refused before any approval
     card naming `--stop-if-running`; (b) a cached `Running` session with `restart_offer: NotCaptured` is NOT refused
     with `--stop-if-running` before approval; (c) a late supervisor `ErrorKind::RestartNeedsStopConsent` refusal — even
     with different message text from the peer, proving the typed kind rather than English wording is the contract — on
     an initially `Idle` or `Unknown` session is translated on the agent path to name `--stop-if-running`; and (d) an
     `Idle`, merely-`Waiting`, or `Unknown` session without `--stop-if-running` still reaches approval and dispatch.
   - Add the new rule in `crates/farhelm-proto/CONTRACT.md` ("Session fields") and update `R-CRBR1`
     (`CONTRACT/agent-cli-core.md`), `R-K9R36` (`crates/farhelm/src/agent/CONTRACT.md`), `R-1QASV`
     (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), and `R-6DFVM` (`crates/SHARED/agent-relay.md`) with the
     exact texts under `## Spec compliance`.
   - Remove `efforts/user-experience-tweaks/agent-restart-refusal-omits-stop-option.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

5. **`command-refusals-use-launcher-words.md` (open):** Command-line launch and template-write refusals leak desktop
   launcher terms (`"and the launcher is on the agent launch kind"`, `"and the launcher is on the command launch kind"`,
   `"Choose one on the Agent tab."`, `"Choose it on the Agent tab."`) and do not name the right CLI option (such as
   `--permissions yolo` when someone passes `--agent claude --yolo`, or omitting `--command` / command flags or the
   command `--template` for a shell/direct agent). `--yolo`'s CLI `--help` also does not say it is for `--command`
   launches only.
   - Keep `TemplateRefusal`, `apply_template`, `check_template_shape`, and `command_agent_refusal` in
     `crates/farhelm-proto/src/launcher.rs` intact for desktop GUI callers so GUI code, GUI copy, and GUI tests remain
     completely untouched (do not add a field to `TemplateRefusal`, which is built by struct literal in `farhelm-gui`).
   - Hoist the two fixed kind-mismatch refusal strings in `crates/farhelm-proto/src/launcher.rs`
     (`"applies to an agent launch, and the launcher is on the command launch kind"` and
     `"applies to a command launch, and the launcher is on the agent launch kind"`) into two `pub const`s (e.g.,
     `AGENT_FIELD_ON_COMMAND_REASON` and `COMMAND_FIELD_ON_AGENT_REASON`), matching `CUSTOM_COMMAND_YOLO_REQUIRED` in
     the same file. Both `farhelm-proto` and `farhelm-helm` compile into the same binary and `TemplateRefusal` is never
     sent over any wire. Identify undeclarable command agents via the existing `pub fn command_agent_refusal(agent)`
     beside `refusal.field == "agent type"`.
   - Update `command_agent_refusal`'s doc comment in `crates/farhelm-proto/src/launcher.rs` (which currently says "One
     wording for every place that judges a command template's agent").
   - In `crates/farhelm-helm/src/agent_launch.rs`, map those three causes in both `flag_refusal` and `apply_templates`'s
     CLI error mapping to render natural, actionable CLI sentences without mentioning `"launcher"`, `"launch kind"`, or
     `"Agent tab"` (`R-0GZCQ`, `R-48XTJ`):
     - Determine the active agent as `edits.agent.or(state.harness)` (so an agent selected by an earlier template is
       respected as well as `--agent`).
     - Distinguish the two sources of a command launch separately: applied templates made it a command launch if the
       state produced by `apply_templates` (before applying `edits`) has `kind == Some(LauncherKind::Command)`; the
       request flags made it a command launch if `edits.command.is_some()`, since only `--command` sets the launch kind
       (`R-ACPZM`; `--yolo`, `--no-yolo`, and `--resume-command`/`--no-resume-command` alone never make a command
       launch). Both can be true. Never name an option the request did not pass (never tell the caller to leave out
       `--command` when `edits.command.is_none()`). Whenever the remedy tells the caller how to switch to a shell or
       agent launch, name everything that has to go: the command `--template` if the templates made it a command launch,
       `--command` if `edits.command.is_some()`, and any `--yolo`/`--no-yolo` or resume-command option that the request
       passed (since an agent launch refuses those too).
     - `--yolo` / `--no-yolo` on an agent launch: distinguish `--yolo` (`edits.yolo == Some(true)`) from `--no-yolo`
       (`edits.yolo == Some(false)`):
       - `--yolo`: `"--yolo is for --command launches; with --agent, use --permissions yolo"`, dropping the second
         clause when the known agent does not offer YOLO (`!agent.offers_permission(LaunchPermission::Yolo)`, which
         covers shells cleanly while keeping YOLO-only agents valid).
       - `--no-yolo`: `"--no-yolo is for --command launches; with --agent, choose a mode with --permissions"`, dropping
         the second clause when the known agent is a shell or YOLO-only
         (`agent.is_shell() || agent.offers_only_yolo()`). Do not hardcode an example like `--permissions guarded` that
         some multi-mode agents (such as Goose) refuse.
     - `--resume-command` / `--no-resume-command` on an agent launch: distinguish `--no-resume-command`
       (`edits.resume_command == Some(None)`) from `--resume-command` (`edits.resume_command == Some(Some(_))`) and
       state that it applies to `--command` launches, not `--agent` launches.
     - Agent-only flags (`--model`, `--effort`, `--permissions`, `--wrapper`) on a command launch:
       - When only `--command` made this a command launch (not the applied templates):
         `"{flag} is for --agent launches, not --command launches"`.
       - When applied templates made this a command launch (with or without `--command`): state that `{flag}` is for
         `--agent` launches while the applied template(s) make this a command launch, and suggest leaving out the
         command `--template` (and `--command` too if `edits.command.is_some()`).
     - Undeclarable `--agent` on a command launch (share the shell vs directly-integrated clause with template writes,
       mirroring `command_agent_refusal`'s two exhaustive branches using `is_shell()` and `!declarable_by_command()`):
       - Name every source that makes this a command launch plus any passed command-only option (`--command` if
         `edits.command.is_some()`, the command `--template` if applied templates chose the command launch, and any
         passed `--yolo`/`--no-yolo` or resume-command option) to start a shell session / agent launch.
     - Stacked template refusals (`apply_templates` in `agent_launch.rs`): replace the
       `"and the launcher is on the ... launch kind"` and `"Choose ... on the Agent tab"` suffixes with CLI-appropriate
       wording naming the template and field.
     - Use only exhaustive `LaunchHarness` capability methods (`is_shell()`, `declarable_by_command()`,
       `offers_only_yolo()`, `offers_permission(...)`, `display_name()`); never match specific harnesses (`R-48XTJ`).
   - In `crates/farhelm-helm/src/agent_requests.rs` (`write_template_for_agent` for `template create` and
     `template edit`):
     - **After** `check_template_save_values` reports no issues and **immediately before** `check_template_shape` (NOT
       beside the retired-agent check, which runs before `check_template_save_values` and would hide failing save-check
       fields in violation of `R-D3VJ6`), check for a command template (keeping `check_template_shape`'s own condition:
       `kind == Command` or `sets_command_fields()`, since no other template takes part here) whose agent
       `command_agent_refusal` refuses, and return CLI-native `InvalidRequest` wording (sharing the agent clause with
       `agent_launch.rs`, without mentioning `"the Agent tab"`):
       - On `template create`: say that shells / that directly integrated agent cannot be declared on a command
         template, and to leave out `--command`, `--yolo`/`--no-yolo`, and any resume-command option (naming only the
         ones passed or referring cleanly to the command options) to create a shell/agent template, or omit `--agent`.
       - On `template edit`: say that shells / that directly integrated agent cannot be declared on a command template,
         and to choose a supported `--agent` or edit the template in Templates (`R-4BFBR`). Offer
         `"leave out --agent to keep the saved one"` **only** when the request passed `--agent` and the saved template's
         own agent is absent or declarable (`R-0GZCQ`, `R-QWZHF`).
   - In `crates/farhelm/src/main.rs`, update the `--help` doc comments on `LaunchEditFlags::yolo` and
     `LaunchEditFlags::no_yolo` so they open by stating they are for `--command` launches (and `--yolo`'s help points
     `--agent` users to `--permissions yolo`).
   - Update pinned CLI tests (`crates/farhelm-helm/src/agent_launch.rs::refusals_name_the_template_or_flag_at_fault` and
     `crates/farhelm-helm/src/agent_requests.rs::agent_template_writes_refuse_an_undeclarable_command_agent_before_any_card`,
     updating its doc comment that currently says "in application's words" and extending it with a write that also has a
     relative folder to prove `R-D3VJ6` ordering reports the folder remedy first). Add concise unit tests covering:
     `--agent claude --yolo`, `--agent bash --yolo`, `--agent goose --no-yolo` (plus a check across `LaunchHarness::ALL`
     that any `--permissions` value recommended by a refusal is accepted by `offers_permission`), an agent template of a
     YOLO-only agent with `--no-yolo`, `--agent claude --resume-command`, `--command ... --yolo --agent bash`,
     `--command ... --yolo --agent antigravity-acp`, `--template <command template> --agent bash`,
     `--template <command template> --yolo --agent bash`, `--template <command template> --command ... --agent bash`,
     `--template <command template> --yolo --model ...`, stacked command/agent templates, and editing another field of a
     stored command template that already declares an undeclarable agent. Confirm all GUI template tests remain green
     unchanged.
   - Update `R-64YSH` (`CONTRACT/agent-cli-launch.md`) and `R-WKNSN`
     (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`, summary and the targeted detail sentence) with the exact
     texts under `## Spec compliance`.
   - Remove `efforts/user-experience-tweaks/command-refusals-use-launcher-words.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md`, AND remove this plan's `TODO.md` entry in this final code PR.

## Decisions already made

The following decisions were settled during triage and planning; do not silently reverse them:

- **Scope:** Keep changes strictly focused on the five verified findings above; drop out-of-scope polish and follow
  Product Council principles.
- **Single local stderr wait notice for environment builds:** Keep `recipe-create-silent-while-building.md` as an
  improved single 2-second stderr notice local to `crates/farhelm/src/agent_client.rs` because one local line is all the
  finding asks for and avoids adding streaming relay state (`R-7MK1E`, `R-M5C5G`, `R-B227N`).
- **Pre-card working-restart check uses cached `SessionInfo`; late refusal uses a typed `ErrorKind`:** Check
  `state.store.cached_session`'s `SessionInfo::reports_work()` alongside `info.restart_offer == RestartOffer::Resume`
  (matching the GUI's Restart question without adding a live `list_sessions` round trip), and use a typed
  `ErrorKind::RestartNeedsStopConsent` on the wire rather than matching an English sentence (`R-Y8JWQ`).
- **Shared validation with surface-appropriate wording:** Keep `TemplateRefusal`, `apply_template`,
  `check_template_shape`, and `command_agent_refusal` intact for GUI callers; hoist the two kind-mismatch strings in
  `farhelm-proto::launcher` into `pub const`s, reuse `command_agent_refusal`, and extract a shared folder-spelling
  helper returning `Option<TemplateSaveIssue>` so CLI refusals reuse the exact validation rules without duplicating them
  or touching the GUI crate.
- **Execution and review settings:** No-workhorse mode, with a single fresh-context reviewer on `opus` at `high` effort
  (Option 1) before finishing each PR.
- **Effort brief & docs boundaries:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched
  (do not edit `Status:`, direction, decisions, `## Review of ...`, or add new TODOs; reassess the effort in your
  delivery report). Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages"); no `website/docs-notes.d/` note is needed unless
  execution uncovers a non-obvious gotcha.

## Implementation outline and requirement sources

### Requirement sources

- **User requirements & settled triage decisions:** The five findings in `efforts/user-experience-tweaks/` assigned to
  this plan and the settled decisions under `## Decisions already made` above.
- **Binding repository constraints:**
  - `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and
    validation").
  - `INTERNALS.md` (`R-48XTJ`, `R-JF35D`, `R-Y8JWQ`, `R-R73TB`, `R-KT45S`, `R-S6GA7`, `R-STXSN`, `R-F64VS`).
  - `CONTRACT/global.md` (`R-0GZCQ`, `R-039HR`, `R-EF0DR`).
  - `CONTRACT/agent-cli-core.md` (`R-CRBR1`, `R-B9YFG`, `R-K5YDV`, `R-TFNEP`, `R-B77ZX`, `R-41NWD`, `R-96QQ9`).
  - `CONTRACT/agent-cli-approvals.md` (`R-M5C5G`, `R-RS4TZ`, `R-DKHMF`, `R-TFNPP`).
  - `CONTRACT/agent-cli-launch.md` (`R-64YSH`, `R-HVVWM`, `R-RWJSJ`, `R-YHNGN`, `R-3R2PJ`, `R-D3VJ6`, `R-4BFBR`,
    `R-BA5NJ`).
  - `CONTRACT/agent-cli-environments.md` (`R-003Z9`, `R-J2P84`, `R-6Y7V6`, `R-VZRF9`, `R-9BKGJ`, `R-PQX7A`).
  - `CONTRACT/launcher-flow.md` (`R-JH3ZF`, `R-A9P49`, `R-FEC0R`).
  - `CONTRACT/sessions-restart.md` (`R-ZHVGQ`, `R-2AHS7`, `R-3XDE5`, `R-S249S`).
  - `CONTRACT/destructive-consent.md` (`R-9BG71`, `R-SBZ3E`, `R-MSEN9`).
  - `CONTRACT/templates.md` (`R-V8RAK`, `R-94924`).
  - `crates/SHARED/agent-relay.md` (`R-7MK1E`, `R-B227N`, `R-6DFVM`, `R-VG710`, `R-KC3RE`).
  - `crates/farhelm-proto/CONTRACT.md` (`R-GHG95`, `R-BHMV9`, `R-5ED51`, `R-62WE3`, `R-AF6SM`, `R-SCEC9`, `R-8F034`,
    `R-36NEP`, `R-BE18C`, `R-PSX9S`).
  - `crates/farhelm/src/agent/CONTRACT.md` (`R-0M53W`, `R-25XFK`, `R-TMYWJ`, `R-MCNT4`, `R-K9R36`, `R-ZZXEG`) and
    `INTERNALS.md` (`R-YJM85`).
  - `crates/farhelm-helm/CONTRACT.md` (`R-YFS7C`) and `INTERNALS.md` (`R-CMWST`).
  - `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-PR742`, `R-BW23J`).
  - `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (`R-1QASV`, `R-ACPZM`, `R-QK3AE`, `R-MBTTZ`, `R-P0J9P`,
    `R-V6QWK`) and `INTERNALS.md` (`R-WKNSN`, `R-4DWBD`, `R-CRWGR`).
  - `crates/farhelm-proto/src/launch/CONTRACT.md` (`R-AZKKN`, `R-Q9RWS`, `R-A2R2Q`),
    `crates/farhelm-helm/src/launches/CONTRACT.md` (`R-MDN9D`), `crates/farhelm-supervisor/src/service/core/CONTRACT.md`
    (`R-8J5JV`, `R-KA324`, `R-RASGT`), `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (`R-BB0YW`,
    `R-RZ3CE`), and `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BQ832`).
  - `website/AGENTS.md` ("Regular changes do not edit docs pages").
  - `plans/AGENTS.md`, `plans/.agents/executing.md`, `.agents/spec-compliance-review.md`,
    `.agents/user-facing-text-review.md`, `.agents/test-evidence.md`, `.agents/validation.md`.
- **Planner-proposed implementation choices:**
  - Slice the work into three independent, reviewable PRs ordered by crate boundary (`crates/farhelm` CLI ->
    proto/supervisor/helm pre-card validation and typed restart refusal -> proto/helm/CLI launch-refusal wording).
  - Reuse a shared folder-spelling helper returning `Option<TemplateSaveIssue>` extracted from
    `check_template_save_values`, and reuse `template_save_remedy`'s three folder arms rather than duplicating checks or
    wording.
  - Use a typed `ErrorKind::RestartNeedsStopConsent` variant on the wire (matching `TakenOver` and the Delete consent
    kinds) instead of matching an English sentence across builds.
  - Hoist the two fixed kind-mismatch refusal strings in `farhelm-proto::launcher` into `pub const`s and reuse
    `command_agent_refusal` instead of adding a new type or field to `TemplateRefusal`.

### Existing mechanisms to reuse or generalize

- `crates/farhelm/src/agent_instructions.rs`: generalize the usage formatter inside `verb_lines` so both `AgentCmd`
  subcommands and `Cli::command()`'s `"spawn"` subcommand share hidden-flag exclusion and `MAX_USAGE_WIDTH` padding,
  while distinguishing `.is_multiple()` required groups from exclusive `(a | b)` groups.
- `crates/farhelm/src/agent_client.rs`: extend `relay_request`'s existing 2-second `APPROVAL_NOTICE_DELAY` /
  `print_notice` path with a small pure notice-selection helper on `&farhelm_proto::AgentVerb` (kept separate from
  `AgentVerb::may_launch_environment`).
- `crates/farhelm-proto/src/launcher.rs`: extract the existing folder-spelling check from `check_template_save_values`
  into a small shared helper returning `Option<TemplateSaveIssue>` used by `check_template_save_values`,
  `create_for_agent`, and `clone_for_agent`; hoist the two kind-mismatch strings into `pub const`s while keeping
  `TemplateRefusal`, `Display`, `apply_template`, `check_template_shape`, and `command_agent_refusal` intact for GUI
  callers.
- `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
  `crates/farhelm-supervisor/src/store.rs`, `crates/farhelm-helm/src/lib.rs`, and
  `crates/farhelm-helm/src/agent_requests.rs`: add `ErrorKind::RestartNeedsStopConsent`, reuse
  `SessionInfo::reports_work()` + `RestartOffer::Resume` in `agent_restart`, and translate the typed supervisor refusal
  following `agent_delete`'s pattern.
- `crates/farhelm-helm/src/agent_requests.rs`: reuse `template_save_remedy`'s folder arms for create/clone folder
  refusals, and place the undeclarable command agent check after `check_template_save_values` and immediately before
  `check_template_shape` (`R-D3VJ6`).

### PR slicing (3 PRs)

1. **`plan/agent-cli-ergonomics/01-spawn-manual-and-wait-notice`**
   - `crates/farhelm/src/agent_instructions.rs`: render `farhelm spawn` from `Cmd::Spawn` in the generated verb list
     with multiple-choice required-group formatting; update module docs; pin rendered line and hidden-flag exclusion in
     unit tests.
   - `crates/farhelm/src/agent_client.rs`: add one conditional environment-aware 2-second stderr wait notice selected by
     a small verb predicate (separate from `may_launch_environment`); update `APPROVAL_NOTICE` docs; add unit tests for
     all verb shapes.
   - Spec updates: `R-0M53W` (`crates/farhelm/src/agent/CONTRACT.md`, summary + detail + `enforced_by`), `R-M5C5G`
     (`CONTRACT/agent-cli-approvals.md`), `R-B227N` (`crates/SHARED/agent-relay.md`).
   - Effort bookkeeping: remove `efforts/user-experience-tweaks/agent-manual-never-spells-spawn-command.md`,
     `efforts/user-experience-tweaks/recipe-create-silent-while-building.md`, and their `INDEX.md` entries.
   - Changelog fragment under `releasing/changelog.d/`.

2. **`plan/agent-cli-ergonomics/02-pre-approval-cwd-and-restart`**
   - `crates/farhelm-proto/src/launcher.rs` & `crates/farhelm-helm/src/agent_requests.rs`: extract shared
     folder-spelling helper returning `Option<TemplateSaveIssue>`, reuse `template_save_remedy`'s folder wording, and
     refuse empty / `~user` / relative folders before approval in `create_for_agent` and `clone_for_agent`.
   - `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
     `crates/farhelm-supervisor/src/store.rs`, `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`,
     `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`, `crates/farhelm-helm/src/lib.rs`,
     `crates/farhelm-helm/src/agent_requests.rs`, `crates/farhelm/tests/e2e/direct_agents.rs`,
     `crates/farhelm/tests/e2e/restart_with_resume.rs`, `crates/farhelm/tests/e2e/restart_under_concurrency.rs`,
     `crates/farhelm/tests/e2e/host_relaunches.rs`: add `ErrorKind::RestartNeedsStopConsent` (bumping `PROTOCOL_VERSION`
     if the current version has shipped), map it to HTTP 409 in both `helm_status` and `supervisor_reply_status` (each
     in its own justified arm per `R-CMWST`, with no marker or header per `R-YFS7C`) and in supervisor `store.rs`,
     return it from `refuse_unconsented_stop_reading` (keeping the exact sentence), refuse cached resumable working
     sessions before approval in `agent_restart` naming `--stop-if-running` (while keeping post-approval comparison on
     `.launch` only), translate the late `RestartNeedsStopConsent` refusal to name `--stop-if-running` with an `R-R73TB`
     comment, and update every kind assertion item 4 lists and the CLI wording assertion in
     `crates/farhelm/tests/e2e/direct_agents.rs`.
   - Spec & manifest updates: add `"R-A9P49"` and `"R-JH3ZF"` to `implements_rules` in
     `crates/farhelm-proto/src/launch/CONTRACT.md`; add the new rule for `ErrorKind::RestartNeedsStopConsent` under
     "Session fields" in `crates/farhelm-proto/CONTRACT.md`; update `R-CRBR1` and `R-K5YDV`
     (`CONTRACT/agent-cli-core.md`), `R-K9R36` (`crates/farhelm/src/agent/CONTRACT.md`), `R-1QASV`
     (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), and `R-6DFVM` (`crates/SHARED/agent-relay.md`).
   - Effort bookkeeping: remove `efforts/user-experience-tweaks/agent-create-relative-folder-refused-late.md`,
     `efforts/user-experience-tweaks/agent-restart-refusal-omits-stop-option.md`, and their `INDEX.md` entries.
   - Changelog fragment under `releasing/changelog.d/`.

3. **`plan/agent-cli-ergonomics/03-cli-launch-refusal-wording`**
   - `crates/farhelm-proto/src/launcher.rs`: hoist the two kind-mismatch strings into `pub const`s without changing
     `TemplateRefusal` or GUI behavior; update `command_agent_refusal` docs.
   - `crates/farhelm-helm/src/agent_launch.rs` & `crates/farhelm-helm/src/agent_requests.rs`: format CLI-native remedies
     for mismatched launch-kind flags, stacked templates, and undeclarable command agents (distinguishing
     template-origin vs `--command`-origin command launches separately, handling both flag-origin and template-origin
     agents, checking undeclarable command agents in `write_template_for_agent` after `check_template_save_values` and
     before `check_template_shape`, and guarding `"leave out --agent to keep the saved one"` on `template edit` as item
     5 specifies); update pinned CLI tests and their doc comments, and add concise unit coverage.
   - `crates/farhelm/src/main.rs`: clarify `--yolo` and `--no-yolo` `--help` descriptions for `--command` vs `--agent`
     launches.
   - Spec updates: `R-64YSH` (`CONTRACT/agent-cli-launch.md`) and `R-WKNSN`
     (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`, summary + targeted detail sentence).
   - Effort & TODO bookkeeping: remove `efforts/user-experience-tweaks/command-refusals-use-launcher-words.md`, its
     `INDEX.md` entry, and this plan's `TODO.md` entry.
   - Changelog fragment under `releasing/changelog.d/`.

### Validation

Choose validation per `.agents/test-evidence.md` and `.agents/validation.md` (running slow Rust builds/tests on boats or
the SSH test worker when `cargo xtask records settings` gives this slot them, and recording every runtime test run
through `python3 scripts/record-test-run.py`):

- Targeted Rust unit and integration tests for `farhelm-proto`, `farhelm-supervisor` (`store` and `service::core`
  restart tests, direct-agent and terminal `host_terminals`), `farhelm-helm` (`lib` HTTP status mapping, `agent_launch`,
  `agent_requests`, `templates`), `farhelm` (`agent_instructions`, `agent_client`, `spawn_cli`), and the updated e2e
  tests in `crates/farhelm/tests/e2e/direct_agents.rs`, `restart_with_resume.rs`, `restart_under_concurrency.rs`, and
  `host_relaunches.rs` (plus GUI template tests confirming GUI wording did not drift).
- Structural checks: `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, `dprint check` on changed Markdown files, `cargo clippy` /
  `cargo fmt --check` on touched crates, and `python -B scripts/check-test-sleeps.py` (with the isolated interpreter
  from `docs/test-sleep-check.md`) since Rust tests are modified.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, introducing a relay protocol extension
for environment build progress, adding fields to `TemplateRefusal` that require GUI edits, a second copy of an existing
validator, or a generalization the outline did not plan), run a fresh-context review at your own model and effort with
the following charter verbatim. Supply the original request, decisions, outline, current diff, and proposed departure
(what changed, why it is necessary, and what simpler alternative was ruled out). Name a private findings file in your
scratch directory.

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

A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within
agreed scope: decide it after reassessment and log it as `DECISION`. Repeated corrective reviews of the same component
also trigger reassessing its necessity before another repair round. Give any same-model sub-agents bounded units within
the outline; unapproved new mechanisms are outside their task.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on top of the step-6 base (`main@origin`, or this plan's
  own open PRs on resume; never another plan's PRs).
- Name bookmarks `plan/agent-cli-ergonomics/<nn>-<short-name>` (`01-...`, `02-...`, `03-...`).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Keep PRs as drafts; never mark a PR ready and never merge.
- Do not rebase onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Restructure an earlier PR in this plan's stack if it needs a fix instead of stacking a correction commit on top.
- Never edit anything under `plans/`.

## Review gate

Before finishing each PR in the stack, run a **single fresh-context code reviewer on `opus` at `high` effort** (launched
natively when available or via `$scode-harness-shellout`; this is an explicit model and effort demand, not a unit to
route to another model). Supply the repo root (of the checkout you are running in), the PR's commit range or bookmark,
the acceptance criteria for that PR, and a private findings file in your scratch directory, along with this full
charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding in the owning PR before moving on. Remember `.agents/test-authoring.md` when reviewing
changed tests: supply its full text verbatim to the reviewer when the PR changes tests.

Do **not** run a spec-compliance review or user-facing text review per PR at step 8. Once the whole stack is complete at
`plans/.agents/executing.md`, "Executing one plan", step 11:

1. Run the whole-stack spec-compliance review once over `<stack-base>..<stack-tip>` per
   `.agents/spec-compliance-review.md` (sharded if `scripts/spec-for` splits it).
2. Because this stack changes user-visible CLI manual text, help text, wait notices, and refusal messages, run one
   holistic user-facing text review over `<stack-base>..<stack-tip>` on `gemini-4-neon` at `high` effort via Antigravity
   per `.agents/user-facing-text-review.md`. Fold accepted wording fixes back into their owning PRs and re-verify
   affected tests.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-agent-cli-ergonomics-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the `plan/agent-cli-ergonomics`
  record directory, per `plans/.agents/outside-files.md`). Pass `--path` for: the executing checkout root (added at run
  time), the user's home directory, the system temporary directory, the directory holding the status file, the executing
  session's own scratch directory (added at run time), and any worktree or build directory created later on another
  filesystem (restart the sampler with it added). Use the 60-second interval and default alert levels (filesystem under
  5 GiB free — or under a quarter of its size for one smaller than 20 GiB — or under 10% free while under 20 GiB; memory
  including any cgroup limit under 10% available while under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`; killing the sampler via its
  status-file `pid` reports an exit; `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals), then stop the throwaway runs.
- **Harness wiring:**
  - **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool and
    `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
    observer first, keeping both in step whenever either is restarted or re-armed, then run
    `watchdog check --status <file>`.
  - **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` as two
    separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
    acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, inspect its
    `stdout.log`, and re-arm both.
  - **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run the sampler as a plain
    background process, and run `watchdog check --status <file>` before every new workload launch and at natural
    boundaries (never poll on a timer or lengthen the interval). Missing `deno` is a dead monitor: pause launches until
    it is installed.
- **Acting and lifecycle:** An `ALERT`/`WORSE` or failing `check` pauses new launches until owned worktrees/caches or
  offending delegates are cleaned up and `check` passes (or logs a blocker if nothing owned can free enough). A
  `STALE`/`ERROR` or monitor exit pauses launches until monitoring is restored and `check` passes (stopping any hung
  sampler before restarting). Record monitor handles, paths, and mechanism in `log.md`; on resume, stop any still-fresh
  earlier sampler before starting yours and run `check` before the first launch. Stop owned monitors when the run ends.

## Decision logging and unattended fallback

Log major design decisions in `log.md` (in `plan/agent-cli-ergonomics`) as they happen, tagged with `DECISION`, naming
the alternatives considered and why the chosen path won.

This plan runs unattended. Never ask the maintainer anything in conversation — not a direct question, not a harness
question tool prompt, not an optional offer, and not a menu of next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope, log them as `DECISION`, and carry on. If you hit
a material scope expansion, a weakened guarantee, or an unlisted rule change that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), block via `plans/.agents/executing.md`,
"Executing one plan", step 10 (Blocking). Things to know and possible follow-ups go into the delivery report.

## Dependencies

None.

## Done criterion

The goal is complete when:

- Every PR in the linear stack exists as a draft PR on GitHub and has passed its `opus` `high` review gate,
- All five kept findings (`agent-manual-never-spells-spawn-command.md`, `recipe-create-silent-while-building.md`,
  `agent-create-relative-folder-refused-late.md`, `agent-restart-refusal-omits-stop-option.md`, and
  `command-refusals-use-launcher-words.md`) are removed from `efforts/user-experience-tweaks/` and its `INDEX.md`,
- This plan's `TODO.md` entry is removed in the last code PR,
- All spec and manifest edits listed in `## Spec compliance` are in their owning PRs and `scripts/spec-for check`
  passes, and
- Any `## Decisions` entry on this plan is satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `R-Y8JWQ` (`INTERNALS.md`): Choose the wire design on its merits and bump `PROTOCOL_VERSION` whenever `R-GHG95`,
  `R-BHMV9`, or `R-62WE3` require it; never distort a wire shape or match English prose to avoid bumping.
- `R-48XTJ` (`INTERNALS.md`): Use only exhaustive `LaunchHarness` capability methods (`is_shell()`,
  `declarable_by_command()`, `offers_only_yolo()`, `offers_permission(...)`, `display_name()`); never branch on
  individual harnesses in shared code.
- `R-R73TB`, `R-KT45S` (`INTERNALS.md`): Translate `ErrorKind::RestartNeedsStopConsent` on the agent path by explicit
  case-by-case reasoning recorded in a comment where the translation happens, adding no trust in a remote supervisor.
- `R-CMWST`, `R-YFS7C` (`crates/farhelm-helm/INTERNALS.md`, `crates/farhelm-helm/CONTRACT.md`): Map
  `ErrorKind::RestartNeedsStopConsent` in its own justified arm in `helm_status` and `supervisor_reply_status`, adding
  no client-steering marker or header.
- `R-S6GA7`, `R-F64VS` (`INTERNALS.md`): Keep approved environment builds helm-owned when the CLI command stops, and
  preserve maintainer-confirmed decisions (Restart still asks when confirmed work hides behind a waiting question).
- `R-JF35D`, `R-STXSN` (`INTERNALS.md`): Keep CLI flag and command names synchronized across code, manual, and specs;
  product parts govern observable behavior where a module rule disagrees.
- `R-0GZCQ`, `R-039HR`, `R-EF0DR` (`CONTRACT/global.md`): Every new CLI refusal names a concrete, actionable remedy that
  actually works for the request, target, and agent; refuse unsupported folder spellings clearly without rewriting them.
- `R-ZZXEG`, `R-A2BX8`, `R-ZD671`, `R-V6CP2`, `R-6W088` (`crates/farhelm/src/agent/CONTRACT.md`,
  `SHARED/running-sessions.md`): Preserve all accepted agent CLI commands, flags, aliases, and stdout/exit contracts
  that running sessions were taught.
- `R-25XFK`, `R-TMYWJ`, `R-96QQ9`, `R-YM73E`, `R-7XW7R`, `R-FTXSA`, `R-PZPBN` (`crates/farhelm/src/agent/CONTRACT.md`,
  `CONTRACT/agent-cli-core.md`): Preserve `farhelm spawn`'s grammar (combinable launch flags, `--cwd` requirement with
  `--inherit-agent`, local relative-path resolution in `spawn_cwd`, hidden `--parent`/`--profile-id`/`--confirm-yolo`
  exclusion, and helm-owned missing-flag checks).
- `R-TFNEP`, `R-B77ZX`, `R-41NWD`, `R-5T1E8`, `R-YJM85`, `R-ZJ8DX`, `R-ANJE2` (`CONTRACT/agent-cli-core.md`,
  `crates/farhelm/src/agent/INTERNALS.md`, `CONTRACT/agent-integration.md`): Keep `farhelm agent instructions` local,
  generated from clap, printed only on request, and aligned with the 52-character width cap.
- `R-MCNT4` (`crates/farhelm/src/agent/CONTRACT.md`): Keep stderr waiting notices written fallibly via `print_notice` so
  an unwritable stderr never fails an in-flight request.
- `R-7MK1E`, `R-VG710`, `R-J2P84`, `R-6Y7V6`, `R-003Z9`, `R-GX2TV` (`crates/SHARED/agent-relay.md`,
  `CONTRACT/agent-cli-environments.md`, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`): Keep the one-request /
  one-reply relay shape, 30-minute post-approval launch wait, and in-app progress intact; never promise in the waiting
  notice that a session exists before approval or if a build fails.
- `R-B9YFG`, `R-ZHVGQ`, `R-2AHS7`, `R-CYAAA`, `R-SCEC9`, `R-4ANQM`, `R-4MQ7F`, `R-12H9H`, `R-8F034`, `R-36NEP`,
  `R-9BG71`, `R-SBZ3E`, `R-MSEN9`, `R-PR742`, `R-DGZFS`, `R-BB0YW`, `R-RZ3CE`, `R-BQ832` (`CONTRACT/agent-cli-core.md`,
  `CONTRACT/sessions-restart.md`, `CONTRACT/session-status-row.md`, `crates/farhelm-proto/CONTRACT.md`,
  `CONTRACT/agent-integration.md`, `CONTRACT/destructive-consent.md`,
  `crates/farhelm-helm/src/session_list/CONTRACT.md`, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`,
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Judge working by `SessionInfo::reports_work()` (Running,
  or Waiting with confirmed background work; raw status, not blocked mark). Never require `--stop-if-running` for a
  session the helm's list shows as idle, merely waiting, or unknown, unless the supervisor finds it working at dispatch.
  Keep the supervisor's dispatch-time consent checks (before settle, at close, and on a recovered host) authoritative
  with nothing stopped on refusal; cached status may briefly lag (for example just after a restart, `R-DGZFS`, or while
  holding a prior working status during a provisional `unknown`, `R-PR742`).
- `R-3XDE5`, `R-S249S`, `R-8J5JV`, `R-BW23J`, `R-46TP5`, `R-1DHJ0`, `R-C34JG` (`CONTRACT/sessions-restart.md`,
  `CONTRACT/session-view.md`, `crates/farhelm-supervisor/src/service/core/CONTRACT.md`,
  `crates/farhelm-helm/src/session_list/CONTRACT.md`): Only refuse early for working consent when
  `info.restart_offer == RestartOffer::Resume`, so a session that cannot resume (including a withdrawn offer reading
  `not_captured`, `R-BW23J`) keeps its specific reason and is never told to pass `--stop-if-running`.
- `R-QK3AE`, `R-MBTTZ`, `R-KC3RE`, `R-V6QWK`, `R-C5P91`, `R-PQBQ7`, `R-D5TWK`, `R-KA324`, `R-4NHYT`, `R-JXQ38`
  (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`, `crates/SHARED/agent-relay.md`, `CONTRACT/harness-codex.md`,
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, `crates/gui/farhelm-gui/src/store/CONTRACT.md`): After
  reading the whole `SessionInfo`, keep comparing only `.launch` after approval; translate only a supervisor-authored
  `ErrorKind::RestartNeedsStopConsent` refusal on the agent path while REST/GUI keeps the same 409 status, text, and
  markers; keep goal consent separate from stop consent and keep goal inspection after command authorization.
- `R-RS4TZ`, `R-DKHMF`, `R-TFNPP`, `R-XC261` (`CONTRACT/agent-cli-approvals.md`): Keep approval requirements, deadlines,
  and rechecks unchanged. The folder check rejects only requests that cannot succeed; the restart check uses the helm's
  last listed status (matching the app's own Restart question) so it can briefly refuse a target that has just stopped
  working, and retrying works.
- `R-P0J9P`, `R-S521F`, `R-YJGVF`, `R-8WQ9G` (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`): Keep confinement
  refusals ahead of the folder check.
- `R-JH3ZF`, `R-A9P49`, `R-FEC0R`, `R-RASGT`, `R-06X43` (`CONTRACT/launcher-flow.md`,
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, `CONTRACT/checkouts.md`): Accept exactly `/...`, `~`, and
  `~/...` before pinning any canonical folder, keep the supervisor's `ensure_cwd_usable` as the final host-side guard,
  and keep ordinary clone defaulting to the source folder or `--cwd`.
- `R-VZRF9`, `R-9BKGJ`, `R-PQX7A`, `R-NEFS8`, `R-KEW1Q` (`CONTRACT/agent-cli-environments.md`): Keep recipe launches'
  literal `'~'` folder refusal and environment-clone `--host`/`--cwd`/key rules intact.
- `R-D3VJ6`, `R-MDN9D`, `R-4BFBR`, `R-CRWGR`, `R-HC4R4`, `R-QWZHF`, `R-WVMVV`, `R-ACPZM`, `R-4DWBD`, `R-HVVWM`,
  `R-RWJSJ`, `R-BA5NJ`, `R-YHNGN`, `R-3R2PJ`, `R-V8RAK`, `R-A2R2Q`, `R-AZKKN`, `R-Q9RWS`, `R-94924`, `R-4WMR6`,
  `R-GGHZ4`, `R-YMH1Y`, `R-TG9PR`, `R-XR5J9`, `R-MNKMN`, `R-8TXJ4`, `R-BJAP4`, `R-WQSFF`, `R-SN1KA`, `R-5F6PH`,
  `R-XJ5AA`, `R-B42JS`, `R-YA7TT` (`CONTRACT/agent-cli-launch.md`, `CONTRACT/templates.md`,
  `CONTRACT/session-creation.md`, `CONTRACT/launch-agent-options.md`, `CONTRACT/harness-custom.md`,
  `CONTRACT/harness-shells.md`, `CONTRACT/harness-cursor.md`, `CONTRACT/harness-grok.md`,
  `crates/farhelm-proto/src/launch/CONTRACT.md`, `crates/farhelm-helm/src/launches/CONTRACT.md`,
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, `crates/farhelm-helm/src/agent_requests/INTERNALS.md`): Only
  `--command` or a template makes a command launch (`R-ACPZM`); run `check_template_save_values` (naming every failing
  field) before checking undeclarable command agents; keep shared template validation rules, `resolve_launch_request`,
  YOLO folds and permission rules, retired-agent advice, and GUI wording intact; keep save-time folder checks out of the
  store's shape check so older templates stay exportable/importable/restorable; keep shells and directly integrated
  agents refused on command launches.
- `R-9XRNS`, `R-0Z7AZ`, `R-WAKXR`, `R-J2SY6`, `R-VQ08N`, `R-WN0VK` (`CONTRACT/agent-cli-launch.md`,
  `CONTRACT/session-creation.md`): Keep keyed retry matching, precondition failure handling, and digests unchanged.
- `R-GHG95`, `R-BHMV9`, `R-5ED51`, `R-62WE3`, `R-AF6SM`, `R-JS9B1`, `R-HECB1`, `R-0776A`
  (`crates/farhelm-proto/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`): Keep same-protocol builds interoperating
  and gate the new `ErrorKind` variant with a protocol bump if the current version has shipped.

### Must change

All edits below are routine alignments or wire-contract records that follow directly from the settled ergonomics fixes
(none changes a security boundary, fundamental cross-cutting principle, or approval-gated rule, so none needs the
maintainer):

- **`R-0M53W` (`crates/farhelm/src/agent/CONTRACT.md`)** — PR 1:
  - Current summary:
    `` `farhelm agent instructions` (alias `farhelm agent help`) prints the agent manual locally, its verb list generated from the `AgentCmd` clap definition the CLI parses with. ``
  - Planned summary:
    `` `farhelm agent instructions` (alias `farhelm agent help`) prints the agent manual locally, its verb list generated from the `AgentCmd` and `Cmd::Spawn` clap definitions the CLI parses with. ``
  - Detail: update `"the verb list comes from walking the same clap definition."` to
    `"the verb list comes from walking the same clap definitions."`, and add the new spawn rendering test to
    `enforced_by`.
- **`R-M5C5G` (`CONTRACT/agent-cli-approvals.md`)** — PR 1:
  - Current summary:
    `While it waits, the CLI says once on stderr, after a couple of seconds, that it is waiting for the user to approve in Farhelm.`
  - Planned summary:
    ``While it waits, the CLI says once on stderr, after a couple of seconds, that it is waiting for the user to approve in Farhelm. For a request that creates, or may create, a new sandbox or container, the line adds that Farhelm waits up to 30 more minutes for it after approval, that an approved build continues if the command stops, and to check `farhelm agent sessions` once it is built (or before retrying).``
  - `enforced_by`: add the new `agent_client.rs` notice-selection unit test.
- **`R-B227N` (`crates/SHARED/agent-relay.md`)** — PR 1:
  - Current summary:
    `The CLI has no deadline of its own and, for a verb that may wait for the user, prints once that it is waiting for the user after the request has waited two seconds.`
  - Planned summary:
    `The CLI has no deadline of its own and, for a verb that may wait for the user, prints R-M5C5G's one waiting line after the request has waited two seconds.`
  - Detail addition:
    `The CLI picks the line's wording from the verb alone. Only the helm knows whether a create's templates or a clone's source lead to a new environment (R-VG710), so for a create that names templates and no host, or a clone that names no host, the line says that one may be built.`
    Add the notice-selection unit test to `enforced_by`.
- **New rule in `crates/farhelm-proto/CONTRACT.md`, "Session fields" (executor mints ID)** — PR 2:
  - Current summary: no current rule.
  - Planned summary:
    `` `ErrorKind::RestartNeedsStopConsent` marks a Restart refused only because the target session's agent is working and the request did not permit stopping it (R-2AHS7), rather than a message-matched `Conflict`. The helm maps it to HTTP 409 for REST and GUI callers with the supervisor's text unchanged, and on the agent path turns it into a `Conflict` naming `--stop-if-running` (R-1QASV). ``
  - `enforced_by`: wire roundtrip test in `crates/farhelm-proto/src/lib.rs`, HTTP status mapping test in
    `crates/farhelm-helm/src/lib.rs`, supervisor `refuse_unconsented_stop_reading` tests, and the late-refusal helm test
    in `crates/farhelm-helm/src/agent_requests.rs`.
- **Manifest honesty (`crates/farhelm-proto/src/launch/CONTRACT.md`)** — PR 2:
  - Add `"R-A9P49"` and `"R-JH3ZF"` to `implements_rules` because the shared folder-spelling helper decides these rules
    for launches as well as template saves.
- **`R-CRBR1` (`CONTRACT/agent-cli-core.md`)** — PR 2:
  - Current summary:
    ``Agent restart needs an explicit `--session` target that can resume its conversation, and `--stop-if-running` when the target is working, including confirmed background work while Waiting.``
  - Planned summary:
    ``Agent restart needs an explicit `--session` target that can resume its conversation, and `--stop-if-running` when the target is working or the helm's last record of it says so, including confirmed background work while Waiting.``
  - Detail addition:
    `The helm refuses before any card when its last recorded status reads as working and the session offers Resume. It keeps a working status while the host's own reading is provisionally unknown (R-PR742), and its record can trail the host, so it may refuse a restart the supervisor would accept until the record catches up. Nothing is stopped. In every other case the supervisor's own check decides (R-2AHS7).`
    Add the new pre-card and late-refusal tests to `enforced_by`.
- **`R-K9R36` (`crates/farhelm/src/agent/CONTRACT.md`)** — PR 2:
  - Current summary:
    `... and forwards the caller's consent unchanged to the owning supervisor, which rechecks resumability and working state. The CLI never infers consent or grants permission to resume an active or unknown goal.`
  - Planned summary:
    ``... and forwards the caller's consent unchanged to the owning supervisor, which rechecks resumability and working state. Without `--stop-if-running` the helm refuses before any card if its session list shows a resumable target working. The CLI never infers consent or grants permission to resume an active or unknown goal.``
  - Detail addition:
    ``The helm's early refusal and its translation of the supervisor's later `ErrorKind::RestartNeedsStopConsent` refusal both name `--stop-if-running`. The early check uses the helm's cached row, which can briefly lag, for example just after a restart (R-DGZFS). It can refuse a restart the supervisor would have accepted, but never permits one.``
    Add the new helm restart tests to `enforced_by`.
- **`R-K5YDV` (`CONTRACT/agent-cli-core.md`)** — PR 2:
  - Current summary:
    `Create and clone preconditions are the helm's ordinary ones; the target supervisor's refusal of a directory that does not exist there is relayed verbatim, and an unreachable target is refused with its state named.`
  - Planned summary:
    ``Create and clone preconditions are the helm's ordinary ones. Unless the request creates a new sandbox or container, a folder that is not a full path, `~` or a path under `~/` is refused before any card. The target supervisor's refusal of a directory that does not exist there is relayed verbatim, and an unreachable target is refused with its state named.``
  - Detail addition:
    ``The refusal says how to spell the folder. `farhelm spawn` resolves an ordinary relative folder itself before sending, so only `~user` reaches this check from its `--cwd`. A new sandbox or container has its own folder rule (R-9BKGJ).``
    Add the new folder tests to `enforced_by`.
- **`R-1QASV` (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`)** — PR 2:
  - Current summary:
    `The four lifecycle verbs (rename, stop, restart, delete) and the two creating verbs (create, clone) go through the same helm functions as their REST routes, so shared refusals read exactly as in the UI and agent creates publish like the dialog's.`
  - Planned summary:
    ``The four lifecycle verbs (rename, stop, restart, delete) and the two creating verbs (create, clone) go through the same helm functions as their REST routes, so shared refusals read exactly as in the UI, except that a restart refused because the target is working names `--stop-if-running`, and agent creates publish like the dialog's.``
  - Detail addition:
    ``The one shared refusal reworded for the command line is the supervisor's `ErrorKind::RestartNeedsStopConsent`: its wording asks for a confirmation a command line cannot give (R-R73TB). Delete's override refusals change only their kind and keep the supervisor's words (R-BE18C). Checks the agent path makes before the shared operation (R-CRBR1 judged on the last listed status, R-K5YDV) have their own wording.``
    Add the late-refusal test to `enforced_by`.
- **`R-6DFVM` (`crates/SHARED/agent-relay.md`)** — PR 2:
  - Current summary:
    `The agent CLI escapes and caps a refusal before printing it: wording is the UI's, but bytes may be escaped and the tail cut.`
  - Planned summary:
    `The agent CLI escapes and caps a refusal before printing it: a shared operation's wording is the UI's except where R-1QASV says otherwise, but bytes may be escaped and the tail cut.`
  - Detail last sentence:
    `So a shared operation's wording is the UI's (exception: R-1QASV), while the bytes may be escaped and the tail cut.`
- **`R-64YSH` (`CONTRACT/agent-cli-launch.md`)** — PR 3:
  - Current summary:
    `CLI launches are validated exactly like GUI launches with the same field-naming refusals; remembered GUI defaults never fill a gap.`
  - Planned summary:
    `CLI launches are validated by the same rules as GUI launches. A refused flag or template is named in command-line terms, a template together with its field. Checks on the assembled launch keep the shared field names. Remembered GUI defaults never fill a gap.`
  - Detail: stays consistent with the new summary.
- **`R-WKNSN` (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`)** — PR 3:
  - Current summary:
    ``The helm applies the templates, then the flags, to an empty launcher using the same `apply_template` as the GUI, so the CLI and `tl:` agree. A flag refusal names the flag.``
  - Planned summary:
    ``The helm applies the templates, then the flags, to an empty launcher using the same `apply_template` as the GUI, so the CLI and `tl:` agree. A refused flag or template is named in command-line terms, not the GUI's launcher or tab terms.``
  - Detail edit: replace only the sentence beginning `"A flag refusal reads like"` with
    ``A flag refusal names the flag rather than an unnamed template. For wrong launch kind or an undeclarable command agent, the CLI uses the shared refusal constants and `command_agent_refusal` to phrase the refusal in command-line terms rather than GUI launcher or tab terms.``
    Keep the preceding sentences and the `"Why:"` paragraph intact.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** Yes. PR 2 adds `ErrorKind::RestartNeedsStopConsent` to
  `crates/farhelm-proto/src/lib.rs` (gating it with a `PROTOCOL_VERSION` bump if the current version has already shipped
  per `R-GHG95`, `R-62WE3`, and `R-Y8JWQ`). Opened `crates/farhelm-proto/CONTRACT.md` (`R-GHG95`, `R-BHMV9`, `R-62WE3`,
  `R-AF6SM`, `R-BE18C`, `R-PSX9S`) and `crates/SHARED/agent-relay.md` (`R-B227N`, `R-6DFVM`).
- **`R-6D400` (terminal and agent host wire):** No. Untouched.
- **`R-RDJKN` (release site and web):** No. Untouched.
- **`R-ZM4W8` (persisted state):** No. No database schema, file format, state-directory layout, or default changes (the
  exhaustive `store.rs` arm for `RestartNeedsStopConsent` is never persisted by create reservations).
- **`R-QMPWJ` (running sessions):** No, after checking `SHARED/running-sessions.md` (`R-6W088`). Every accepted CLI
  spelling agents were taught continues to work; relative and `~user` folders were already refused on the host.
- **`R-C5698` (installer and updater layout):** No. Untouched.
- **Path-independent — older/newer component compatibility:** Yes, as for `R-3BX7G`: adding a tagged `ErrorKind` variant
  follows `R-GHG95` and `R-62WE3`, so the hello refuses incompatible protocol versions (`R-AF6SM`).
- **Path-independent — restart survival / running session after update:** No.
- **Path-independent — installer/updater layout, Mac bundle, release site:** No.
- **Path-independent — CLI surface agents are taught, or what an agent sees in its terminal:** Yes. Opened
  `CONTRACT/agent-cli-core.md`, `CONTRACT/agent-cli-launch.md`, `CONTRACT/agent-cli-approvals.md`,
  `CONTRACT/agent-cli-environments.md`, `CONTRACT/launcher-flow.md`, `CONTRACT/templates.md`,
  `CONTRACT/sessions-restart.md`, `crates/SHARED/agent-relay.md`, `SHARED/running-sessions.md`,
  `crates/farhelm/src/agent/CONTRACT.md`, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`,
  `crates/farhelm-helm/src/agent_requests/INTERNALS.md`, and `crates/farhelm-proto/src/launch/CONTRACT.md`. No command,
  flag, or stdout contract is removed or renamed (`R-ZZXEG`, `R-JF35D`).
- **Path-independent — outbound connection, credential flow, trust decision, or destructive action:** No. Pre-card
  refusals reject invalid/unconsented requests earlier without weakening any approval or supervisor recheck.
- **Path-independent — per-harness or per-provider branch outside mapped places (`R-48XTJ`):** No. Uses only existing
  exhaustive capability methods on `LaunchHarness`.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Not applicable; this plan makes
  no changes to GUI controls, dialogs, or async UI operations, and environment builds legitimately run for minutes.

### Execution-time review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11 (never
per PR), and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up edits. Any unlisted
rule change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block (step 10). Verified local text and spec corrections close without restarting ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
