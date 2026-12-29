# Distinguish waiting approval headers and show friendly environment names

**Executor effort:** Medium — Three focused GUI PRs reusing `HostSentence`, `Requester`, and `Fact` across the hover
card, unavailable card, approval cards and waiting headers, bulk questions, Replace/Replace with/Restart with
skip-permissions questions, and Notifications, with no protocol, helm, or backend changes.

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It addresses two
items from the `user-experience-tweaks` effort (`efforts/user-experience-tweaks.md`) as a three-PR linear stack of draft
PRs:

1. `efforts/user-experience-tweaks/waiting-request-headers-look-identical.md`
2. `efforts/user-experience-tweaks/environment-sessions-show-internal-resource-name.md` (including its `## Follow-up`
   decision)

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Checkout verification

Your first action is to verify that the nearest Git worktree or jj workspace containing your working directory (a `.git`
file counts as well as a `.git` directory; never fall back to an enclosing checkout) is a checkout of `scode/farhelm`. A
checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and repository name (SSH
and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and tell the caller to start from a checkout of `scode/farhelm`.

## Resume protocol and run files

Right after checkout verification, resolve the plan's working log record with
`cargo xtask records path plan/approval-waiting-headers` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder
needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists or open `plan/approval-waiting-headers/*` PRs exist on GitHub, read the entire log and
  cross-check it against reality (VCS state, open PRs on GitHub, and any `## Decisions` section appended to this goal
  file) before resuming where the previous session left off (`plans/.agents/executing.md`, "Executing one plan", step
  7). Never start over and never inspect another holder's checkout or scratch directory.
- If neither exists, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-approval-waiting-headers-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/approval-waiting-headers` record directory. Resolve the
watchdog script `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at run time.

## Execution mode

Run this goal in explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because no-workhorse mode
  is explicitly chosen, if `scode-galaxy-brain` is already active when the run starts, this goal file is the express
  instruction to stop it.
- Same-model, same-effort sub-agents are allowed at your judgment when they are likely to finish the work sooner without
  costing quality (running concurrent writers in separate worktrees or jj workspaces and merging the results back if
  they could otherwise conflict). You still own the `jjstack` stack and every PR. Launch sub-agents natively when
  available, or through `$scode-harness-shellout` when a demanded model is unavailable natively.
- The per-PR review gate keeps its demanded model and effort (`gpt-6.3-astra` at `medium` reasoning effort), and scope
  reassessment runs at your own model and effort.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation ban and are never routed through galaxy-brain: the resume check, the cold reads of Blocked questions
  and delivery reports, the whole-stack spec-compliance review (`.agents/spec-compliance-review.md`), and the final
  holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort
  via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` watchdog
(`scripts/watchdog` in the `scode-build-goal` skill directory, resolved with `realpath`) writing to
`farhelm-plan-approval-waiting-headers-watchdog.json` in the parent directory of the executing checkout:

- **Watched paths and thresholds.** Pass `--path` for the executing checkout root, the user's home directory, the system
  temp directory, the directory holding the status file, your session scratch directory, and any worktree or build
  directory created on another filesystem (restart the sampler with it added; a removed path is measured at its nearest
  existing parent). Sample every 60 seconds with the script's default alert thresholds (filesystem under 5 GiB free, or
  under a quarter for filesystems smaller than 20 GiB, or under 10% while under 20 GiB; memory including cgroup limit
  under 10% available while under 4 GiB).
- **Verification.** Before arming the real monitors in each session, prove the delivery mechanism on fresh throwaway
  status files in your scratch directory using `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`;
  killing a sampler via the `pid` in its status file reports an exit; a sampler with `--stall-after 2`, watched by its
  own observer armed first, delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterwards.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  both in step whenever either is re-armed or restarted (stop the other, arm observer first then sampler), then run
  `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit` (load `skillette` and follow that entry), then run `check`. On exit
  10, acknowledge and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any
  alert in its `stdout.log`, arm a fresh sampler, and run `check`. Stop owned runs only through their handles.
- **Acting on alerts and failures.** On `ALERT`, `WORSE`, or a failing `check` for resource shortage: pause new
  launches, prune owned build caches and worktrees, wait for or stop the responsible workload, and resume only once
  `check` passes (if nothing you own can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or unreadable sources: pause new launches, stop any hung sampler
  (via its handle or the `pid` in the status file) so two never share the status file, restart, and resume only once
  `check` passes; if a restarted sampler dies again before writing a sample or stays unreadable, log a blocker and hold
  launches until the next natural boundary. Run `watchdog check --status <file>` before every new workload launch and at
  natural boundaries.
- **Fallback and lifecycle.** If the harness lacks both delivery mechanisms or verification fails, record that in
  `log.md`, run the sampler as a plain background process, and rely on `check` at launches and boundaries (never poll on
  a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Record monitor handles, status
  and watched paths, and delivery mechanism in `log.md` and handoff notes. On resume, if the status file's heartbeat is
  still fresh, stop the earlier session's monitors (via logged handles or the status file's `pid`) before starting
  yours, ignore callbacks from earlier runs, and run `check` before the first launch. Stop owned monitors when the plan
  closes.

## Goal and acceptance criteria

Make waiting agent approval headers tell requests apart at a glance (and to screen readers) by naming the asking session
and a compact labelled target alongside the action and host, and give session-owned sandboxes and containers consistent,
human-readable environment names across the hover card, the unavailable-host card, approval cards, waiting headers, bulk
confirmations, Replace, Replace with, and Restart with skip-permissions confirmations, and Notifications — keeping exact
resource names or aliases wherever a surface identifies a resource or asks for confirmation.

### Acceptance criteria

1. **Shared `HostSentence` environment helpers, session hover card, and unavailable-host card (PR 1):**
   - In `crates/gui/farhelm-gui/src/hosts/identity.rs`, add two small `HostSentence`-returning helpers beside `label`
     (reusing `HostSentence` directly rather than adding a wrapper enum, which would duplicate `HostSentence` and
     collide with `launcher::view::HostLabel`):
     - `pub(crate) fn environment_with_exact(id: impl Into<ElementId>, host: &HostView, exact: &HostText) -> Option<HostSentence>`:
       returns `Some` for a session-owned environment (`host.is_session_owned` with `host.environment.is_some()`),
       building `<target_sentence> (<exact>)` through `crate::environment_ui::target_sentence` (for example,
       `dev sandbox (farhelm-sess-a12f)` or `dev container on build-box (farhelm-sess-a12f)`), omitting empty
       parentheses if `exact.raw().trim().is_empty()`, with each host-controlled part (`recipe`, `place_name`, `exact`)
       in its own `HostSentence` isolate (`R-N9C6S`, `R-07RYQ`, `R-V21EK`, `R-9V9W1`, `R-G5AX6`, `R-48XTJ`). Returns
       `None` for ordinary hosts.
     - `pub(crate) fn full_name(id: impl Into<ElementId>, host: &HostView) -> HostSentence`: calls
       `environment_with_exact(id, host, &display_name(host))` and falls back to
       `HostSentence::new(id).host(&display_name(host))` for ordinary hosts.
     - Update the stale module doc sentence in `hosts/identity.rs` ("Other surfaces keep the registry name"). Add unit
       tests in `hosts/identity/tests.rs` covering ordinary hosts, local host, sandbox, container with and without place
       name, alias, blank exact name, and RTL/control-char escaping.
   - In `crates/gui/farhelm-gui/src/session_list/environment.rs`, add
     `pub(crate) fn host_sentence(id: impl Into<ElementId>, row: &SessionRow, collections: Option<&Collections>) -> Option<HostSentence>`
     and
     `pub(crate) fn host_sentence_with_exact(id: impl Into<ElementId>, row: &SessionRow, collections: &Collections, fallback: &'static str) -> HostSentence`,
     both built on `Environment::of(row, collections)` so retired containerized sessions stay on
     `identity::row_host_name` rather than taking a live environment label (`R-6BR2C`, `R-SKATX`), and building
     environment labels via `environment_ui::target_sentence` (`R-N9C6S`). Leave `environment::host_name` unchanged for
     its existing callers. Add unit tests in `session_list/environment_tests.rs`.
   - Update the session hover card (`crates/gui/farhelm-gui/src/session_list/summary.rs`, `Summary::of` and
     `Fact::Host`) to store `name: Option<HostSentence>` via `environment::host_sentence` and append it via
     `HostSentence::line(&Line::Sentence(...))` so sandbox sessions read `<recipe> sandbox` and container sessions read
     `<recipe> container on <host>`, matching the sidebar row (`R-9V9W1`, `R-G5AX6`). Keep ordinary hosts and retired
     containers unchanged, and update the stale `Fact::Host` / module doc comments ("the helm's full name for it"). Add
     sandbox and container cases (including escaping/isolation) to
     `crates/gui/farhelm-gui/src/session_list/summary_tests.rs`.
   - Update the unavailable-host card (`crates/gui/farhelm-gui/src/session_pane/unavailable.rs`): have `Notice::of` pass
     `explanation_host: Option<&HostSentence>` (from `environment::host_sentence`) and `detail_host: Option<&HostText>`
     (from `identity::row_host_name(row, Some(collections))`) into a private `notice_with_labels` helper while keeping
     `pub(crate) fn notice(host_name: Option<&HostText>, ...)` delegating to it so unrelated test and golden call sites
     do not churn. Where the card's own explanation names the host, use `explanation_host`; where its troubleshooting
     line (`detail`) names the host, keep `detail_host` (exact resource name or alias). Leave the helm's
     version-mismatch advice (`R-SD8RV`), `environment_notice`'s Suspended, Starting, and Deleting explanations, and
     suspended-environment detail lines unchanged. Add sandbox and container tests in
     `crates/gui/farhelm-gui/src/session_pane/environment_tests.rs` verifying the friendly explanation, the exact
     troubleshooting line, unchanged version-mismatch advice, and that a suspended container's detail line still has no
     host name.
   - Update `CONTRACT/environments-sandbox-sessions.md` (`R-9V9W1`), `CONTRACT/environments-containers.md` (`R-G5AX6`),
     `CONTRACT/session-status-row.md` (`R-Q8MNT` `enforced_by`), and `CONTRACT/session-view.md` (`R-08DR0`
     `enforced_by`) per `## Spec compliance` `### Must change`.
2. **Distinguishable waiting approval headers and friendly+exact requesting-host names on approvals (PR 2):**
   - Reuse existing `Requester` and `Fact` in `crates/gui/farhelm-gui/src/approvals/model.rs` (do not add redundant
     `WaitingHeader`, `WaitingTarget`, or `WaitingRequester` types):
     - Add one small shared helper
       `requesting_host(id: impl Into<ElementId>, host_id: i64, host_name: &str, collections: &Collections) -> HostSentence`:
       when `collections.get::<HostView>(&HostView::key(host_id))` is a session-owned environment, return
       `identity::environment_with_exact(id, host, &HostText::from_host(host_name))`; otherwise return
       `HostSentence::new(id).host(&HostText::from_host(host_name))` unchanged (keeping ordinary and local-host approval
       wording untouched).
     - Change `Requester.host`, `LeadNote::RemoteLoopback.host`, `AnswerLabel::OnHostOnly`, `AnswerLabel::FromHost`, and
       `AnswerHelp::OwnHost` from `HostText` to `HostSentence`, built with `requesting_host` using
       `collections: &Collections` (which `approval-card-safety.md` already threads into `Card::of`). Also add
       `Requester::plain(host_name: &str, session: &ApprovalSession) -> Self` (wrapping `HostText::from_host(host_name)`
       in a single-part `HostSentence`) for `AgentRequest::of`. Keep all target-host facts (`session's host`,
       `copied session's host`, `new session on host`, template `host`, `HostEdit`/`HostRemove` `host`) on the exact
       resource name or alias alone.
     - Add one pure exhaustive function `pub fn waiting_target(action: &ApprovalAction) -> Option<Fact>` (no wildcard
       arm) sharing a small URL-site parser helper with `facts()` so card and header cannot disagree about `OpenUrl`
       site:
       - `OpenUrl` → `Fact::Identity("site", site)` when a host parses, else `None`,
       - `Rename` / `Stop` / `Prompt` / `Delete` / `Restart` / `RestartWithGoal` →
         `Fact::Value("session", HostText::from_host(title))` when the target has a non-empty title, else
         `Fact::Identity("session ID", target.id.clone())`,
       - `Launch` / `LaunchWithPrompt` / `LaunchWithAgentWrapper` / `LaunchWithConversation` / `LaunchWithGoal` →
         `Fact::Value("title", ...)` when set, else `Fact::Value("checkout", HostText::from_host(repo))` when set (never
         concatenating `"GitHub: "` into `HostText`, per `R-N9C6S`), else `Fact::Value("folder", ...)` (`cwd`),
       - `LaunchEnvironment` → `Fact::Value("recipe", ...)` (`scope.recipe`),
       - `TemplateWrite` / `TemplateWriteWithShortcuts` / `TemplateDelete` → `Fact::Value("template", ...)` (`name`),
       - `HostAdd` → `Fact::Value("host", ...)` (`alias` if set, else `destination`),
       - `HostEdit` / `HostRemove` → `Fact::Value("host", ...)` (`host_name`).
   - Update `waiting_header` in `crates/gui/farhelm-gui/src/approvals/region.rs` to combine
     `model::sentence_case(&model::summary(&approval.action))`, `model::waiting_target(&approval.action)`, and
     `Requester::of(approval.host_id, &approval.host_name, &approval.session, collections)`:
     - Draw summary, compact labelled target (quoting titled `"session"` / `"title"`, and drawing untitled
       `Fact::Identity("session ID", id)` with `HostText::identity_abbreviated` and no Copy), asking session (quoted
       title, or shortened bare ID `HostText::identity_abbreviated(&from.id)` when untitled), and requesting host
       (`HostSentence::label_element()` / `HostSentence`), with every agent-controlled value escaped and isolated as
       labelled data (`R-V4DS0`, `R-XERM0`, `R-07RYQ`, `R-V21EK`, `R-N9C6S`) and `min_w_0()` on shrinking children
       (`R-A9CWW`).
     - Build the button's accessible name from one `HostSentence` carrying every part whole — including the **complete
       entry-prefixed ID** (`HostText::identity`) for any untitled asking or target session (`R-9KBGZ`, never the
       shortened ID in the accessible name).
     - Keep `WAITING_MAX = 108.` (preserving the card's height budget and `R-J2DEK`/`R-AVDHZ`/`R-83KZX`) and update its
       comment to match `R-ZGZWJ`. Keep `keeps_focus_on_press()` (`R-EN4P4`) and the existing Tab order (`R-8H1WV`).
   - Update `crates/gui/farhelm-gui/src/approvals/card.rs` (`from_line`, `LeadNote::RemoteLoopback`,
     `AnswerLabel::OnHostOnly`, `AnswerLabel::FromHost`, `AnswerHelp::OwnHost`) to render `HostSentence` via
     `HostSentence::line(&Line::Sentence(...))` / `HostSentence::label_element()`.
   - **Keep the distinguishing end of an environment host's exact name visible:** On both `from_line` (`card.rs`) and
     `waiting_header` (`region.rs`), when the requesting host is a session-owned environment, do NOT truncate away the
     end of its exact resource name (`farhelm-sess-<tag>-<random>`, `R-708AY`) inside `from_line`'s 22%/36% cap or a
     truncating header slot — let the environment host sentence wrap cleanly (the From line's wrapped height is already
     measured for `R-83KZX`) so two sandboxes from the same recipe stay visibly distinct on both a 660 px card and a
     narrow card (with full hover and accessible name intact per `R-3PVQA`).
   - Update `crates/gui/farhelm-gui/src/approvals/host_add.rs`: have `AgentRequest::of` build `from` via
     `Requester::plain(&approval.host_name, &approval.session)` (keeping `AgentRequest::of`'s existing signature so
     `goldens/hosts.rs` and `host_add_tests.rs` do not churn) and have `AgentRequest::requester` render `self.from.host`
     as a `HostSentence` via `HostSentence::label_element()`. This is a type change only: the helm refuses host verbs
     from inside an environment (`R-DFYFM`, `R-P0J9P`), so this line always names an ordinary host and its words do not
     change.
   - Restart the 700 ms answer pause (`R-6DGH0`, `R-4VRJV`) whenever the expanded request's displayed requesting host
     `HostSentence` changes while waiting (for example, the host registry loads the environment, or the machine a
     container runs on is renamed), by passing `Option<HostSentence>` (built with a stable element ID per approval so
     repeated observations of the same host label compare equal) from `Region::observe` into `Arming::observe_card`
     (`approvals/answers.rs`) alongside `stop` and `custom_agent_name` (from `approval-card-safety.md`), retiring prior
     pressed snapshots even when the answer bar does not move.
   - Add tests in `approvals/model_tests.rs`, `approvals/card_tests.rs`, and `approvals/region_tests.rs` covering:
     - `waiting_target` across `ApprovalAction` variants (including `OpenUrl` site agreement with `facts()`),
     - multiple same-kind waiting requests on one host (distinct requesters and targets), two `OpenUrl` requests from
       one session distinguished by site,
     - untitled asking and target sessions showing the shortened bare ID in the row and exposing the **complete
       entry-prefixed ID** in the header's accessible name (`R-9KBGZ`),
     - escaping/isolation in waiting headers and narrow-width waiting header wrapping (`R-VE9DD`),
     - sandbox and container requesting-host labels with exact names on waiting headers, From line, loopback note, and
       Always allow buttons/help,
     - two sandboxes sharing a recipe on a 660 px card and a narrow card keeping the distinguishing end of each exact
       name visible on the From line and waiting header (`R-VE9DD`), and
     - answer-pause tests in `region_tests.rs` verifying that the pause restarts when the requesting environment's
       displayed host label changes while waiting (e.g., registry load or container host rename) and that repeated
       observations of the same environment request start no new pause.
   - Update `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` (`implements_rules` and `R-B9RH8`),
     `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` (`R-4VRJV`, `R-CA3FM`), and `CONTRACT/agent-cli-approvals.md`
     (`R-8H1WV`, `R-FAE6X`, `R-3PVQA`, `R-Q0PSB`, `R-ZGZWJ`) per `## Spec compliance` `### Must change`.
   - Remove `efforts/user-experience-tweaks/waiting-request-headers-look-identical.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the `Requests and approvals` section count).
3. **Friendly+exact environment names in bulk questions, Replace/Replace with/Restart with skip-permissions questions,
   and Notifications (PR 3):**
   - **Bulk questions (`crates/gui/farhelm-gui/src/session_list/bulk.rs`, `bulk_environment.rs`):** Have
     `bulk::host_name` return `HostSentence` (with a stable element ID per row) via
     `environment::host_sentence_with_exact(..., row, collections, "Unknown host")`, store `HostSentence` on `Target`
     (so `PartialEq` rewords on label/alias changes per `R-G7ACS`) and on `bulk_environment::Row`, and render via
     `HostSentence::line(&Line::Sentence(...))` in bulk Stop, Delete, and Restart/Replace rows and in bulk
     Suspend/Stop-and-suspend skipped rows (`bulk_environment.rs` group headings already show exact name and friendly
     label together — leave them intact). Never replace the exact target with the friendly label alone (`R-MVW5B`).
     Update the stale doc comment on `bulk::host_name`.
   - **Replace, Replace with, and Restart with skip-permissions questions
     (`crates/gui/farhelm-gui/src/session_list/replace_yolo.rs`, `replace.rs`, `outcome.rs`, `launcher/entry.rs`,
     `launcher/view/yolo_question.rs`, `operations.rs`):**
     - Store `HostSentence` on `YoloAsk.host_name` and `Failure.yolo_allowed_on`, appending via
       `HostSentence::line(&Line::Sentence(...))` in `yolo_question.rs` and `session_list/outcome.rs`.
     - Have `replace_yolo::host_name` return `HostSentence` using `identity::full_name(..., host)` when the registry
       lists the host (preserving `"this host"` / `identity::named` fallback when absent).
     - In `Launcher::yolo_asked` (`launcher/view/yolo_question.rs`), use `identity::full_name(..., host)` on
       `self.chosen_host(cx)` as well (one line; ordinary hosts keep `display_name(host)` unchanged, while Replace with
       and Restart with targeting an existing session-owned environment also show both friendly label and exact name or
       alias).
     - Update stale doc comments on `replace_yolo::host_name` and `launcher::entry::ask_yolo_for_replace`.
   - **Notifications (`crates/gui/farhelm-gui/src/rail_notices.rs`):** Map each notice's `HostView` once where the list
     is built (`NoticesPanel::render`) to `Option<HostSentence>`: for a session-owned environment, use
     `identity::environment_with_exact(..., host, &HostText::from_host(host.name.as_str()))`; for an ordinary host, keep
     `HostSentence::new(...).host(&HostText::from_host(host.name.as_str()))` unchanged. Append via
     `HostSentence::line(&Line::Sentence(...))` in `entry` and `session_limit_entry` (`LateDelete`,
     `LateEnvironmentDeleteFailed`, `StuckTrash`, `HostSessionLimit`). Leave `AgentEnvironmentLaunchFailed` untouched
     (`R-W070H`).
   - Add tests in `session_list/bulk_tests.rs`, `session_list/bulk_environment_tests.rs` (skipped sandbox row showing
     both names), `session_list/lifecycle_tests.rs`, `launcher/yolo_tests.rs`, and `rail_notices/tests.rs` verifying
     both the friendly label and the exact resource name or alias appear for sandbox and container sessions (and that
     bulk questions reword when the displayed host label changes).
   - Update `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`implements_rules`),
     `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (`implements_rules`), `CONTRACT/hosts-ui.md` (`R-3YMM2`),
     and `CONTRACT/destructive-consent.md` (`R-MVW5B` `enforced_by` only) per `## Spec compliance` `### Must change`.
   - Remove `efforts/user-experience-tweaks/environment-sessions-show-internal-resource-name.md`, its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the `Host setup and connections` section count), and this
     plan's `TODO.md` entry in this final code PR.
4. **Effort brief discipline:**
   - This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched (do NOT edit `Status:`,
     direction, existing decisions, `## Review of ...`, or add new TODOs). Reassess the effort in the delivery report,
     explaining what you learned and recommending how much to take on next (and note that target-host facts on approval
     cards deliberately keep the exact name alone because `ApprovalSession` carries no host ID, including when an agent
     on another host asks to rename, stop, or restart an environment's session per `R-JQA2H`).

## Decisions already made

Do not silently reverse any of these settled decisions:

1. **Follow-up direction for environment names:** Use the friendly sidebar label alone (`<recipe> sandbox` or
   `<recipe> container on <host>`) for the hover card and the unavailable card's own explanation where it names the
   host; keep the exact resource name or alias on the unavailable card's version-mismatch advice (`R-SD8RV`) and
   troubleshooting line where it names the host; and show both the friendly label and the exact resource name or alias
   (`<friendly label> (<exact>)`) on an approval's requesting host, bulk question rows (or host headings where they name
   the host), Replace, Replace with, and Restart with skip-permissions questions on an existing session-owned
   environment, and Notifications (`rail_notices.rs`) that name such a host, because two sandboxes can share a recipe
   label and confirmations must never drop the exact target (`R-MVW5B`, `R-3YMM2`).
2. **Deliberate omission of target-host facts on approval cards:** Fact rows (`session's host`, `copied session's host`,
   `new session on host`, template `host`, `HostEdit`/`HostRemove` `host`) keep the exact resource name or alias alone.
   Only the requesting host gains the friendly label beside the exact name or alias (`ApprovalSession` carries
   `host_name` without a host ID in `farhelm-proto`. An agent on another host can still ask to rename, stop, or restart
   an environment's session (`R-JQA2H`); that card's `session's host` keeps the exact name or alias alone.)
3. **Keep local-host approval wording separate:** Do not change how the local host (`"this machine"`) is named on
   approval cards or in Notifications for ordinary (non-session-owned) hosts; local-host approval naming is tracked
   separately (`review_feedback_queue/this-machine-misleads-remote-agents.md`).
4. **Execution mode and review gate:** Explicit `no-workhorse` mode; per-PR review gate Option 4 (single fresh-context
   agent with the general charter on `gpt-6.3-astra` at `medium` reasoning effort, no skill; no per-PR spec-compliance
   review).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The two findings in `efforts/user-experience-tweaks/`
  (`waiting-request-headers-look-identical.md` and `environment-sessions-show-internal-resource-name.md`, including its
  `## Follow-up`), the settled scope/mode/review decisions above, and the `efforts/user-experience-tweaks.md` brief
  (ordinary code plan; leave the brief to plan review and keep `efforts/user-experience-tweaks/INDEX.md` and individual
  report files in step).
- **Binding repository constraints:** `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and
  validation", "Code rules"), `plans/AGENTS.md`, `plans/.agents/executing.md`, `website/AGENTS.md` ("Regular changes do
  not edit docs pages"), and the rules in `## Spec compliance` (notably `R-8H1WV`, `R-ZGZWJ`, `R-FAE6X`, `R-3PVQA`,
  `R-Q0PSB`, `R-V4DS0`, `R-XERM0`, `R-6DGH0`, `R-4VRJV`, `R-CA3FM`, `R-B9RH8`, `R-9V9W1`, `R-G5AX6`, `R-3YMM2`,
  `R-MVW5B`, `R-G7ACS`, `R-1QBY8`, `R-WCVME`, `R-Q8MNT`, `R-08DR0`, `R-BBMQG`, `R-07RYQ`, `R-N9C6S`, `R-V21EK`,
  `R-9KBGZ`, `R-EN4P4`, `R-48XTJ`, `R-A9CWW`, `R-VE9DD`, `R-DFYFM`, `R-P0J9P`, `R-JQA2H`, `R-SD8RV`, `R-V5WP6`,
  `R-645Y8`).
