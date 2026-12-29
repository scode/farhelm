# Normalize prompt-file line endings, clarify second-supervisor refusal, and fix listing timeout advice

Fix three user-experience issues in the agent CLI and per-host supervisor: normalize Windows (`\r\n`) and bare `\r` line
endings when reading `--prompt-file` input so ordinary saved files are not rejected as control characters, refuse a
second `farhelm supervisor run` cleanly in one plain line without a misleading read-only warning or an obsolete
spec-file citation, and give timed-out read-only agent listings clear retry advice instead of warning about repeating a
harmless query.

**Executor effort estimate:** `Small` — three narrow, self-contained fixes across `crates/farhelm/src/main.rs`,
`crates/farhelm-supervisor/src/service/core.rs`, and `crates/farhelm-supervisor/src/service/agent_relay.rs`, with
targeted unit/integration tests, two routine spec alignments, and removing one stale allowlist entry in
`scripts/spec-for`, no protocol bump, and no GUI changes.

## Project identity and checkout check

This plan targets GitHub repository `scode/farhelm`. Run inside the nearest Git worktree or Jujutsu workspace containing
your working directory (a `.git` file counts as well as a `.git` or `.jj` directory; never fall back to an enclosing
checkout).

Before doing anything else — including creating or touching any log file — verify that at least one remote of that
nearest checkout points at `scode/farhelm`, comparing host, owner, and repository name (SSH and HTTPS URLs match, with
or without `.git`). If it does not, stop immediately, write nothing, and report that this plan must run from a checkout
of `scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after the checkout check passes, resolve the plan's working log by running
`cargo xtask records path plan/agent-cli-errors-and-help` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"): `log.md` in the directory that command prints is the working log (never beside the
checkout), and `notes/` beside it holds any handoff artifacts.

Invoke the `agent-resumeable` skill anchored at that `log.md` path. If `log.md` already exists or open
`plan/agent-cli-errors-and-help/*` PRs exist on GitHub, read the entire log, the open PRs, and any `## Decisions`
section in this plan file, cross-check against GitHub and VCS state per `plans/.agents/executing.md`, "Executing one
plan", step 7, and resume from where the earlier run left off. If neither exists, start fresh. Push records before every
GitHub-mutating step per `plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`,
"Executing one plan", step 9.

## Execution mode

Run in explicit **no-workhorse mode**:

- Do not send any unit of your own decomposition to a weaker model or a lower reasoning effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the express instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed when independent work can finish sooner without hurting quality, at
  your judgment. Concurrent writers that might conflict may run in separate Git worktrees or Jujutsu workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with explicit model
  and effort where supported, or use `$scode-harness-shellout` when a required model is not available natively.
- Exempt sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded under `## Review gate`;
  any scope reassessment runs at your own model and effort; and every sub-agent listed in `plans/AGENTS.md`, "Sub-agents
  this file requires" (the resume check, cold reads of Blocked questions and reports, the whole-stack spec-compliance
  review at step 11, and the step 11 holistic user-facing text review on `gemini-4-neon` at `high` effort via
  Antigravity) is exempt from any delegation ban and never routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog so memory and disk stay monitored for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-agent-cli-errors-and-help-watchdog.json` in the parent directory of
  the executing checkout, derived per `scode-build-goal`, "Placing the files" — never inside the
  `plan/agent-cli-errors-and-help` record directory (`plans/.agents/outside-files.md`, "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the status file, your session scratch directory
  (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created later on another filesystem (restart
  the sampler with it added; a removed path is measured at its nearest existing parent). Sample every 60 seconds with
  default alert thresholds (filesystem under 5 GiB free — or under a quarter of its size for one smaller than 20 GiB —
  or under 10% free while under 20 GiB; memory, including any cgroup limit, under 10% available while under 4 GiB).
- **Verification:** In each session, before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing the sampler via the
  `pid` in its status file reports an exit, and `--stall-after 2` with an observer armed first delivers `STALE` within
  two sample intervals. Stop the throwaway runs afterward.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool first and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  both in step whenever either is re-armed or restarted (stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`). An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit` (load `skillette` and follow that entry), then run
  `watchdog check --status <file>`. On observer exit 10, acknowledge and arm a fresh observer; on `STALE`, also stop the
  hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, arm a fresh sampler, and run
  `watchdog check --status <file>`. Stop owned runs only through their handles. (`codex exec` uses the fallback below.)
- **Acting and lifecycle:** On `ALERT`, `WORSE`, or a failing `check` for a resource shortage, pause new launches, clean
  up owned worktrees/caches or wait for/stop the offending workload, and resume only once `check` passes (or log a
  blocker if nothing owned can free enough). On `STALE`, `ERROR`, a monitor exit, or a failed heartbeat/source check,
  pause launches until monitoring is restored and `check` passes, stopping any hung sampler first so two never write the
  same status file. If the harness has neither delivery mechanism or verification fails, log that in `log.md`, run
  `watchdog sample` as a plain background process, and run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries (never poll on a timer or lengthen the interval; missing `deno` is a dead monitor
  pausing launches). Record monitor handles, watched paths, and delivery mechanism in `log.md`; on resume, stop any
  still-fresh earlier sampler before starting yours and run `check` before the first launch. Stop owned monitors when
  the run ends.

## Goal and acceptance criteria

Resolve the three verified open findings from `efforts/user-experience-tweaks/` below:

1. **Normalize Windows and bare-CR line endings when reading `--prompt-file` (`crlf-prompt-file-refused-misleadingly.md`
   — PR 1):**
   - In `crates/farhelm/src/main.rs::read_initial_prompt` (shared by `spawn`, `agent create`, `agent template create`,
     `agent template edit`, and — via `read_agent_prompt` — `agent prompt`), keep the existing raw 64 KiB read bound
     (`TEMPLATE_FIELDS_CAP + 1` bytes before UTF-8 decoding, `R-HTJXG`, `R-GB5BP`), then convert `\r\n` and bare `\r`
     line endings to `\n` (`let text = text.replace("\r\n", "\n").replace('\r', "\n");`) before passing `&text` to
     `parse_initial_prompt`. Cite `R-HTJXG` in the local comment rather than restating the contract, and update
     `read_initial_prompt`'s first docstring paragraph so it states that line endings are converted (`R-HTJXG`) and that
     approval and any create retry digest see the converted text (never a path that could change while waiting).
   - Because `resolve_prompt_files` populates `edits.prompt` (and `AgentCmd::Prompt::prompt`) once after clap parsing
     and before dialing, the approval card (`R-2Q33Z`), create/template/prompt request, and keyed retry digest
     (`R-9XRNS`, `R-SCFE9`, `R-452P4`) all receive the exact normalized text.
   - Leave `parse_initial_prompt` (inline `--prompt`), `farhelm_proto::launcher::check_initial_prompt`, and the
     `--prompt-file` CLI `--help` text unchanged so wire validation and inline `--prompt` continue refusing `\r` and all
     other non-newline/non-tab control characters (`R-HTJXG`).
   - Update tests and their docstrings without duplicating existing oversized-file, whitespace-only, or
     inline-`--prompt` coverage:
     - In `crates/farhelm/src/main.rs::prompt_files_are_read_after_the_command_line_parses` (which already loops over
       all five `--prompt-file` verbs), put `\r\n` and a bare `\r` in its file and verify they normalize to `\n` (not
       `\n\n`) across all five verbs; also verify that a `--prompt-file` containing another control character (such as
       `\x1b`) is still refused. Add a sentence after the docstring's first paragraph stating that on each of those
       verbs a `\r\n` and a bare `\r` in the file each become one `\n`, and another control character is still refused
       (`R-HTJXG`).
     - In `crates/farhelm/tests/agent_cli.rs::create_initial_prompt_reads_literal_file_and_stdin_text`, write CRLF line
       endings to the file shared by `--prompt-file <file>` and `--prompt-file -` (stdin) while keeping `--prompt` on
       literal `\n` text, proving both file and stdin normalize to `\n` on the wire while
       `initial_prompt_flags_refuse_controls_conflicts_and_oversized_files` continues pinning oversized files and inline
       `--prompt "carriage\rreturn"`. Update the test docstring to state that tabs and leading hyphens stay intact and
       the file and stdin cases hold Windows line endings that must reach the wire as plain newlines (`R-HTJXG`).
   - Update `R-HTJXG` (`CONTRACT/agent-cli-launch.md`) with the exact text and `enforced_by` under `## Spec compliance`
     (leaving `R-GB5BP` unchanged; `R-GB5BP` governs when the file is read).
   - Remove `efforts/user-experience-tweaks/crlf-prompt-file-refused-misleadingly.md` and its bullet in
     `efforts/user-experience-tweaks/INDEX.md`, computing the updated `Agent commands` count from the file at execution
     time, in PR 1.

2. **Refuse a second `farhelm supervisor run` cleanly without read-only noise or a spec-file citation
   (`second-supervisor-refusal-cites-spec-file.md` — PR 2):**
   - In `crates/farhelm-supervisor/src/service/core.rs`, add one small helper `already_running_error(state_dir: &Path)`
     returning:
     `"Farhelm is already running on this machine ({}), so there is nothing to start. If this host shows as unreachable, check its connection in the Farhelm app."`
     (one single line with no embedded `\n`, no obsolete spec-file citation, keeping `"already running"` and the state
     directory path so `R-99TQH`, `R-WEQAE`, `R-S2AWK`, `R-0GZCQ`, and existing `"already running"` assertions stay
     satisfied).
   - In `Supervisor::new_claiming` (`crates/farhelm-supervisor/src/service/core.rs`): when `ownership.is_none()` and
     `claim.is_some()` (the `service::run` / `farhelm supervisor run` path, which always proceeds straight to `serve()`
     and cannot serve read-only), return `Err(already_running_error(&state_dir))` immediately before emitting the
     `"another supervisor holds this state directory; starting read-only ..."` warning and before opening
     `supervisor.db` read-only. Keep the `warn!` and read-only claimless construction intact when `claim.is_none()` so
     in-process claimless-reader tests (such as
     `connection.rs::supervisor_hello_reports_the_owners_identity_to_a_claimless_reader`) continue working unchanged.
   - In `Supervisor::serve` (`crates/farhelm-supervisor/src/service/core.rs`), replace the bail that cites the retired
     root spec file with `return Err(already_running_error(&self.state_dir));`.
   - Remove the `crates/farhelm-supervisor/src/service/core.rs` entry from `OLD_CITATION_ALLOWLIST` in
     `scripts/spec-for`, since the line it excuses is gone, and run `python3 -B scripts/test-spec-for.py`.
   - Remove the now-unreachable `if sup.ownership.is_none() { return stopped.map(|()| None); }` branch and its comment
     near the end of `serve_until_stopped` (its only constructor call passes `Some(&claim)`). Update the
     `StateDirOwnership::claim` (both its `Ok(None)` paragraph and its concurrent-drop race sentence
     `"this caller starts read-only"` -> `"this caller gets Ok(None)"`), `StateDirOwnership::claim_waiting`,
     `Supervisor::new_claiming` ownership, and `Supervisor::host_identity` doc comments to state that
     `farhelm supervisor run` (`claim.is_some()`) is refused during construction while constructors without a claim slot
     (`claim.is_none()`, the in-process harnesses) still continue read-only (keeping past-tense historical accounts
     intact).
   - Do not alter `StateDirOwnership::claim_waiting_observed`'s lock-wait timeout message or `StateDirOwnership`'s lock
     acquisition semantics (`R-7NVTN`, `R-SKQ6W`).
   - Update `a_second_serve_on_the_same_state_dir_is_refused` in `crates/farhelm-supervisor/src/service/core.rs` to pin
     that the refusal mentions `"already running"`, points to the Farhelm app, contains no newline, and does not mention
     `"SPEC"` (assert on that literal: `spec-for check` rejects the retired root spec's file name anywhere in this file,
     test strings and comments included).
   - Add a unit test in `crates/farhelm-supervisor/src/service/core.rs` that actually reaches the early return in
     `new_claiming`: hold `supervisor.lock` through a separate file handle (`hold_state_dir_lock`) with a stand-in
     listener that completes the hello (`stand_in_holder` / `end_stand_in_holder`, as in
     `a_waiting_claim_does_not_wait_for_a_holder_that_says_hello`), then call `new_for_startup_claiming` with an empty
     `ClaimSlot` (a second in-process `Supervisor` shares the process claim registry and would bypass the early return).
     Assert the single-line refusal (contains `"already running"`, points to the Farhelm app, contains no `\n`, omits
     `"SPEC"`) and assert that no `supervisor.db` was created in the state directory. Confirm during execution that the
     test fails if the early return is removed. Confirm
     `crates/farhelm/tests/e2e/session_lifecycle.rs::serve_refuses_a_second_supervisor_but_replaces_a_stale_socket`
     passes unchanged. Also avoid the bare retired root spec file name in PR 2's changelog fragment and any new
     comments.
   - Remove `efforts/user-experience-tweaks/second-supervisor-refusal-cites-spec-file.md` and its bullet in
     `efforts/user-experience-tweaks/INDEX.md` in PR 2.

3. **Give timed-out read-only agent listings retry-safe advice instead of a repeat warning
   (`listing-timeout-warns-against-harmless-retry.md` — PR 2):**
   - In `crates/farhelm-supervisor/src/service/agent_relay.rs`, keep `let mutating = request.is_mutating();` as the
     single classification of mutating verbs (`R-AHEN3`). Add one private `fn is_listing(verb: &AgentVerb) -> bool` with
     an exhaustive match (no `_` arm) that returns `true` for `Hosts`, `Sessions`, `Agents`, and `Templates` and `false`
     for every other variant (each named explicitly). Compute both `mutating` and `listing` in `HelmLink::upcall` before
     `request` moves into the `Frame`, and pass `listing` alongside `answer` and `mutating` to `answer_budget_expired`.
   - In `answer_budget_expired`:
     - When `listing` is `true`, return early with `ErrorKind::Timeout` and:
       `"Farhelm did not answer within {answer:?}; nothing was changed — make sure its computer is awake, {AGENT_UNAVAILABLE_REMEDY}"`
       This reuses `farhelm_proto::AGENT_UNAVAILABLE_REMEDY` (already imported in `agent_relay.rs`), keeps
       `"did not answer within"` (matched by `relay_agent_request`'s `warn!` branch and the e2e test), never claims
       delivery (`R-56C4C`), states that nothing was changed, and omits `"a retry may or may not repeat the request"`.
     - When `listing` is `false`, keep the existing `ErrorKind::Timeout` logic unchanged: non-mutating verbs (`OpenUrl`,
       `Notify`) keep the existing neutral unknown-delivery sentence
       (`"the request was queued for delivery to the helm and it did not answer within {answer:?}; it may or may not have reached the helm, and if it did the helm may still be working — so a retry may or may not repeat the request"`)
       because repeating `OpenUrl` can open a browser page twice (`R-8K281`) and repeating `Notify` can send a blocked
       alert again (`R-QDESX`, `R-0880Z`), while mutating verbs (`mutating == true`) append
       `AGENT_MUTATION_UNKNOWN_REMEDY` (`R-AHEN3`, `R-66SF7`).
   - Keep `is_listing` private to `crates/farhelm-supervisor/src/service/agent_relay.rs` (do not touch
     `crates/farhelm-proto/src/lib.rs`). Update both `HelmLink::upcall`'s doc comment and `answer_budget_expired`'s doc
     comment to reflect the read-only listing wording, citing `R-56C4C` instead of restating it (and never calling
     `Notify` an "acting verb", which means `may_wait_for_user` in `crates/SHARED/agent-relay.md`, `R-657YV`,
     `R-1CJPZ`).
   - Add unit test `an_unanswered_listing_says_nothing_changed_and_other_verbs_keep_the_doubt` in
     `crates/farhelm-supervisor/src/service/agent_relay.rs` calling `is_listing` and `answer_budget_expired` directly
     across the four listings (`Hosts`, `Sessions`, `Agents`, `Templates`), `Notify`, `OpenUrl`, and a mutating verb:
     verify `ErrorKind::Timeout` and `"did not answer within"` for all; verify listings contain `"nothing was changed"`
     and `AGENT_UNAVAILABLE_REMEDY` and omit `"may or may not repeat"`; verify `Notify` and `OpenUrl` omit
     `"nothing was changed"` and keep `"may or may not repeat"`; and verify across every tested verb that
     `AGENT_MUTATION_UNKNOWN_REMEDY` appears if and only if `verb.is_mutating()` is true.
   - In `crates/farhelm/tests/e2e/agent_relay.rs::a_helm_that_never_answers_times_the_request_out`, update the docstring
     sentence that currently claims `"the request WAS delivered"` to:
     `` `Timeout` rather than `Unavailable` because the request was queued and may have reached the helm (R-56C4C). A listing changes nothing, so its message still says that trying again is safe. ``
     and assert that `message` contains `"nothing was changed"` in addition to `"did not answer"`.
   - Update `R-56C4C` (`crates/SHARED/agent-relay.md`, summary, detail, and `enforced_by`) with the exact text under
     `## Spec compliance`.
   - Remove `efforts/user-experience-tweaks/listing-timeout-warns-against-harmless-retry.md`, its bullet (and updated
     `Agent commands` count, computed from the file) in `efforts/user-experience-tweaks/INDEX.md`, AND this plan's
     `TODO.md` entry in PR 2.

## Decisions already made

The following decisions were settled during triage and planning; do not silently reverse them:

- **Prompt-file normalization boundary:** Normalize `\r\n` and bare `\r` to `\n` only in `read_initial_prompt`
  (`crates/farhelm/src/main.rs`) after enforcing the raw 64 KiB read cap and UTF-8 decoding. Leave inline `--prompt`,
  `farhelm_proto::launcher::check_initial_prompt`, and `--prompt-file` `--help` text unchanged so wire/API validation
  and existing inline-flag tests keep their exact contract. Keep the one-line replacement local to `main.rs` rather than
  sharing `farhelm-gui`'s private helper through a common crate.
- **Second-supervisor refusal boundary:** Gate the early fail-fast refusal in `Supervisor::new_claiming` strictly on
  `claim.is_some()` (the `farhelm supervisor run` path via `service::run`), preserving claimless read-only construction
  for test constructors (`claim.is_none()`), remove the dead `sup.ownership.is_none()` branch in `serve_until_stopped`,
  and share one single-line `already_running_error` helper with `Supervisor::serve` so `R-99TQH` and `R-WEQAE` remain
  satisfied.
- **Listing timeout boundary:** Keep `AgentVerb::is_mutating` as the single classification of mutating verbs (`R-AHEN3`)
  and add one private exhaustive `is_listing` predicate in `agent_relay.rs` so only truly read-only listings (`Hosts`,
  `Sessions`, `Agents`, `Templates`) claim `"nothing was changed"` while `OpenUrl` and `Notify` keep repeat-uncertainty
  wording. Reuse `AGENT_UNAVAILABLE_REMEDY` in the listing message, keep `ErrorKind::Timeout` and
  `"did not answer within"`, and never claim delivery (`R-56C4C`).
- **Execution and review settings:** Explicit no-workhorse mode, with a single fresh-context reviewer on `gpt-6.3-astra`
  at `medium` reasoning effort (Option 4, general charter, no skill) before finishing each PR.
- **Effort brief and docs boundaries:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md`
  untouched for plan review (do not edit `Status:`, direction, decisions, `## Review of ...`, or add new TODOs; reassess
  the effort in your delivery report). Do not edit user-facing docs pages under `website/src/content/docs/` or
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"); leave an optional factual note
  in `website/docs-notes.d/` only if execution uncovers a non-obvious gotcha.

## Implementation outline and requirement sources

### Requirement sources

- **User requirements and settled triage decisions:** The three findings in `efforts/user-experience-tweaks/` assigned
  to this plan and the decisions recorded under `## Decisions already made`.
- **Binding repository constraints:**
  - `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and
    validation").
  - `INTERNALS.md` (`R-STXSN`, `R-JF35D`, `R-7NVTN`, `R-YNDD0`, `R-AC1JV`, `R-QMPWJ`).
  - `CONTRACT/global.md` (`R-S2AWK`, `R-0GZCQ`, `R-039HR`, `R-EF0DR`).
  - `CONTRACT/agent-cli-core.md` (`R-JWP00`, `R-5T1E8`).
  - `CONTRACT/agent-cli-approvals.md` (`R-1CJPZ`, `R-RNE2D`).
  - `CONTRACT/agent-cli-launch.md` (`R-CJ1T5`, `R-HTJXG`, `R-2Q33Z`, `R-9XRNS`, `R-452P4`).
  - `CONTRACT/durability-and-upgrades.md` (`R-5519D`, `R-7H7DZ`).
  - `CONTRACT/hosts-supported-setup.md` (`R-FNKWQ`, `R-HNJRC`).
  - `CONTRACT/notifications-alerts.md` (`R-0880Z`).
  - `SHARED/running-sessions.md` (`R-A2BX8`, `R-ZD671`).
  - `crates/SHARED/agent-relay.md` (`R-7MK1E`, `R-8K281`, `R-56C4C`, `R-JMKA8`, `R-PR9D0`, `R-87DJZ`, `R-657YV`,
    `R-B227N`, `R-AHEN3`, `R-66SF7`, `R-MBTTZ`, `R-QDESX`).
  - `crates/INTERNALS.md` (`R-FXRS8`), `crates/farhelm/CONTRACT.md` (`R-99TQH`), `crates/farhelm/src/agent/CONTRACT.md`
    (`R-GB5BP`, `R-M4ZPY`, `R-WB4DB`, `R-T5BK9`, `R-ZZXEG`), `crates/farhelm-desktop/INTERNALS.md` (`R-WEQAE`),
    `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (`R-SCFE9`),
    `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`R-SKQ6W`, `R-AR07K`),
    `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md` (`R-5ZC3K`), and
    `crates/farhelm-supervisor/src/store/CONTRACT.md` (`R-NCDCD`, `R-J3J0B`).
  - `website/AGENTS.md` ("Regular changes do not edit docs pages").
  - `plans/AGENTS.md`, `plans/.agents/executing.md`, `.agents/spec-compliance-review.md`,
    `.agents/user-facing-text-review.md`, `.agents/test-evidence.md`, `.agents/validation.md`,
    `.agents/test-authoring.md`.
- **Planner-proposed implementation choices:**
  - Slice the work into two focused PRs by crate boundary: PR 1 in `crates/farhelm` (`--prompt-file` CRLF
    normalization), PR 2 in `crates/farhelm-supervisor` (second-supervisor refusal, its stale `OLD_CITATION_ALLOWLIST`
    cleanup in `scripts/spec-for`, and read-only listing timeout).
  - Normalize `\r\n` and `\r` inline in `crates/farhelm/src/main.rs::read_initial_prompt` rather than altering
    `farhelm-proto` wire validation or exporting a shared helper for one line of standard-library code.
  - Share one `already_running_error` helper between `Supervisor::new_claiming` (when `claim.is_some()`) and
    `Supervisor::serve` instead of duplicating the refusal string or breaking claimless test constructors.
  - Keep `fn is_listing(verb: &AgentVerb) -> bool` private to `crates/farhelm-supervisor/src/service/agent_relay.rs`
    alongside `request.is_mutating()`, leaving `crates/farhelm-proto/src/lib.rs` untouched and reusing
    `AGENT_UNAVAILABLE_REMEDY`.

### Existing mechanisms to reuse

- `crates/farhelm/src/main.rs::read_initial_prompt` and `resolve_prompt_files`: single entry point already shared by all
  five `--prompt-file` verbs (including `read_agent_prompt` for `agent prompt`).
- `crates/farhelm-supervisor/src/service/core.rs::Supervisor::new_claiming` (`claim: Option<&ClaimSlot>`) and
  `Supervisor::serve`: existing distinction between `service::run` (`claim.is_some()`) and in-process test constructors
  (`claim.is_none()`), plus existing `hold_state_dir_lock` and `stand_in_holder` test fixtures.
- `crates/farhelm-supervisor/src/service/agent_relay.rs::answer_budget_expired`, `AgentVerb::is_mutating`, and
  `farhelm_proto::AGENT_UNAVAILABLE_REMEDY`: single site generating relay answer-budget timeout replies and existing
  shared classification and remedy constant.

### PR slicing (2 PRs)

1. **`plan/agent-cli-errors-and-help/01-crlf-prompt-files`**
   - `crates/farhelm/src/main.rs`: normalize `\r\n` and bare `\r` to `\n` in `read_initial_prompt` after the raw 64 KiB
     read bound and UTF-8 decoding (with a brief comment citing `R-HTJXG` and updated docstring); update
     `prompt_files_are_read_after_the_command_line_parses` (and its docstring) to verify `\r\n` and bare `\r`
     normalization across all five verbs plus refusal of another control character (such as `\x1b`).
   - `crates/farhelm/tests/agent_cli.rs`: feed CRLF line endings to the file and stdin cases of
     `create_initial_prompt_reads_literal_file_and_stdin_text` (and update its docstring) while keeping literal
     `--prompt` and `initial_prompt_flags_refuse_controls_conflicts_and_oversized_files` intact.
   - Spec update: `R-HTJXG` (`CONTRACT/agent-cli-launch.md`, summary, detail, and `enforced_by`).
   - Effort bookkeeping: remove `efforts/user-experience-tweaks/crlf-prompt-file-refused-misleadingly.md` and update
     `efforts/user-experience-tweaks/INDEX.md` (computing the `Agent commands` count from the file).
   - Changelog fragment under `releasing/changelog.d/`.

2. **`plan/agent-cli-errors-and-help/02-supervisor-refusal-and-listing-timeout`**
   - `crates/farhelm-supervisor/src/service/core.rs`: add `already_running_error`; return it early in `new_claiming`
     when `claim.is_some() && ownership.is_none()` before the read-only warning and store open; reuse it in `serve`;
     delete the unreachable `if sup.ownership.is_none()` guard and its comment in `serve_until_stopped`; update
     `StateDirOwnership::claim`, `StateDirOwnership::claim_waiting`, `new_claiming` ownership, and
     `Supervisor::host_identity` doc comments; update `a_second_serve_on_the_same_state_dir_is_refused` (asserting
     `!contains("SPEC")`); add the `hold_state_dir_lock` + `stand_in_holder` + empty `ClaimSlot` unit test for
     `new_for_startup_claiming` asserting the single-line refusal (omitting `"SPEC"`) and that `supervisor.db` was not
     created.
   - `scripts/spec-for`: remove the now-stale `crates/farhelm-supervisor/src/service/core.rs` entry from
     `OLD_CITATION_ALLOWLIST`.
   - `crates/farhelm-supervisor/src/service/agent_relay.rs`: add private exhaustive
     `fn is_listing(verb: &AgentVerb) -> bool`; pass `listing` alongside `answer` and `request.is_mutating()` into
     `answer_budget_expired`; return early for listings with `ErrorKind::Timeout` and
     `"Farhelm did not answer within {answer:?}; nothing was changed — make sure its computer is awake, {AGENT_UNAVAILABLE_REMEDY}"`;
     update `HelmLink::upcall` and `answer_budget_expired` doc comments (citing `R-56C4C` and never calling `Notify` an
     acting verb); add `an_unanswered_listing_says_nothing_changed_and_other_verbs_keep_the_doubt` calling `is_listing`
     and `answer_budget_expired` directly across all four listings, `Notify`, `OpenUrl`, and a mutating verb.
   - `crates/farhelm/tests/e2e/agent_relay.rs`: update `a_helm_that_never_answers_times_the_request_out`'s docstring
     (removing the false `"WAS delivered"` claim and citing `R-56C4C`) and assert `"nothing was changed"`.
   - Spec update: `R-56C4C` (`crates/SHARED/agent-relay.md`, summary, detail, and `enforced_by`).
   - Effort and TODO bookkeeping: remove `efforts/user-experience-tweaks/second-supervisor-refusal-cites-spec-file.md`,
     `efforts/user-experience-tweaks/listing-timeout-warns-against-harmless-retry.md`, update
     `efforts/user-experience-tweaks/INDEX.md` (computing the `Agent commands` count from the file), and remove this
     plan's `TODO.md` entry.
   - Changelog fragment under `releasing/changelog.d/` (avoiding the bare retired root spec file name).

### Validation

Choose validation per `.agents/test-evidence.md` and `.agents/validation.md` (using boats or the SSH test worker for
slow Rust builds/tests when `cargo xtask records settings` gives this slot them, and recording every runtime test run
through `python3 scripts/record-test-run.py`):

- Targeted Rust tests:
  - `farhelm` unit tests in `crates/farhelm/src/main.rs` (`prompt_files_are_read_after_the_command_line_parses`) and
    integration tests in `crates/farhelm/tests/agent_cli.rs` (`create_initial_prompt_reads_literal_file_and_stdin_text`,
    `initial_prompt_flags_refuse_controls_conflicts_and_oversized_files`, `prompt_sends_literal_file_and_stdin_text`).
  - `farhelm-supervisor` unit tests for `service::core` (`a_second_serve_on_the_same_state_dir_is_refused` and the new
    early-refusal startup test), `service::connection`
    (`supervisor_hello_reports_the_owners_identity_to_a_claimless_reader`), and `service::agent_relay`
    (`an_unanswered_listing_says_nothing_changed_and_other_verbs_keep_the_doubt` and existing relay timeout tests).
  - E2E tests `crates/farhelm/tests/e2e/agent_relay.rs::a_helm_that_never_answers_times_the_request_out` and
    `crates/farhelm/tests/e2e/session_lifecycle.rs::serve_refuses_a_second_supervisor_but_replaces_a_stale_socket`.
- Structural checks: `python3 -B scripts/spec-for check`, `python3 -B scripts/test-spec-for.py`,
  `python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format`, `dprint check` on changed
  Markdown files, `cargo fmt --check` and `cargo clippy` on touched crates, and `python -B scripts/check-test-sleeps.py`
  (with the isolated interpreter from `docs/test-sleep-check.md`) since Rust tests are modified.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, changing wire validation in
`farhelm-proto::launcher::check_initial_prompt`, adding a new protocol variant or lock mechanism, or changing
`StateDirOwnership` claim semantics), run a fresh-context review at your own model and effort with the following charter
verbatim. Supply the original request, decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and what simpler alternative was ruled out). Name a private findings file in your scratch directory.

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
- Name bookmarks `plan/agent-cli-errors-and-help/<nn>-<short-name>` (`01-...`, `02-...`).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Keep PRs as drafts; never mark a PR ready and never merge.
- Do not rebase onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`, "Executing one plan",
  steps 6, 8, and 11).
- Restructure an earlier PR in this plan's stack if it needs a fix instead of stacking a correction commit on top.
- Never edit anything under `plans/`.

## Review gate

Before finishing each PR in the stack, run a **single fresh-context code reviewer on `gpt-6.3-astra` at `medium`
reasoning effort** (Option 4, general charter, no skill; launched natively when available or via
`$scode-harness-shellout`; this is an explicit model and effort demand, never routed to another model). Supply the repo
root (of the checkout you are running in), the PR's commit range or bookmark, the acceptance criteria for that PR, and a
private findings file in your scratch directory, along with this full charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding in the owning PR before moving on. Whenever a PR changes tests, supply the full text of
`.agents/test-authoring.md` verbatim to the reviewer.

Do **not** run a spec-compliance review or user-facing text review per PR at step 8. Once the whole stack is complete at
`plans/.agents/executing.md`, "Executing one plan", step 11:

1. Run the whole-stack spec-compliance review once over `<stack-base>..<stack-tip>` per
   `.agents/spec-compliance-review.md` (sharded if `scripts/spec-for` splits it).
2. Because this stack changes user-visible supervisor startup refusal wording and read-only timeout notices, run one
   holistic user-facing text review over `<stack-base>..<stack-tip>` on `gemini-4-neon` at `high` effort via Antigravity
   per `.agents/user-facing-text-review.md`. Fold accepted wording fixes back into their owning PRs and re-verify
   affected tests.

## Decision logging and unattended fallback

Log major design decisions in `log.md` (in `plan/agent-cli-errors-and-help`) as they happen, tagged with `DECISION`,
naming the alternatives considered and why the chosen path won.

This plan runs unattended. Never ask the maintainer anything in conversation — not a direct question, not a harness
question tool prompt, not an optional offer, and not a menu of next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope, log them as `DECISION`, and carry on. If you hit
a material scope expansion, a weakened guarantee, or an unlisted rule change that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), block via `plans/.agents/executing.md`,
"Executing one plan", step 10 (Blocking). Things to know and possible follow-ups go into the delivery report.

## Done criterion

The goal is complete when:

- Both PRs in the linear stack exist as draft PRs on GitHub and have passed their `gpt-6.3-astra` `medium` review gate,
- All three findings (`crlf-prompt-file-refused-misleadingly.md`, `second-supervisor-refusal-cites-spec-file.md`, and
  `listing-timeout-warns-against-harmless-retry.md`) are removed from `efforts/user-experience-tweaks/` and its
  `INDEX.md` (with the `Agent commands` count updated),
- This plan's `TODO.md` entry is removed in PR 2,
- All spec edits listed in `## Spec compliance` are in their owning PRs, the stale `core.rs` entry is removed from
  `OLD_CITATION_ALLOWLIST` in `scripts/spec-for`, and `python3 -B scripts/spec-for check` and
  `python3 -B scripts/test-spec-for.py` pass,
- `efforts/user-experience-tweaks.md` is untouched (reassessed in the delivery report instead), and
- Any `## Decisions` entry on this plan is satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- `python3 -B scripts/spec-for crates/farhelm/src/main.rs crates/farhelm/tests/agent_cli.rs crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/agent_relay.rs crates/farhelm/tests/e2e/agent_relay.rs CONTRACT/agent-cli-launch.md crates/SHARED/agent-relay.md scripts/spec-for`
- `python3 -B scripts/spec-for --part agent-cli-core`
- `python3 -B scripts/spec-for --part agent-cli-launch`
- `python3 -B scripts/spec-for --part hosts-supported-setup`

### Must honor

- `R-0GZCQ`, `R-S2AWK`, `R-039HR`, `R-EF0DR` (`CONTRACT/global.md`): Every refusal gives a concrete, actionable next
  step; at most one supervisor runs per user per host; a second supervisor is refused with a clear message; non-UTF-8
  paths and unsupported configs keep their clear refusals.
- `R-STXSN`, `R-JF35D`, `R-7NVTN`, `R-YNDD0`, `R-AC1JV`, `R-QMPWJ` (`INTERNALS.md`): Keep product parts authoritative,
  keep rules naming `--prompt-file` synchronized, add or widen no inter-process lock or start-up sweep, keep logging on
  stderr, and accept every prompt input accepted today.
- `R-CJ1T5`, `R-2Q33Z`, `R-9XRNS`, `R-452P4` (`CONTRACT/agent-cli-launch.md`), `R-SCFE9`
  (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), `R-NCDCD`, `R-J3J0B`
  (`crates/farhelm-supervisor/src/store/CONTRACT.md`): Keep `--prompt` and `--prompt-file` mutually exclusive with `-`
  reading stdin; ensure approval cards, create requests, and keyed retry digests all see the exact converted prompt
  text.
- `R-GB5BP`, `R-WB4DB`, `R-T5BK9`, `R-M4ZPY`, `R-ZZXEG` (`crates/farhelm/src/agent/CONTRACT.md`), `R-A2BX8`, `R-ZD671`
  (`SHARED/running-sessions.md`), `R-JWP00`, `R-5T1E8` (`CONTRACT/agent-cli-core.md`): Read `--prompt-file` only after
  clap finishes parsing (before dialing), exit 1 on content errors, share the prompt field across all five verbs, keep
  `agent prompt` hidden and turned off, keep the listing CLI timeout-free, and accept every input accepted today with
  the same meaning.
- `R-99TQH`, `R-WEQAE` (`crates/farhelm/CONTRACT.md`, `crates/farhelm-desktop/INTERNALS.md`): Keep
  `farhelm supervisor run` returning its duplicate-supervisor error through `main` so the last stderr line starts with
  `Error: ` on one clean line without an embedded newline, matching what the desktop app quotes from `supervisor.log`.
- `R-FNKWQ`, `R-HNJRC` (`CONTRACT/hosts-supported-setup.md`), `R-SKQ6W`, `R-AR07K`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), `R-FXRS8` (`crates/INTERNALS.md`), `R-5ZC3K`
  (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`), `R-5519D`, `R-7H7DZ`
  (`CONTRACT/durability-and-upgrades.md`): Keep `farhelm supervisor run` as a plain command with a clear refusal for
  hand-started duplicates (adding no detection or coexistence); refuse early only after `claim_waiting` returns so an
  exiting holder is still waited for; leave claim acquisition/retention unchanged; keep claimless construction without a
  claim slot working and scanning no hosts; touch neither the incumbent nor its sessions on a refused start; keep the 64
  KiB create bound and wire compatibility unchanged.
- `R-7MK1E`, `R-8K281`, `R-JMKA8`, `R-PR9D0`, `R-87DJZ`, `R-657YV`, `R-B227N`, `R-AHEN3`, `R-66SF7`, `R-MBTTZ`,
  `R-QDESX` (`crates/SHARED/agent-relay.md`), `R-1CJPZ`, `R-RNE2D` (`CONTRACT/agent-cli-approvals.md`), `R-0880Z`
  (`CONTRACT/notifications-alerts.md`): Keep `ErrorKind::Timeout` for expired answer budgets, leave time budgets alone,
  never claim delivery, keep `AgentVerb::is_mutating` as the single shared classification of mutating verbs, keep
  `AGENT_MUTATION_UNKNOWN_REMEDY` on mutating timeouts, and never claim `"nothing was changed"` on `OpenUrl` or `Notify`
  timeouts.
- Non-rule invariants to preserve: keep `"did not answer within"` in the listing timeout message (matched by
  `relay_agent_request`'s warning branch), and keep `"already running"` in the duplicate-supervisor refusal (checked by
  existing tests).

### Must change

Both edits below are routine alignments that follow directly from the settled behavior fixes; neither changes a security
boundary, fundamental cross-cutting principle, or approval-gated rule, so neither meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer":

- **`R-HTJXG` (`CONTRACT/agent-cli-launch.md`)** — PR 1 (follows directly from settled behavior):
  - Current summary:
    `An initial prompt shares the 64 KiB launch budget, allows newline and tab, and refuses other control characters.`
  - Planned summary:
    ``An initial prompt shares the 64 KiB launch budget, allows newline and tab, and refuses other control characters; a `--prompt-file` must fit that budget as read, and its Windows (`\r\n`) and bare `\r` line endings then become `\n` before the control-character check.``
  - Current detail: `The CLI reads at most one launch budget of UTF-8 text.`
  - Planned detail:
    ``The CLI reads at most one launch budget of UTF-8 text, counted in the bytes read. For `--prompt-file` (including `-` for stdin), it then converts `\r\n` and bare `\r` line endings to `\n` before checking control characters, so files saved with Windows line endings work. Inline `--prompt` values and wire validation keep refusing `\r` as a control character.``
  - `enforced_by`:
    `enforced_by: test:crates/farhelm/tests/agent_cli.rs::initial_prompt_flags_refuse_controls_conflicts_and_oversized_files, test:crates/farhelm/tests/agent_cli.rs::create_initial_prompt_reads_literal_file_and_stdin_text, test:crates/farhelm/src/main.rs::prompt_files_are_read_after_the_command_line_parses`
- **`R-56C4C` (`crates/SHARED/agent-relay.md`)** — PR 2 (follows directly from settled behavior):
  - Current summary:
    ``A `Timeout` for an expired relay budget means only that the request was queued and no answer came within that budget; the message must not claim delivery (other `Timeout` endings in detail).``
  - Planned summary:
    ``A `Timeout` for an expired relay budget means only that the request was queued and no answer came within that budget; the message must not claim delivery, and for a listing it says that nothing was changed and how to try again (other `Timeout` endings in detail).``
  - Current detail (first paragraph):
    `` `ErrorKind::Timeout` means the opposite of `Unavailable` and only that: the request was queued for delivery on the helm's connection and no answer arrived within the supervisor's budget. It may or may not have reached the helm, because the supervisor observes its own writer queue accepting the frame, never the writer transmitting it. So a retry is neither provably free nor provably duplicative, and the message says exactly that rather than claiming a delivery nobody watched. ``
  - Planned detail (first paragraph):
    `` `ErrorKind::Timeout` means the opposite of `Unavailable` and only that: the request was queued for delivery on the helm's connection and no answer arrived within the supervisor's budget. It may or may not have reached the helm, because the supervisor observes its own writer queue accepting the frame, never the writer transmitting it, so the message never claims a delivery nobody watched. For read-only listings (`Hosts`, `Sessions`, `Agents`, `Templates`), nothing can be changed by repeating the call, so the message states that nothing was changed and tells the caller to make sure Farhelm's computer is awake, open Farhelm, and check that this host is connected before trying again. For every other verb (a link request, a notify and the mutating verbs), a retry is neither provably free nor provably duplicative, so the message says so, and mutating verbs add the look-before-retrying remedy. ``
  - `enforced_by`:
    `enforced_by: test:crates/farhelm/tests/e2e/agent_relay.rs::a_helm_that_never_answers_times_the_request_out, test:crates/farhelm-supervisor/src/service/agent_relay.rs::an_unanswered_listing_says_nothing_changed_and_other_verbs_keep_the_doubt, test:crates/farhelm-helm/src/tunnels.rs::an_opener_that_blocks_is_given_up_and_the_tunnel_stays_open`

### Concern checklist

**Root `INTERNALS.md` concern triggers:**

- `R-3BX7G` (helm–supervisor wire): **No** — no wire message, framing, hello, stream, or `ErrorKind` variant changes
  (listing timeouts keep `ErrorKind::Timeout`, changing only human-readable error text).
- `R-6D400` (terminal/agent host protocol and snapshots): **No** — neither `terminal-host` nor `agent-host` is touched.
- `R-RDJKN` (release site / feedback fetches): **No** — no outbound HTTP or feedback endpoints are touched.
- `R-ZM4W8` (restart durability, schemas, stored data): **No** — no schema, file format, or state-directory layout
  changes (`new_claiming` refusing earlier on `claim.is_some()` prevents an unnecessary read-only DB open without
  changing any persisted state or lock).
- `R-QMPWJ` (older sessions / resumed conversations): **No** — no existing CLI flag or accepted input is removed or
  tightened (`--prompt-file` strictly accepts more files by normalizing `\r\n`/`\r` to `\n`).
- `R-C5698` (installer / updater / release site): **No** — installer, updater, and release scripts are untouched.

**Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**

- Older/newer component wire or persisted format changes: **No** — no wire type, protocol version, persisted row, or
  snapshot fixture changes.
- Restart survival or running-session update needs: **No** — no change to what survives restarts or updates.
- Installer/updater layout, Mac bundle, or release site: **No** — untouched.
- CLI surface agents are taught or terminal output: **Yes** — `--prompt-file` now accepts `\r\n`/`\r` line endings
  (`CONTRACT/agent-cli-launch.md` `R-HTJXG`), and read-only listing timeouts change their error message
  (`crates/SHARED/agent-relay.md` `R-56C4C`). Opened and checked both contracts (plus
  `crates/farhelm/src/agent/CONTRACT.md` `R-GB5BP`).
- Outbound connection, credential flow, trust decision, or destructive action: **No** — none added or changed.
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** — none added (the new match in
  `agent_relay.rs` is over `AgentVerb`).

**Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**

- **Not applicable** — this plan makes no GUI changes; all three changes are CLI and supervisor error/input handling.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11, and
govern any follow-up pass under `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change
discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer"
is a block. Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

## Release note

No release note needed.

## Decisions

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim cef26f).
>
> Can the executor hand off these CLI fixes if the only errors from `python3 -B scripts/spec-for check` are the two
> unchanged citations in the terminal plan? The landing check would still have to pass before merge.
>
> The fixes let agents use prompt files with Windows line endings, explain why a second supervisor cannot start, and
> tell callers how to retry timed-out listings safely. The plan requires a clean repository-wide spec check. Both the
> base and the stack have two references to a missing rule (`R-SA04J`) in `plans/queue/terminal-input-and-scroll.md`.
> The CLI plan cannot edit another plan or rebase mid-stack.
>
> I recommend allowing handoff for these two exact baseline errors and keeping the clean check at landing. That lets
> review proceed without allowing a merge while the references are broken. The alternative is to hold this stack until
> the terminal plan is corrected on main and an executor can resume on the corrected base.

The maintainer's answer:

The landing monitor checked the failure against main. The checker fix in #7373 is already there. Resume the existing
stack on current main and rerun the normal check before delivery. No exception is needed. Keep the terminal plan
untouched.