- **Planner-proposed implementation choices (with reasons and reuse analysis):**
  - **Reuse `HostSentence` directly instead of inventing a `HostLabel` enum:** `HostSentence` (`host_text.rs`) already
    derives `Clone, Debug, PartialEq, Eq`, already appends another sentence with per-part direction isolation and single
    escaping via `HostSentence::line(&Line::Sentence(...))` (`R-N9C6S`, `R-07RYQ`, `R-V21EK`), and already draws a
    one-part host identically to `host_text::element` via `HostSentence::label_element()`. Reusing `HostSentence` also
    avoids colliding with the existing unrelated `launcher::view::HostLabel` (name plus connection phase). Every
    provider's noun and container place wording comes from `crate::environment_ui::target_sentence` (`R-48XTJ`) via two
    small helpers (`environment_with_exact` and `full_name`) beside `label` in `hosts/identity.rs`. Do **not** alter
    `identity::row_name` or `identity::attention_name` (which use the 4-character suffix per `R-3YMM2` for Hosts and
    attention rows) or `environment::host_name` (which serves existing `quick_switcher`, `rename`, and `outcome`
    callers).
  - **Keep `session_pane::unavailable::notice` signature stable:** Have `Notice::of` call a private `notice_with_labels`
    helper taking `explanation_host: Option<&HostSentence>` and `detail_host: Option<&HostText>`, while
    `pub(crate) fn notice(host_name: Option<&HostText>, ...)` delegates to it. This preserves strict `R-N9C6S` isolation
    on environment explanations without churning `unavailable_tests.rs`, existing `environment_tests.rs` calls, or
    `goldens/session_pane.rs`.
  - **Reuse `Requester` and `Fact` for waiting headers (and `Requester::plain` for `AgentRequest::of`):** Add one pure
    exhaustive function `waiting_target(&ApprovalAction) -> Option<Fact>` in `approvals/model.rs` (sharing URL-site
    parsing with `facts()`), and have `waiting_header` in `approvals/region.rs` combine `summary`, that `Option<Fact>`,
    and `Requester::of(...)`. Untitled target sessions return `Fact::Identity("session ID", id)`, drawn short
    (`HostText::identity_abbreviated`) in the row and named whole (`HostText::identity`) in the accessible name
    (`R-9KBGZ`, `R-XERM0`), with no Copy. For `AgentRequest::of` (`host_add.rs`), use `Requester::plain` so its
    signature stays unchanged and neither `goldens/hosts.rs` nor `host_add_tests.rs` churns, because the helm refuses
    host verbs from inside an environment (`R-DFYFM`, `R-P0J9P`).
  - **Keep `from_line` and `waiting_header` environment names distinguishable:** Rather than letting `from_line`'s
    22%/36% truncating slot cut off `farhelm-sess-<tag>-…` before its distinguishing tail (`R-708AY`), let a compound
    environment requesting host wrap cleanly on `from_line` (whose wrapped height is already measured per `R-83KZX`) and
    in `waiting_header`. Keep `WAITING_MAX = 108.` so the card's height budget does not change, updating `R-ZGZWJ` and
    its comment to reflect wrapped headers.
  - **Extend `Arming::observe_card` cleanly after `approval-card-safety.md`:** `approval-card-safety.md` already passes
    `collections()` into `Card::of` and extends `Arming::observe_card` with the displayed custom agent name. Extending
    that same observation with the expanded card's `Option<HostSentence>` (using a stable element ID per approval, since
    `HostSentence`'s `PartialEq` includes its ID) reuses the exact pause and revision-bump path with zero new timers or
    watchers (`R-6DGH0`, `R-4VRJV`).
  - **Reuse `identity::full_name` in both plain Replace and `Launcher::yolo_asked`:** Switching `YoloAsk.host_name` and
    `Failure.yolo_allowed_on` from `HostText` to `HostSentence` lets both `replace_yolo::host_name` and
    `Launcher::yolo_asked` (`launcher/view/yolo_question.rs`) share `identity::full_name` with one-line changes and zero
    behavioral change for ordinary hosts.

### PR slicing (3 bite-sized PRs in one linear stack)

1. **PR 1 (`plan/approval-waiting-headers/01-environment-host-label-cards`):**
   - `crates/gui/farhelm-gui/src/hosts/identity.rs` and `crates/gui/farhelm-gui/src/hosts/identity/tests.rs`: add
     `environment_with_exact` and `full_name` returning `HostSentence`, update the stale module doc sentence, and add
     unit tests (ordinary host, local host, sandbox, container with/without place name, alias, blank exact name,
     RTL/control-char escaping).
   - `crates/gui/farhelm-gui/src/session_list/environment.rs` and `environment_tests.rs`: add `pub(crate) host_sentence`
     and `pub(crate) host_sentence_with_exact` delegating to `Environment::of` (keeping retired containers on
     `row_host_name`), with unit tests.
   - `crates/gui/farhelm-gui/src/session_list/summary.rs` and `summary_tests.rs`: switch `Fact::Host.name` to
     `Option<HostSentence>` via `environment::host_sentence`; update stale doc comments and add sandbox/container hover
     card tests.
   - `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` and `environment_tests.rs`: route `Notice::of` through a
     private `notice_with_labels` taking `explanation_host: Option<&HostSentence>` and `detail_host: Option<&HostText>`
     (keeping `pub(crate) fn notice` delegating to it); add sandbox and container tests verifying the friendly
     explanation, exact troubleshooting line, unchanged version-mismatch advice, and that a suspended container's detail
     line still has no host name.
   - Update `CONTRACT/environments-sandbox-sessions.md` (`R-9V9W1`), `CONTRACT/environments-containers.md` (`R-G5AX6`),
     `CONTRACT/session-status-row.md` (`R-Q8MNT` `enforced_by`), and `CONTRACT/session-view.md` (`R-08DR0`
     `enforced_by`).
   - Add a changelog fragment under `releasing/changelog.d/` covering friendly environment names.
2. **PR 2 (`plan/approval-waiting-headers/02-approval-waiting-headers-and-env-names`):**
   - `crates/gui/farhelm-gui/src/approvals/model.rs`, `card.rs`, `region.rs`, `answers.rs`, `host_add.rs`:
     - Add `requesting_host`, `Requester::plain`, and `waiting_target(&ApprovalAction) -> Option<Fact>` (sharing
       URL-site parsing with `facts()`) in `model.rs`.
     - Switch `Requester.host`, `LeadNote::RemoteLoopback.host`, `AnswerLabel::OnHostOnly`, `AnswerLabel::FromHost`, and
       `AnswerHelp::OwnHost` to `HostSentence` built via `requesting_host`; render via
       `HostSentence::line(&Line::Sentence(...))` / `HostSentence::label_element()` in `card.rs`, `region.rs`, and
       `host_add.rs` (`AgentRequest::of` using `Requester::plain` and `AgentRequest::requester` drawing `From host` via
       `HostSentence::label_element()` — type adaptation only, unchanged words for ordinary hosts).
     - Update `waiting_header` in `region.rs` to show summary, compact labelled target (`waiting_target`), asking
       session (quoted title or shortened bare ID), and requesting host, with a matching `HostSentence` accessible name
       carrying every part whole (including full entry-prefixed IDs per `R-9KBGZ`). Keep `WAITING_MAX = 108.` and update
       its comment.
     - Keep the distinguishing end of an environment host's exact name visible without truncation on both `from_line`
       (`card.rs`) and `waiting_header` (`region.rs`).
     - Pass the expanded card's requesting-host `Option<HostSentence>` (with a stable element ID per approval) from
       `Region::observe` to `Arming::observe_card` (`answers.rs`) so requesting-host label changes restart the 700 ms
       pause and bump `revision`.
     - Update affected doc/inline comments in `approvals/` so none become stale.
   - Update/add tests in `approvals/model_tests.rs`, `approvals/card_tests.rs`, and `approvals/region_tests.rs`.
   - Update `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` (`implements_rules` and `R-B9RH8`),
     `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` (`R-4VRJV`, `R-CA3FM`), and `CONTRACT/agent-cli-approvals.md`
     (`R-8H1WV`, `R-FAE6X`, `R-3PVQA`, `R-Q0PSB`, `R-ZGZWJ`).
   - Remove `efforts/user-experience-tweaks/waiting-request-headers-look-identical.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the `Requests and approvals` count).
   - Add a changelog fragment under `releasing/changelog.d/` for distinguishable waiting approval headers, and amend PR
     1's environment-names fragment if needed to mention approvals.
3. **PR 3 (`plan/approval-waiting-headers/03-confirmations-and-notices-env-names`):**
   - `crates/gui/farhelm-gui/src/session_list/bulk.rs`, `bulk_environment.rs`, `bulk_tests.rs`,
     `bulk_environment_tests.rs`: switch `bulk::host_name` and `Target.host_name` / `Row.host_name` to `HostSentence`
     (with a stable element ID per row) via `environment::host_sentence_with_exact`; render via
     `HostSentence::line(&Line::Sentence(...))`; update `bulk::host_name` docs; add sandbox/container bulk confirmation,
     reword, and skipped-row tests.
   - `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs`, `replace.rs`, `outcome.rs`, `launcher/entry.rs`,
     `launcher/view/yolo_question.rs`, `operations.rs`, `session_list/lifecycle_tests.rs`, `launcher/yolo_tests.rs`:
     switch `YoloAsk.host_name` and `Failure.yolo_allowed_on` to `HostSentence`, use `identity::full_name` in both
     `replace_yolo::host_name` and `Launcher::yolo_asked`, update stale doc comments, and add sandbox/container test
     coverage.
   - `crates/gui/farhelm-gui/src/rail_notices.rs` and `rail_notices/tests.rs`: map each notice's `HostView` once in
     `NoticesPanel::render` to `Option<HostSentence>` using `identity::environment_with_exact` for session-owned
     environments (leaving ordinary hosts on `HostText::from_host(host.name.as_str())`), append via
     `HostSentence::line(&Line::Sentence(...))`, and add sandbox and container notification tests.
   - Update `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`implements_rules`),
     `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (`implements_rules`), `CONTRACT/hosts-ui.md` (`R-3YMM2`),
     and `CONTRACT/destructive-consent.md` (`R-MVW5B` `enforced_by` only).
   - Remove `efforts/user-experience-tweaks/environment-sessions-show-internal-resource-name.md`, its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the `Host setup and connections` count), and this plan's
     `TODO.md` entry.
   - Amend PR 1's changelog fragment under `releasing/changelog.d/` so it accurately covers all updated surfaces.

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`,
`.agents/test-authoring.md` (supply `.agents/test-authoring.md` verbatim to the per-PR reviewer when tests change), and
`plans/.agents/outside-files.md`, "The maintainer's settings" (use boats or the SSH test worker when configured):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- Recorded nextest runs via `python3 scripts/record-test-run.py` covering the touched GUI modules:
  - PR 1: `hosts::identity`, `session_list::environment_tests`, `session_list::summary_tests`,
    `session_pane::unavailable_tests`, `session_pane::environment_tests`
  - PR 2: `approvals::` (`model_tests`, `card_tests`, `region_tests`, `answers_tests`, `host_add_tests`)
  - PR 3: `session_list::bulk`, `session_list::bulk_environment_tests`, `session_list::lifecycle_tests`,
    `launcher::yolo_tests`, `operations_tests`, `rail_notices::`
- Recorded GUI golden check (`scripts/check-gui-goldens.py`) to confirm unchanged ordinary-host golden scenes stay green
  (note: approval golden scenes show one request waiting and do not cover waiting headers, so rely on real-text-system
  region tests for waiting-header layout)
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
- `python3 -B scripts/spec-for check`
- `python3 -B scripts/todo-picker.py check`
- `python3 releasing/check-changelog.py format`
- `dprint check` on touched Markdown files

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, changing `farhelm-proto` wire types to
carry target host IDs on `ApprovalSession`, modifying how `farhelm-helm` computes `host_name`, changing local-host
naming on ordinary approval cards, or refactoring `hosts/identity::row_name` / `attention_name`), or if repeated
corrective reviews hit the same component, run a fresh-context review at your own model and effort using this exact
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

Supply the original request, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
stays within agreed scope is a routine fork: decide it after reassessment and log it as `DECISION`. Give any same-model
sub-agents bounded units within the outline; unapproved new mechanisms are outside their task, and if discovered
mid-unit they leave that part unimplemented and report the dependency back honestly.

## PR discipline and repository rules

- Use the `jjstack` skill to build the three-PR linear stack of draft PRs on `main@origin` (or on this plan's own open
  PRs when resuming — never another plan's PRs, and never rebase mid-stack or before delivery; see
  `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks:
  - `plan/approval-waiting-headers/01-environment-host-label-cards`
  - `plan/approval-waiting-headers/02-approval-waiting-headers-and-env-names`
  - `plan/approval-waiting-headers/03-confirmations-and-notices-env-names`
- Keep PRs as drafts; never mark ready and never merge. Restructure a PR in place rather than stacking a fixup PR on top
  (including an open PR from an earlier run of this plan).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit anything under `plans/` (`plans/AGENTS.md`, "Editing rules").
- Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"); leave a brief factual pointer note in `website/docs-notes.d/` only if a
  non-obvious gotcha could otherwise be missed during a future docs refresh.
- Before every push, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your claim id via
  `queue status`, push records before pushing the bookmark, and log pushed commits).

## Review gate

Before finishing each PR in the stack, delegate an independent review of that PR's changes to a **single fresh-context
agent with the general charter on `gpt-6.3-astra` at `medium` reasoning effort, no skill** (Option 4 — explicit demand).
Launch natively if your harness supports `gpt-6.3-astra` at `medium` reasoning effort natively, or through
`$scode-harness-shellout` otherwise; do not embed harness launch commands here.

Supply the reviewer with:

- the executing checkout's root (filled in at run time),
- the commit range or bookmark to review,
- the relevant goal, settled decisions, and acceptance criteria,
- the private output file path in your scratch directory where findings go,
- the full verbatim text of `.agents/test-authoring.md` whenever the PR changes tests or test fixtures (`AGENTS.md`,
  "Tests and validation"), and
- this complete review charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what the reviewer finds before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do NOT
commission a per-PR spec-compliance review; the unit of spec-compliance review is the whole stack at step 11. Because
this plan changes user-visible in-app wording (waiting approval header labels and friendly environment labels across
cards, confirmations, and notifications), run the single final holistic user-facing text review (`gemini-4-neon` at
`high` effort via Antigravity per `.agents/user-facing-text-review.md`) at step 11 right after the whole-stack
spec-compliance review.

## Decision logging

Log every major design or implementation decision in `log.md` (inside the `plan/approval-waiting-headers` record) as it
happens, tagged `DECISION` with the alternatives considered and why you chose the one you did.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct question, no harness question
tool, no approval prompt, no optional "want me to…?" offer (`plans/AGENTS.md`, "Unattended means no questions").

- Resolve routine implementation forks within agreed scope using the option that best fits the plan, its settled
  decisions, and the specs; log consequential choices as `DECISION`. Remove unnecessary planner-invented machinery if
  the agreed behavior and repository constraints still hold.
- Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that needs the
  maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") cannot be authorized by a review
  finding or decision log: push all consistent work and block via `plans/.agents/executing.md`, "Executing one plan",
  step 10 (`queue block`).
- Things the maintainer should know, effort reassessment, and possible follow-ups go into the delivery report as
  statements.

## Dependencies

Wait for these queued plans to land on `main` first (`INDEX.md` carries the matching `(after ...)` clause):

- `approval-card-safety.md` (threads `collections: &Collections` into `approvals::model::Card::of` and extends
  `Arming::observe_card` in `approvals/answers.rs` and `approvals/region.rs`)
- `hosts-panel-provisioning.md` (edits `hosts/identity.rs`)
- `launcher-recents-and-waits.md` (edits `launcher/entry.rs`)
- `sandbox-environment-errors.md` (edits `session_pane/unavailable.rs` and `rail_notices.rs`; transitively waits on
  `container-recipe-diagnostics.md` and `host-ssh-error-clarity.md`)
- `session-errors-and-retry.md` (edits `session_pane/unavailable.rs`; transitively waits on
  `session-list-nav-switcher.md`, which edits `session_list/bulk.rs`)

Note: `supervisor-launch-errors.md` also edits `entry()` in `rail_notices.rs` (for `StuckTrash`), which is a benign
textual overlap to watch during landing rebase rather than a structural dependency.

## Done criterion

The goal is achieved when all three draft PRs exist in one linear stack on the step-6 base, each has passed its
`gpt-6.3-astra` (`medium`) review gate and required validation checks, both kept findings are removed from
`efforts/user-experience-tweaks/` and its `INDEX.md`, this plan's `TODO.md` entry is removed in PR 3, and any
`## Decisions` entry is satisfied. Whole-stack spec-compliance review, holistic user-facing text review, and delivering
the report (including the `user-experience-tweaks` effort reassessment) are the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", step 11).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Planned paths** (3 shards — 371.8 KB must-read, 0.0 KB legacy):
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/hosts/identity.rs \
    crates/gui/farhelm-gui/src/hosts/identity/tests.rs \
    crates/gui/farhelm-gui/src/session_list/environment.rs \
    crates/gui/farhelm-gui/src/session_list/environment_tests.rs \
    crates/gui/farhelm-gui/src/session_list/summary.rs \
    crates/gui/farhelm-gui/src/session_list/summary_tests.rs \
    crates/gui/farhelm-gui/src/session_pane/unavailable.rs \
    crates/gui/farhelm-gui/src/session_pane/environment_tests.rs \
    crates/gui/farhelm-gui/src/approvals/model.rs \
    crates/gui/farhelm-gui/src/approvals/card.rs \
    crates/gui/farhelm-gui/src/approvals/region.rs \
    crates/gui/farhelm-gui/src/approvals/answers.rs \
    crates/gui/farhelm-gui/src/approvals/host_add.rs \
    crates/gui/farhelm-gui/src/approvals/model_tests.rs \
    crates/gui/farhelm-gui/src/approvals/card_tests.rs \
    crates/gui/farhelm-gui/src/approvals/region_tests.rs \
    crates/gui/farhelm-gui/src/approvals/CONTRACT.md \
    crates/gui/farhelm-gui/src/approvals/INTERNALS.md \
    crates/gui/farhelm-gui/src/session_list/bulk.rs \
    crates/gui/farhelm-gui/src/session_list/bulk_environment.rs \
    crates/gui/farhelm-gui/src/session_list/bulk_tests.rs \
    crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs \
    crates/gui/farhelm-gui/src/session_list/replace_yolo.rs \
    crates/gui/farhelm-gui/src/session_list/replace.rs \
    crates/gui/farhelm-gui/src/session_list/outcome.rs \
    crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs \
    crates/gui/farhelm-gui/src/launcher/entry.rs \
    crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs \
    crates/gui/farhelm-gui/src/launcher/yolo_tests.rs \
    crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md \
    crates/gui/farhelm-gui/src/operations.rs \
    crates/gui/farhelm-gui/src/rail_notices.rs \
    crates/gui/farhelm-gui/src/rail_notices/tests.rs \
    crates/gui/farhelm-gui/src/layers/CONTRACT.md \
    CONTRACT/agent-cli-approvals.md \
    CONTRACT/environments-sandbox-sessions.md \
    CONTRACT/environments-containers.md \
    CONTRACT/hosts-ui.md \
    CONTRACT/destructive-consent.md \
    CONTRACT/session-status-row.md \
    CONTRACT/session-view.md
  ```
- **Affected product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part agent-cli-approvals`
  - `python3 -B scripts/spec-for --part environments-sandbox-sessions`
  - `python3 -B scripts/spec-for --part environments-containers`
  - `python3 -B scripts/spec-for --part hosts-ui`
  - `python3 -B scripts/spec-for --part destructive-consent`
  - `python3 -B scripts/spec-for --part session-status-row`
  - `python3 -B scripts/spec-for --part session-view`
  - `python3 -B scripts/spec-for --part launch-agent-options`
  - `python3 -B scripts/spec-for --part notifications-notices`

### Must honor

- `CONTRACT/agent-cli-approvals.md` (`R-8H1WV`, `R-ZGZWJ`, `R-FAE6X`, `R-3C414`, `R-RNE2D`, `R-V4DS0`, `R-XERM0`,
  `R-3PVQA`, `R-Q0PSB`, `R-6DGH0`, `R-PMH0P`, `R-TV19V`, `R-NXJE0`, `R-J2DEK`, `R-ZT5HP`, `R-AVDHZ`, `R-WSGMQ`,
  `R-M9ZA5`, `R-J5RH7`, `R-YB8NV`, `R-TFNPP`), `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` (`R-B9RH8`), &
  `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` (`R-4VRJV`, `R-CA3FM`, `R-P3E9Z`, `R-83KZX`): Keep
  agent-controlled text (asking session titles, targets, host names) as labelled escaped data, never as Farhelm's own
  prose; keep session IDs distinct from titles and host names; keep the oldest request open first and waiting headers
  scrolling in their list below the card; restart the 700 ms answer pause whenever the expanded card's displayed
  requesting host label changes; keep Copy ID, raw references, and full target IDs on expanded cards intact; keep grant
  scope and helm host-ID authorization unchanged.
- `CONTRACT/environments-sandbox-sessions.md` (`R-9V9W1`, `R-N6RSX`, `R-4S0RT`, `R-708AY`),
  `CONTRACT/environments-containers.md` (`R-G5AX6`, `R-6BR2C`, `R-SKATX`), `CONTRACT/hosts-ui.md` (`R-3YMM2`, `R-TNNA4`,
  `R-6KH77`), & `CONTRACT/hosts-connection.md` (`R-SD8RV`): Name sandbox sessions `<recipe> sandbox` and container
  sessions `<recipe> container on <host>` on session metadata surfaces (hover card, unavailable-card own explanation
  where it names the host); keep the helm's version-mismatch advice (`R-SD8RV`), suspended/starting/deleting provider
  wording, and retired containerized sessions out of live environment labels; keep exact resource names or aliases on
  troubleshooting lines where named and alongside the friendly label on an approval's requesting host, bulk question
  rows (or host headings where they name the host), Replace/Replace with/Restart with skip-permissions questions, and
  rail Notifications that name such a host; leave Hosts and attention rows, host-command window notices (`R-V5WP6`),
  phone alerts (`R-645Y8`), the alias editor, the Suspend question, Rename, and the quick switcher unchanged; keep
  ordinary local hosts as `Local (this machine)` where they read so today.
- `CONTRACT/destructive-consent.md` (`R-MVW5B`, `R-G7ACS`, `R-FMMJV`, `R-X4PSX`), `CONTRACT/launch-agent-options.md`
  (`R-1QBY8`, `R-V6G9Y`), & `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-WCVME`): Never replace the full
  target host in bulk confirmations or Replace/Replace with/Restart with skip-permissions questions with a recipe label
  alone — show both the friendly label and the exact resource name or alias; reword open bulk questions in place when a
  target's displayed host label changes; preserve Replace's question answers, checks, and saved-setting note.
- `CONTRACT/session-status-row.md` (`R-Q8MNT`, `R-SEM24`, `R-G2PSX`, `R-Y12FT`), `CONTRACT/session-view.md` (`R-08DR0`),
  `CONTRACT/sessions-delete.md` (`R-BBMQG`, `R-CP3RF`), `CONTRACT/notifications-notices.md` (`R-W9SPS`, `R-T8NVH`,
  `R-D12S8`, `R-W070H`), `CONTRACT/notifications-alerts.md` (`R-645Y8`), `crates/farhelm-helm/src/notices/CONTRACT.md`
  (`R-068V0`), & `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-V5WP6`, `R-EN4P4`): Keep all summary card facts and
  full directory, unavailable-card remedies/diagnostics and missing-machine precedence, host-command window notices
  (`R-V5WP6`), phone alerts (`R-645Y8`), and bell notice titles/actions intact; leave `AgentEnvironmentLaunchFailed`
  untouched; keep `waiting_header` buttons on `keeps_focus_on_press()` so clicking a waiting header never moves keyboard
  focus onto a disappearing control.
- `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/global.md` (`R-BN9KY`, `R-569FE`), `CONTRACT/keyboard-focus.md`
  (`R-R6TZG`, `R-613A0`), `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-N9C6S`, `R-V21EK`, `R-7KPFS`,
  `R-BHA03`, `R-9KBGZ`, `R-95RYK`), & `crates/gui/farhelm-gui/INTERNALS.md` (`R-A9CWW`, `R-VE9DD`): Escape and
  independently direction-isolate every host-controlled string (`recipe`, `place_name`, resource name/alias, session
  title, target, URL site) through `HostSentence` and `HostText::identity`; expose all consent, warning, and status text
  to assistive technology (`R-R6TZG`) and keep keyboard focus behavior intact when choosing a focused waiting header
  (`R-613A0`); always name shortened IDs in full in accessible text (`R-9KBGZ`); set `min_w_0()` on shrinking children
  and use the real text system in layout-dependent tests.
- `INTERNALS.md` (`R-48XTJ`), `CONTRACT/helm-connection.md` (`R-G9KB0`), `crates/gui/farhelm-gui/src/store/CONTRACT.md`
  (`R-H800G`), `CONTRACT/agent-cli-environments.md` (`R-DFYFM`, `R-JQA2H`, `R-CH25D`, `R-8WQ9G`, `R-2YMN1`),
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (`R-P0J9P`), & `crates/farhelm-helm/src/environment/CONTRACT.md`
  (`R-MGEX3`): Dispatch all provider nouns and container place wording exclusively through
  `crate::environment_ui::target_sentence` with no per-provider branches in shared code; use the immutable recipe name
  (never optional display label); read the store when drawing; honor environment scope rules (confined agents never
  reach host verbs per `R-DFYFM`/`R-P0J9P`, while agents on other hosts keep ordinary approval rules for environment
  sessions apart from listed refusals per `R-JQA2H`/`R-2YMN1`); retire prior approval button snapshots whenever the
  expanded card's displayed requesting host changes.

### Must change

Routine spec alignments and manifest updates (every edit follows directly from settled behavior and none qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer"):

1. **`R-9V9W1` (`CONTRACT/environments-sandbox-sessions.md`)** — _PR 1; follows directly from settled follow-up_:
   - **Summary:** unchanged.
   - **Current Detail:**
     `The label is the recipe's name followed by "sandbox". For the host row in Hosts and attention, see R-3YMM2.`
   - **Proposed Detail addition** (append after `The label is the recipe's name followed by "sandbox".`):
     `Session metadata uses this label, including the hover summary card and the unavailable-host card's own explanation where it names the host. Two parts of that card keep the exact resource name or alias: the helm's version-mismatch advice (R-SD8RV) and the troubleshooting line where it names the host.`
   - **`enforced_by`:** Append the new sandbox hover-card test in `session_list/summary_tests.rs` and unavailable-card
     test in `session_pane/environment_tests.rs`.
2. **`R-G5AX6` (`CONTRACT/environments-containers.md`)** — _PR 1; follows directly from settled follow-up_:
   - **Summary:** unchanged.
   - **Current Detail:** no detail prose.
   - **Proposed Detail:**
     `The hover summary card uses this label too. Where the unavailable-host card's own explanation names the host, it uses this label. Two parts of that card keep the exact resource name or alias: the helm's version-mismatch advice (R-SD8RV) and the troubleshooting line where it names the host.`
   - **`enforced_by`:** Append the new container hover-card test in `session_list/summary_tests.rs` and unavailable-card
     test in `session_pane/environment_tests.rs`.
3. **`R-Q8MNT` (`CONTRACT/session-status-row.md`)** — _PR 1; mechanical `enforced_by` update only_:
   - Append the new environment hover-card test in `crates/gui/farhelm-gui/src/session_list/summary_tests.rs`.
4. **`R-08DR0` (`CONTRACT/session-view.md`)** — _PR 1; mechanical `enforced_by` update only_:
   - Append the new unavailable-card environment naming test in
     `crates/gui/farhelm-gui/src/session_pane/environment_tests.rs`.
5. **`crates/gui/farhelm-gui/src/approvals/CONTRACT.md` manifest** — _PR 2; manifest honesty_:
   - Add `"R-9V9W1"`, `"R-G5AX6"`, and `"R-3YMM2"` to `implements_rules`.
6. **`R-B9RH8` (`crates/gui/farhelm-gui/src/approvals/CONTRACT.md`)** — _PR 2; follows directly from settled request_:
   - **Current Summary start:** `Target and clone-source IDs show in full with Copy;`
   - **Proposed Summary start:** `On the expanded card, target and clone-source IDs show in full with Copy;`
   - **Current Detail first sentence:**
     `Target and clone-source IDs stay in full in single-line identity facts with Copy.`
   - **Proposed Detail first sentence + addition:**
     `On the expanded card, target and clone-source IDs stay in full in single-line identity facts with Copy. A waiting header may name an untitled target by its shortened ID (R-8H1WV); it offers no Copy, and choosing it only opens the card.`
7. **`R-8H1WV` (`CONTRACT/agent-cli-approvals.md`)** — _PR 2; follows directly from settled request_:
   - **Current Summary:**
     `The oldest request opens first and the others are headers below it; a selected header stays expanded until its request is answered or expires. The card shows how many wait and the shortcut that focuses it.`
   - **Proposed Summary:**
     `The oldest request opens first and the others are headers below it, each naming its action, its target if it has one, the asking session and that session's host; a selected header stays expanded until its request is answered or expires. The card shows how many wait and the shortcut that focuses it.`
   - **Proposed Detail addition** (after `Requests from other hosts are among the headers.`):
     `Each waiting header shows the action, a short labelled target when the action has one, the asking session and its host. A session is named by its quoted title or, without one, by its shortened bare ID. The row may cut long values, keeping the end of an environment host's exact name visible. The header's accessible name carries them whole, including any complete entry-prefixed ID (R-9KBGZ). All of these values are labelled data (R-V4DS0).`
   - **`enforced_by`:** Append the new waiting-header disambiguation and untitled-requester accessible-name tests in
     `approvals/region_tests.rs` and `approvals/model_tests.rs`.
8. **`R-FAE6X` (`CONTRACT/agent-cli-approvals.md`)** — _PR 2; follows directly from settled follow-up_:
   - **Current Summary:** `A card names the requesting session and its host, the action, and its target.`
   - **Proposed Summary:**
     `A card names the requesting session and its host, the action, and its target. The host of a requesting sandbox or container session is named by both its environment label and its exact resource name or alias (detail).`
   - **Current Detail:** no detail prose.
   - **Proposed Detail:**
     `While the host registry lists it, a session-owned sandbox or container that asks reads <recipe> sandbox (<exact>) or <recipe> container on <host> (<exact>). <exact> is the name the request carries: the alias the environment had when it asked, or else its resource name (R-3YMM2). This covers the From line, the waiting header, the loopback note, and the Always allow buttons and their help. Fact rows keep the exact name or alias alone. Why: two environments can share a recipe.`
   - **`enforced_by`:** Append the new environment requesting-host tests in `approvals/model_tests.rs`,
     `approvals/card_tests.rs`, and `approvals/region_tests.rs`.
9. **`R-3PVQA` (`CONTRACT/agent-cli-approvals.md`)** — _PR 2; follows directly from settled follow-up_:
   - **Summary:** unchanged.
   - **Current Detail first clause:** `The compact From line shows the host, isolated;`
   - **Proposed Detail first clause:**
     `The compact From line shows the host (named as in R-FAE6X, keeping the end of an environment's exact name visible without truncating it away), isolated, and whole on hover and in its accessible name;`
   - **`enforced_by`:** Append the new From-line environment host test (two same-recipe sandboxes at 660 px and narrow
     widths) in `approvals/card_tests.rs`.
10. **`R-Q0PSB` (`CONTRACT/agent-cli-approvals.md`)** — _PR 2; follows directly from settled follow-up_:
    - **Summary:** unchanged.
    - **Current Detail first sentence:**
      `The button sits beside the fleet-wide Always allow and uses the requesting host's display name, escaped, as peer text.`
    - **Proposed Detail first sentence:**
      `The button sits beside the fleet-wide Always allow and names the requesting host as the From line does (R-FAE6X), escaped, as peer text.`
11. **`R-ZGZWJ` (`CONTRACT/agent-cli-approvals.md`)** — _PR 2; follows directly from settled request_:
    - **Current Summary sentence:** `Other requests scroll in their own list of about three headers below the card.`
    - **Proposed Summary sentence:**
      `Other requests scroll in their own short list below the card, about three one-line headers tall.`
12. **`R-4VRJV` (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`)** — _PR 2; follows directly from `R-6DGH0`
    (unchanged)_:
    - **Current Summary parenthesis** (before `approval-card-safety.md`, which adds a custom agent's displayed name):
      `(including the Stop target's displayed status, tab count or freshness)`
    - **Proposed Summary parenthesis** (after both plans):
      `(including the Stop target's displayed status, tab count or freshness, a custom agent's displayed name, or the requesting host's displayed name)`
    - **Current Detail second sentence:**
      `A change in the Stop information restarts the pause even when the buttons stay put.`
    - **Proposed Detail second sentence** (after both plans):
      `A change in the Stop information, in a custom agent's displayed name or in the requesting host's displayed name restarts the pause even when the buttons stay put.`
    - **`enforced_by`:** Append the new environment host-label change pause test in `approvals/region_tests.rs`.
13. **`R-CA3FM` (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`)** — _PR 2; follows directly from `R-FAE6X` and
    `R-B9RH8`_:
    - **Current Summary:**
      `The From line keeps requester host, title and shortened ID as separate host-text elements; the ID is cut only between whole escape spellings, hover and accessible text keep it complete, and target IDs stay full.`
    - **Proposed Summary:**
      `The From line keeps requester host, title and shortened ID as separate elements, and the host is a host sentence when a session-owned environment asks (R-FAE6X); the ID is cut only between whole escape spellings, hover and accessible text keep it complete, and target IDs on the expanded card stay full.`
    - **Proposed Detail addition:**
      `For a session-owned environment the host is one host sentence holding its label and its exact name or alias (R-FAE6X), with each host value isolated on its own (R-N9C6S, R-V21EK).`
14. **`crates/gui/farhelm-gui/src/layers/CONTRACT.md` manifest** — _PR 3; manifest honesty_:
    - Add `"R-9V9W1"` and `"R-G5AX6"` to `implements_rules` (`hosts-ui` is already in `implements`).
15. **`crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` manifest** — _PR 3; manifest honesty_:
    - Add `"R-3YMM2"` to `implements_rules` (`launcher/launch` owns `launcher/view/yolo_question.rs`, which draws
      `ask.host_name` in Replace, Replace with, and Restart with skip-permissions questions).
16. **`R-3YMM2` (`CONTRACT/hosts-ui.md`)** — _PR 3; follows directly from settled follow-up_:
    - **Current Summary ending:** `Surfaces identifying the resource keep its exact name (detail).`
    - **Proposed Summary ending:**
      `Surfaces identifying the resource keep its exact name, and the ones listed in detail show the environment's label beside it.`
    - **Current Detail ending:**
      ``Details, diagnostics, Delete confirmation (R-8ZHNE) and `farhelm agent hosts` (R-J62NK, R-W3J69) keep exact resource names wherever they identify the resource.``
    - **Proposed Detail addition:**
      `While the host registry lists a session-owned environment, these show both its label (R-9V9W1, R-G5AX6) and its exact resource name or alias: an approval's requesting host (its card, waiting header, loopback note, and Always allow buttons), a bulk question's rows or host headings where they name the host, the skip-permissions question of Replace, Replace with and Restart with, and a notice in the rail's Notifications panel that names its host. Two environments can share a recipe, so the label alone never identifies the target (R-MVW5B). Target-host facts on an approval card keep the exact resource name or alias alone. A host command's window notice keeps the label from Hosts (R-V5WP6), and phone alerts keep the display name (R-645Y8).`
    - **`enforced_by`:** Append the new environment naming tests in `hosts/identity/tests.rs`,
      `session_list/bulk_tests.rs`, `session_list/bulk_environment_tests.rs`, `session_list/lifecycle_tests.rs`,
      `launcher/yolo_tests.rs`, and `rail_notices/tests.rs`.
17. **`R-MVW5B` (`CONTRACT/destructive-consent.md`)** — _PR 3; mechanical `enforced_by` update only (no rule text
    change)_:
    - Append the new environment bulk-confirmation host-label test in `session_list/bulk_tests.rs`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Wire/persisted compatibility or snapshot fixtures: No wire or persisted format change; ordinary-host GUI golden
     scenes are unaffected, and `scripts/check-gui-goldens.py` verifies no unintended golden drift.
  2. Surviving restart or running session after update: No.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No (`farhelm agent hosts` keeps exact names).
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes (display and pause trigger)** —
     adds labelled requester/target text to waiting approval headers, shows friendly environment labels alongside exact
     resource names/aliases on approval requesting hosts (card, waiting header, loopback note, Always allow buttons),
     bulk confirmation rows (or host headings where they name the host), and Replace/Replace with/Restart with
     skip-permissions questions, and extends the 700 ms answer pause to requesting-host label updates on waiting
     approval cards. Opened `CONTRACT/agent-cli-approvals.md`, `CONTRACT/destructive-consent.md`,
     `CONTRACT/launch-agent-options.md`, `CONTRACT/environments-sandbox-sessions.md`,
     `CONTRACT/environments-containers.md`, `CONTRACT/hosts-ui.md`, `CONTRACT/hosts-connection.md`,
     `CONTRACT/security.md`, `CONTRACT/session-status-row.md`, `CONTRACT/session-view.md`,
     `CONTRACT/notifications-notices.md`, `CONTRACT/notifications-alerts.md`, `CONTRACT/agent-cli-environments.md`,
     `CONTRACT/keyboard-focus.md`, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`,
     `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`, `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`,
     `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`,
     `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`,
     `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, and `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`.
     Adding `implements_rules` entries on `approvals/CONTRACT.md`, `layers/CONTRACT.md`, and
     `launcher/launch/CONTRACT.md` closes all three missing manifest edges (`R-9V9W1`, `R-G5AX6`, `R-3YMM2`).
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules" (`R-48XTJ`): No — all environment wording
     flows through `crate::environment_ui::target_sentence`.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Satisfied — no new asynchronous
  operation or overlapping action is introduced; waiting header clicks switch the expanded card synchronously and re-arm
  the 700 ms answer pause, while all existing confirmation dialogs and operation locks remain unchanged.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11, and
handle any follow-up edits under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed
above that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). Verified local text and spec corrections do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
