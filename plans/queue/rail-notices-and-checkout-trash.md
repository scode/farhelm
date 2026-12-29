# Improve rail notice context, retry progress, and Checkout Trash diagnostics

**Executor effort estimate:** Medium — spans three focused draft PRs across proto, supervisor, helm, and GUI using
additive wire/JSON fields and existing UI helpers, with targeted unit/GUI tests and golden checks.

Give rail notifications clear remedies, ticking ages with full local timestamps, session context, live Trash retry
progress (mirrored in Checkout Trash) with specific unavailable reasons, and one-click path copying for left-behind
checkouts; show host and session context plus Copy path in the Delete notice band; show `"Size unknown"` for unmeasured
Trash checkouts and totals when nothing was measured; and name blocking sessions when Trash refuses to delete a folder.

## Checkout

This goal runs inside the checkout the executing session runs in, which must be a checkout of `scode/farhelm`. The
checkout is the nearest Git worktree or jj workspace containing the executing session's working directory (a `.git` file
counts as well as a `.git` or `.jj` directory). That is the innermost checkout; never fall back to an enclosing checkout
if the nearest one fails.

Before doing anything else — and before starting the resume protocol or writing any file — verify that at least one
remote of that nearest checkout points at `scode/farhelm` on GitHub (comparing host, owner, and repository name; SSH and
HTTPS URLs match, with or without `.git`). If it does not, stop immediately, write nothing (not even the working log),
and tell the caller to start this goal from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Dependencies

Wait for these plans to land on `main` before starting this plan
(`(after session-errors-and-retry.md, supervisor-launch-errors.md, sandbox-environment-errors.md, launcher-recents-and-waits.md, supervisor-session-and-checkout-copy.md)`):

- `session-errors-and-retry.md` edits `crates/farhelm-helm/src/sessions.rs`, `crates/farhelm-helm/src/notices.rs`, and
  `crates/farhelm-supervisor/src/service/core.rs`.
- `supervisor-launch-errors.md` edits `crates/farhelm-supervisor/src/checkout_trash.rs`,
  `crates/gui/farhelm-gui/src/trash/dialog.rs`, `crates/gui/farhelm-gui/src/trash/listing.rs`,
  `crates/gui/farhelm-gui/src/rail_notices.rs`, `CONTRACT/checkouts-trash.md`, and `CONTRACT/notifications-notices.md`
  (adding current on-disk path + plain `components::copy_button` on stuck Trash rows and rail notices).
- `sandbox-environment-errors.md` edits `crates/gui/farhelm-gui/src/rail_notices.rs` (`late_entry`, using
  `HostSentence::host_lines` for failure notices while keeping `NoticeContent::LateDelete` with `problem: None` on
  `.host(...)`).
- `launcher-recents-and-waits.md` edits `crates/gui/farhelm-gui/src/launcher/launch.rs` (where PR 2 captures the source
  session title for **Replace with**).
- `supervisor-session-and-checkout-copy.md` edits `crates/farhelm-supervisor/src/service/teardown.rs` and
  `crates/farhelm-supervisor/src/service/core.rs`.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/rail-notices-and-checkout-trash` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). The working log is `log.md` in the directory that
command prints, and `notes/` beside it holds artifacts for later claimers. Never put the log beside the checkout.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/rail-notices-and-checkout-trash/*` PRs exist on GitHub, read the entire log, the open PRs, and any `## Decisions`
section on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was pushed), and
resume from where the earlier run left off per `plans/.agents/executing.md`, "Executing one plan", step 7. If neither
`log.md` nor open plan PRs exist, this is a fresh start. Push records before every GitHub-mutating step per
`plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`, "Executing one plan",
step 9.

## Execution mode

Explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit `no-workhorse` choice is the maintainer's instruction to stop it
  immediately before continuing.
- Sub-agents at your own model and effort are allowed and worth considering whenever independent work can finish sooner
  without costing quality, at your judgment. Concurrent writers that might conflict may run in separate Git worktrees or
  jj workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents
  with explicit model and effort where supported, and use `$scode-harness-shellout` when a required model is not
  available natively.
- Exempt reviews and required sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded in
  `## Per-PR review gate`; scope reassessment runs at your own model and effort; and every sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of a Blocked question or delivery
  report, the whole-stack spec-compliance review at step 11, and the holistic user-facing text review at step 11) is
  exempt from any delegation ban and never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` watchdog immediately after the resume protocol and before any delegation, and keep it
running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-rail-notices-and-checkout-trash-watchdog.json` in the parent
  directory of the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the
  outermost `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take
  its parent directory) — never inside the `plan/rail-notices-and-checkout-trash` record directory
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restart the sampler with it added). Use the 60-second interval and default alert levels (filesystem under 5 GiB free
  or under a quarter of its size for filesystems smaller than 20 GiB, or under 10% free while also under 20 GiB; memory,
  including any cgroup limit, under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first,
  then run `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample` as two separate
  `skillette-codex-wake-on-exit` runs (`skillette` skill), then run `check`. On exit 10, acknowledge and arm a fresh
  observer; after `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`,
  and arm a new sampler; then run `check` and act. (`codex exec` uses the fallback below.)
- **Verification:** Once per session before starting the real monitors, prove the mechanism on throwaway status files in
  your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing a sampler via its
  status-file `pid` reports an exit, and `--stall-after 2` with an observer armed first produces `STALE` within two
  sample intervals. Stop the throwaway runs afterwards.
- **Acting on it:** On `ALERT`, `WORSE`, or a failing `check`: stop launching new delegates, remove gated worktrees and
  build caches this run owns, wait for or kill the delegate most likely responsible, and resume launches only once
  `check` passes. If nothing the run owns can free enough, log the shortage as a blocker (and unclaim per
  `plans/.agents/executing.md` if disk cannot be cleared). On `STALE`, `ERROR`, monitor exit, or a failed heartbeat or
  source check: pause launches until monitoring is restored and `check` passes (kill any hung sampler before starting a
  replacement; if it dies again before writing a sample or a source stays unreadable, log a blocker and keep launches
  paused). `RECOVERED` or `FRESH` needs only `check`. Run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither delivery mechanism or verification fails, log that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches pause
  until available. Record monitor handles, status and watched paths, and delivery mechanism in `log.md` and handoff
  notes. If the status file's heartbeat is still fresh when a session starts, stop the earlier session's monitors (via
  recorded handles or the status file's `pid`) before starting yours, and run `check` before the first launch on resume.
  Stop owned monitors when the plan closes (`plans/.agents/executing.md`, "Executing one plan", step 12).

## Goal and acceptance criteria

Resolve seven verified findings from `efforts/user-experience-tweaks/` across three focused draft PRs in one linear
stack:

1. **`session-limit-notice-omits-remedy.md` (PR 1):**
   - In `crates/gui/farhelm-gui/src/rail_notices.rs` (`session_limit_entry`), update the unresolved session-ceiling
     notice wording so users learn how to recover hidden sessions and what is affected:
     - **Host session limit (`NoticeContent::HostSessionLimit`, unresolved):** State that this host has more than 500
       sessions (`LIST_SESSIONS_CAP`), that only the newest 500 by creation time are shown (so older sessions —
       including ones still running — may be hidden), and that deleting sessions you no longer need brings older ones
       back (replacing `"older ones aren't accessible in Farhelm"`).
     - **Fleet session limit (`NoticeContent::FleetSessionLimit`, unresolved):** State that Farhelm shows only 500
       sessions across all hosts in the full list, that choosing one host can show sessions the full list leaves out,
       that choosing Running, Waiting, or Idle does the same for sessions that have not ended (`R-0BYNZ`), and that
       deleting sessions you no longer need frees room. Do not suggest search: the quick switcher searches only the
       capped snapshot (`R-SXMET`).
     - Keep past-tense wording for resolved ceiling notices and keep the **Send feedback** button (`R-B3WX3`,
       `R-C3EGT`).
2. **`trash-retry-now-shows-no-progress.md` (PR 1):**
   - Track per-host in-flight Trash delete checkout IDs in `crates/gui/farhelm-gui/src/trash.rs` inside the per-session
     `Kept` state (adding IDs only when the delete operation actually starts, clearing when that host's request settles,
     and resetting with the UI session per `R-PFA82`/`R-KD04V`) and expose them on `HostSnapshot`
     (`crates/gui/farhelm-gui/src/trash/listing.rs`).
   - Add a `RetryState` enum in `crates/gui/farhelm-gui/src/trash/listing.rs` returned by
     `Snapshot::retry_state(&self, host: i64, id: &str)` (with `Snapshot::retry_target` delegating to it so availability
     has one source of truth, `R-KJ5VF`), evaluated in this exact precedence order so no state reports a false reason
     (`R-MF0AN`, `R-63DS4`, `R-8P5AM`):
     1. If `!self.hosts_known`:
        - `self.hosts_error.is_some()` → `ReadFailed` (registry unavailable with an error — never `Checking`,
          `R-MF0AN`);
        - otherwise → `Checking` (registry not yet read).
     2. Look up `host` in `self.hosts`: if absent or `!host.connected` → `Disconnected` (decided _before_ `Checking`,
        because disconnected hosts also have `host.pending == true`).
     3. On the connected host, check `Retrying` _before_ `Checking` (because three-second rechecks of a removing host
        under `R-63DS4` set `host.pending == true` each time and must not replace `"Retrying…"` with `"Checking"`): if
        `host.in_flight_ids` contains `id` OR `host.listed()` has checkout `id` with `removing == true` → `Retrying`.
     4. If `host.pending` → `Checking` (this host's Trash read is in flight).
     5. Inspect `host.listing`:
        - `None` or `Some(Err(_))` → `ReadFailed` (connected host's last Trash read failed);
        - `Some(Ok(listing))` with `!listing.reports_retired` → `HostNeedsUpdate` (connected older supervisor that does
          not report accepted cleanup);
        - `Some(Ok(listing))` with `selection_size(listing) > MAX_SELECTION` → `TooManyCheckouts`;
        - checkout `id` absent or `stuck.is_none()` → `Unavailable` (settled capable listing no longer shows this
          checkout as stuck).
     6. Operation guards:
        - `self.delete_in_flight` → `BusyOtherCleanup` (another Trash delete is in flight in this window);
        - `host.busy` → `HostBusy` (another operation holds this host's own key, such as an update or host removal).
     7. Otherwise → `Ready(Target)`.
   - In `crates/gui/farhelm-gui/src/rail_notices.rs` (`Actions`, `entry`, `actions_row`):
     - When `!notice.resolved` and `actions.retry` is `RetryState::Retrying`, show a clear `"Retrying…"` progress line
       in the notice (preserving the last failure text until a settled listing resolves or updates it per `R-B0B63`,
       `R-W86AT`, `R-C5M3Z`), label the disabled Retry button `"Retrying…"` with hover help explaining cleanup is
       retrying for this checkout, and keep **Open Trash** active.
     - For every other unavailable `RetryState`, keep the disabled `"Retry now"` button with hover help naming the
       specific reason that applies instead of the generic `"Can't retry right now"` line (`ReadFailed` and
       `HostNeedsUpdate` point to **Open Trash**).
     - Test every `RetryState` variant in a table test in `trash/listing/tests.rs` (including failed registry read,
       failed host read, disconnected host with `pending == true`, removing checkout while `pending == true`, older
       supervisor without `reports_retired`, host busy, other cleanup busy, over `MAX_SELECTION`, and no longer stuck)
       and test each variant's hover help in `rail_notices/tests.rs`.
     - Preserve the current on-disk path and plain `Copy path` button added by `supervisor-launch-errors.md`.
   - In `crates/gui/farhelm-gui/src/trash/dialog.rs` (`entry` and `layout`):
     - When a stuck checkout's ID is in `host.in_flight_ids` (and `checkout.removing` is not yet set), label its
       unavailable button `"Retrying…"` with an accessible name and hover help that match the rail's (`R-KJ5VF`), so
       opening Trash while a retry is in flight never shows `"Retry"` beside `"Retrying…"` in the rail.
     - Include each checkout's in-flight state in `layout` (hashing `host.in_flight_ids.contains(&checkout.id)` per
       checkout rather than `delete_in_flight` alone, because hosts settle independently and the label change can change
       the button's width, `R-3N7MJ`).
     - Test in `crates/gui/farhelm-gui/src/trash/dialog/tests.rs` that a stuck row reads `"Retrying…"` while its ID is
       in flight and restores `"Retry"` once settled, and extend
       `the_fingerprint_covers_everything_drawn_but_sizes_and_reads` to cover per-checkout in-flight state.
3. **`delete-notice-omits-host-or-session.md`, `rail-notices-lack-date-and-session.md`, and
   `left-behind-folder-path-not-copyable.md` (PR 2):**
   - **Additive structured left-behind paths (`R-GHG95`, `R-62WE3` — no protocol bump, no DB migration):**
     - Add `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub notice_paths: Vec<String>` to
       `ControlMsg::SessionDeleted`, `ControlMsg::SessionDeletedOrSealed`, and `SessionDeleteOutcome`, and
       `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub delete_notice_paths: Vec<String>` to
       `SessionReplaceReply` in `crates/farhelm-proto/src/lib.rs`.
     - In `crates/farhelm-supervisor/src/service/teardown.rs`, collect each left-behind folder path reported by
       `Planned` (`path`), `ArchiveSkipped` (`path`, plus `destination` when
       `may_have_moved == Some(Some(destination))`), and `late_released` (`late.path`), preserving order and
       deduplicating. Podman warnings and discard-queue notices add no paths. Return `notice_paths` on
       `SessionDeleteOutcome`.
     - In `crates/farhelm-supervisor/src/service/handlers.rs`, forward `notice_paths` into `ControlMsg::SessionDeleted`
       and `ControlMsg::SessionDeletedOrSealed` (sending an empty `notice_paths` list when a sealed session's teardown
       failed or the supervisor was already sealed per `R-BDF96`; the helm discards the sealed notice on its side per
       `R-T4580`/`R-44QNG`).
     - In `crates/farhelm-helm/src/client.rs`, forward `notice_paths` out of `ControlMsg::SessionDeleted` into
       `SessionDeleteOutcome` (`delete_session_fenced`) and out of `ControlMsg::SessionDeletedOrSealed` from
       `delete_session_or_seal`.
     - In `crates/farhelm-proto/src/notices.rs`, add two additive fields to `NoticeContent::LateDelete`:
       - `#[serde(default, skip_serializing_if = "Option::is_none")] pub session_title: Option<String>` (for cleanup
         notices where `problem` is `None`; keep `LateProblem.session_title` untouched for backward compatibility with
         persisted `helm.db` rows, and add a helper resolving the session title from `problem` or `session_title`);
       - `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub paths: Vec<String>` (the left-behind paths).
     - In `crates/farhelm-helm/src/notices.rs`, add one path-cleaning helper used for both the saved notice and the app
       reply so the band and bell always agree: drop empty strings and duplicates, cap how many paths are kept (e.g.,
       16), and drop whole any path over 4,095 bytes (the longest path a supported host can open, matching
       `working_copies::MAX_ADMITTED_CHECKOUT_PATH` plus archive growth); **never** shorten a path with
       `bounded_late_text`, because the app offers it for copying (`R-039HR`, `R-BN9KY`; the notice's `detail` still
       names it). Update `persist_cleanup_notice` and `HelmStore::record_late_delete` to persist `session_title`
       (bounded with `bounded_late_text`) and the cleaned `paths`.
     - Update every caller of `persist_cleanup_notice` (`crates/farhelm-helm/src/sessions.rs` for `delete_session` and
       `replace_session`, `crates/farhelm-helm/src/agent_requests.rs` for agent delete, and
       `crates/farhelm-helm/src/sessions/sandbox.rs` for `observe_expired_delete`) to reuse `listed_title` (or
       `shown.title` with session-ID fallback in `agent_requests.rs`, passing the captured title into
       `observe_expired_delete`) and pass the cleaned `notice_paths`.
     - Forward the cleaned `notice_paths` on the app's `SessionDeleteOutcome` and as `delete_notice_paths` on
       `SessionReplaceReply`. Clear `notice_paths` on the agent's Delete reply in
       `crates/farhelm-helm/src/agent_requests.rs` (just as `notice_id` is omitted there per `R-CJASV`) and assert it in
       `agent_delete_preserves_the_card_guard_and_checkout_notice`. Add a unit test for the path-cleaning helper (empty,
       duplicate, over-long, and over-count entries, preserving kept paths byte for byte), and extend the `save = false`
       branches of `timely_delete_notice` and `timely_replace_notice` in `crates/farhelm-helm/src/sessions_tests.rs` to
       assert that `notice_paths` / `delete_notice_paths` remain in the reply when saving the bell notice fails.
   - **Rail bell ticking ages, Delete session title, and Copy path (`crates/gui/farhelm-gui/src/notices_bell.rs`,
     `crates/gui/farhelm-gui/src/rail_notices.rs`):**
     - Extract the relative-age `StatusMark` helper from `crates/gui/farhelm-gui/src/notices_bell.rs` into one shared
       helper reused by both `notices_bell.rs` (`"Sent <stamp>"`) and `rail_notices.rs` (`"Raised <stamp>"`), keeping
       the `"now"` / `"<N> ago"` format with full local timestamp in hover help and accessible name (`R-ACM8Z`), and
       placing that help with `.beside_menu()` in both panels (`R-N5WFK`).
     - Hold one `ticker::clock(cx)` handle on `NoticesPanel` for as long as the panel is open so ages advance on the
       shared 30-second clock without a store push (`R-6JJR1`, `R-S3PJN`). Read `local_time::zone(cx)` and
       `age::seconds(ticker::wall_now(cx))` once per `NoticesPanel::render` and pass them down (`R-Y3VKS`). Show the
       raised age on `late_entry`, `announcement_entry`, and `feedback_notice_entry` (`StuckTrash` keeps its
       `"Last failed <minute>"` line). Add a test proving an open panel's age advances on the executor clock with no
       store change.
     - Update `late_entry` to take `session_title: Option<&str>` so both failed/unconfirmed problem notices and
       successful Delete/Replace cleanup notices display `Session: <title>` (while whole-environment failures and legacy
       stored notices without a title omit the line, preserving `R-BBMQG` and `R-3575J`). Preserve
       `sandbox-environment-errors.md`'s `.host(...)` vs `.host_lines(...)` choice in `late_entry`.
     - When `NoticeContent::LateDelete` carries `paths`, render each path in monospace `HostText` beside a plain
       `components::copy_button` (`"Copy path"`, `HoverHelp::tooltip("Copy folder path").beside_menu()`,
       `.keeps_focus_on_press()`, counting clipboard writes via `write_clipboard` per `R-1JGRX`/`R-KB6F9`, silent on
       failure per `R-3FK26`, keeping the panel open and placing help beside the menu per `R-N5WFK`; do not use
       `copy_button_then` or `CopyFeedback`). Give each button a distinct accessible name including the path (via
       `HostSentence::accessible_name()`) when a notice lists multiple paths (such as an uncertain archive move naming
       original and destination).
   - **Delete notice band host/session context and Copy path
     (`crates/gui/farhelm-gui/src/session_list/delete_notice.rs`, `delete.rs`, `replace.rs`, `environment_delete.rs`,
     `crates/gui/farhelm-gui/src/launcher/launch.rs`, `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`):**
     - Capture the session's title (`row.info.title`) and host display name (resolved through
       `hosts::identity::display_name`, never raw `HostView.name`, so `"Local (this machine)"` and host aliases hold per
       `R-TNNA4`/`R-SD8RV`) before dispatch for ordinary Delete (`delete.rs`, single and bulk), plain Replace
       (`replace.rs`), Replace with (`launcher/launch.rs` -> `replace::settle`), and environment session Delete
       (`environment_delete.rs`), and pass them together with `notice_paths` (`delete_notice_paths` for Replace) into
       `delete_notice::publish` / `publish_environment`.
     - Add `"R-74JV4"` to `implements_rules` in `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (single-rule
       pin, since `launch.rs` settles Replace with notices via `replace::settle` and captures the source session title
       and host display name for `R-74JV4`).
     - In `delete_notice::notices`, show a compact escaped `HostSentence` context line before each notice's text when
       session title or host name is present (e.g., `<session title> on <host>`, or whichever part is present), and
       render each left-behind path in monospace `HostText` beside a plain `components::copy_button` (`"Copy path"`,
       hover help `"Copy folder path"`, distinct accessible name including the path when multiple paths appear).
     - Keep the band's `scroll_stop` whenever the band holds any notice, with or without **Copy path** buttons (matching
       `notices_bell.rs`'s `entries_stop`), so text-only notices remain reachable by keyboard and an arriving path
       notice never steals focus from the region (`R-W4PPP`, `R-A06TZ`, `R-KNSJK`, `R-1AA63`). Wrap the band's scroller
       in `focus::scroll_region(scroller, scroll)` in place of its bare `.track_scroll(scroll)`, as `entries_stop` does,
       so Tab brings a **Copy path** button below the fold into view (`R-4XB1H`). Keep each notice (context line, text,
       and paths) as one direct child of the scroller, because `Shown::notice` scrolls to a new notice by its child
       index. Update `delete_notice.rs` module docs (which currently say notices render unprefixed and hold nothing
       focusable) and add tests in `delete_notice_tests.rs` covering a mixed band (text-only + path notice), a path
       notice arriving while the scroll stop holds focus, tabbing to a **Copy path** button below the fold to confirm it
       scrolls into view, and confirming the band keeps the session and host labels after the session leaves the store
       and drops both on reset (`R-H800G`).
4. **`trash-hides-unmeasured-checkout-sizes.md` (PR 3 — GUI display fix only; supervisor budget unchanged):**
   - **GUI unmeasured rows and totals (`crates/gui/farhelm-gui/src/trash/listing.rs`,
     `crates/gui/farhelm-gui/src/trash/dialog.rs`, `crates/gui/farhelm-gui/src/rail_notices.rs`):**
     - Change `Totals::bytes` in `crates/gui/farhelm-gui/src/trash/listing.rs` from `u64` to `Option<u64>`, where `None`
       means zero checkouts in the total had a measured size (`Some(sum)` when at least one checkout was measured, even
       if 0 bytes). Update `Snapshot::total()` to return `(Option<u64>, bool)` using the same monoidal combination
       across reachable hosts (`None + None = None`, `Some(a) + None = Some(a)`, `Some(a) + Some(b) = Some(a + b)`), so
       an empty settled host beside a host with only unmeasured checkouts never turns the combined total into
       `"0 B measured · partial"`.
     - Update `listing::space` (or add a paired sentence-case variant for confirmation parentheticals) to format
       `(bytes: Option<u64>, partial: bool)` as:
       - `(None, true)` → `"Size unknown"` in host card headers and the dialog summary, and `"size unknown"` in
         confirmation parentheticals (`"Delete 1 trashed checkout (size unknown) on <host>?"`), never
         `"0 B measured · partial"`;
       - `(None, false)` → `"0 B"` (empty settled trash);
       - `(Some(bytes), true)` → `"<size> measured · partial"` (at least one checkout measured alongside an unmeasured
         checkout, unchecked entry, or unread/failed host);
       - `(Some(bytes), false)` → `"<size>"` (every checkout measured, including `"0 B"` when all measured at 0 bytes).
     - Update the `listing::space(*bytes, false)` call in `crates/gui/farhelm-gui/src/rail_notices.rs` to pass
       `Some(*bytes)`.
     - In `trash/dialog.rs` (`entry`), render `"Size unknown"` in quiet `palette.fg_1` ink inside the fixed-width size
       slot whenever `checkout.bytes` is `None`. Widen `SIZE_WIDTH` only as much as needed so `"Size unknown"` fits on
       one line at 12 px without wrapping or moving rows (`R-3N7MJ`, preserving
       `sizes_and_totals_move_no_row_beside_names_that_wrap`).
     - **Scope note:** Keep the supervisor's `checkout_trash::list` budget and walk unchanged (`R-VE242`, `R-RJ914`,
       `R-93NKP`, `R-W0T59`). Large checkouts exceeding the 2-second / 100,000-entry budget remain unmeasured (now
       clearly labeled `"Size unknown"` instead of blank or `"0 B measured"`); note this remaining limit in the delivery
       report.
5. **`trash-refusal-omits-blocking-session.md` (PR 3):**
   - **Supervisor session lookup and refusal wording (`crates/farhelm-supervisor/src/store.rs`,
     `crates/farhelm-supervisor/src/working_copies.rs`, `crates/farhelm-supervisor/src/checkout_trash.rs`,
     `crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/service/teardown.rs`,
     `crates/farhelm-supervisor/src/service/trash_remover.rs`):**
     - Replace or extend `store::session_directory_paths` with `store::session_directory_entries` returning
       `SessionPathEntry { id, title, ended, paths }` from one
       `SELECT id, title, outcome_state, cwd, canonical_cwd FROM sessions` query (no filesystem resolution under
       directory admission per `R-NN29A`). Set `ended = true` **only** when `outcome_state == "exited"`; set
       `ended = false` for every other value (`"launching"`, `"running"`, `"stop_requested"`, `"interrupted"`,
       `"error"`, etc.), because a stored `"error"` can belong to a directly integrated agent that still runs
       (`R-CF6Z6`) and `"interrupted"` records lost tracking rather than proof of exit (`R-RATX7`).
     - Add `working_copies::member_sessions(conn, working_copy_id)` joining `working_copy_members` with `sessions` to
       return the blocking sessions' `(id, title, ended)` (falling back gracefully to the member's `session_id` with
       `ended = false` if a corrupt member row has no matching session row).
     - Add one shared formatter `blocking_sessions_message` in `checkout_trash.rs`, used by `guard_session_paths` and by
       all four retained-membership refusals (`list`, `delete_with_timing`, `resume_retirement`, `remove_retired_with`)
       so every refusal path names the blocking session(s) (`R-0GZCQ`):
       - Trim and bound the displayed session title (e.g., 120 chars, falling back to `id` if blank), using
         deterministic order (by `id`).
       - Single blocking session: `"The stopped session '<title>' still uses this folder. Delete that session first."`
         when `ended`, or `"The session '<title>' still uses this folder. Delete that session first."` otherwise.
       - Multiple blocking sessions:
         `"The stopped session '<title>' and <N> other session(s) still use this folder. Delete those sessions first."`
         when all matched sessions are `ended`, or
         `"The session '<title>' and <N> other session(s) still use this folder. Delete those sessions first."`
         otherwise.
       - Never use the internal word `"archive"` (`R-SGBA8`). Keep all raw, canonical, and legacy-path guards of
         `R-NN29A` and `R-ZDJQM` identical.
       - Add a test confirming an `"error"` session row gets the neutral `"The session '<title>'"` wording, and extend
         `retained_membership_refuses_a_corrupt_retired_record` to assert the session's title or ID in both the listing
         and the Delete reply.
6. **Specs, bookkeeping, effort brief, and docs boundaries:**
   - Apply every routine spec edit listed under `## Spec compliance` (`### Must change`) and the `R-74JV4` manifest pin
     in `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` in the PR whose code changes that behavior, and keep
     `python3 -B scripts/spec-for check` clean. PR 3 also pins `R-RXSFZ` and `R-2RKBE` in `implements_rules` of
     `crates/farhelm-supervisor/src/store/CONTRACT.md`, because `session_directory_entries` supplies the session folders
     both guards compare.
   - **PR 3 also narrows `review_feedback_queue/trash-reading-shown-as-failed-check.md`**
     (`review_feedback_queue/AGENTS.md`, "Lifecycle"): in its TLDR replace
     `"0 checkouts · 0 B measured · partial on reachable hosts"` with `"0 checkouts · Size unknown on reachable hosts"`,
     and in its `review_feedback_queue/INDEX.md` entry replace `"0 checkouts · 0 B measured"` with
     `"0 checkouts · Size unknown"`. The rest of the item (the header does not say that hosts are still being checked)
     stays queued.
   - Remove each resolved finding's `.md` file under `efforts/user-experience-tweaks/` and remove its bullet and update
     the section count in `efforts/user-experience-tweaks/INDEX.md` in the PR that fixes it:
     - **PR 1:** `session-limit-notice-omits-remedy.md`, `trash-retry-now-shows-no-progress.md`
     - **PR 2:** `delete-notice-omits-host-or-session.md`, `rail-notices-lack-date-and-session.md`,
       `left-behind-folder-path-not-copyable.md`
     - **PR 3:** `trash-hides-unmeasured-checkout-sizes.md`, `trash-refusal-omits-blocking-session.md`
   - Remove this plan's entry from `TODO.md` in the final code PR (PR 3), keeping
     `python3 -B scripts/todo-picker.py check` clean.
   - Add or update a changelog fragment under `releasing/changelog.d/` in every PR (`AGENTS.md`, "Changelog fragments"),
     validated with `python3 releasing/check-changelog.py format`.
   - **Effort brief boundary:** Leave `efforts/user-experience-tweaks.md` untouched (do not edit `Status:`, direction,
     existing decisions, `## Review of ...`, or add new TODOs; leave that to plan review). Reassess the effort in the
     delivery report per `plans/.agents/executing.md`, "Executing one plan", step 11.
   - **Docs boundary:** Never edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
     `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Add a brief factual pointer
     note in `website/docs-notes.d/` only if a non-obvious nuance would otherwise be missed from the diff and
     `CONTRACT/`.
   - **GUI goldens:** If changes to `rail_notices.rs`, `delete_notice.rs`, or `trash/dialog.rs` change rendered golden
     scenes (such as `notices-alerting` or Trash dialog scenes in `crates/gui/farhelm-gui/src/goldens/`), inspect the
     diff and update `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update` and
     `scripts/gui-goldens.py publish` in that PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

## Decisions already made

- **Execution mode:** Explicit `no-workhorse` mode (forbids `scode-galaxy-brain` and `scode-model-routing`).
- **Per-PR review gate:** Option 4 — single fresh-context agent with the general charter on `gpt-6.3-astra` at `medium`
  reasoning effort (no skill).
- **Additive wire and stored JSON shapes (`R-GHG95`, `R-62WE3`):** Keep `notice_paths` on `ControlMsg::SessionDeleted`,
  `SessionDeletedOrSealed`, and `SessionDeleteOutcome`, `delete_notice_paths` on `SessionReplaceReply`, and
  `session_title` / `paths` on `NoticeContent::LateDelete` strictly optional with
  `#[serde(default, skip_serializing_if = ...)]`. Keep `LateProblem.session_title` intact so persisted `helm.db` rows
  decode without a schema migration and older supervisors remain compatible without a protocol version bump. Clear
  `notice_paths` on agent Delete replies (`R-CJASV`).
- **Explicit structured paths for Copy path (no prose scraping, no path truncation):** Carry left-behind paths as
  explicit strings from `teardown.rs` through `handlers.rs` and `client.rs`, clean the list once in the helm (dropping
  empty strings, duplicates, excess count, and whole paths over 4,095 bytes — never shortening a path per `R-039HR` /
  `R-BN9KY`), and display each path in monospace `HostText` beside a plain `components::copy_button` (matching
  `supervisor-launch-errors.md`'s stuck-Trash pattern and `R-1JGRX` / `R-KB6F9` / `R-07RYQ` / `R-7KPFS`).
- **Truthful stopped-session wording:** Label a blocking session `"stopped"` only when its stored `outcome_state` is
  `"exited"`. Use neutral `"The session '<title>'"` for every other value, because a stored `"error"` can belong to a
  directly integrated agent that still runs (`R-CF6Z6`) and `"interrupted"` records lost tracking (`R-RATX7`).
- **GUI-only fix for unmeasured Trash sizes:** Fix the misleading blank row and `"0 B measured · partial"` display in
  the GUI using `Totals::bytes: Option<u64>`, leaving the supervisor's 2-second / 100,000-entry size walk unchanged
  (`R-VE242`) rather than adding stateful size caching that could serve stale sizes or risk starving other checkouts.

## Implementation outline and requirement sources

### Requirement sources

- **User request and triage findings:** The seven findings under `efforts/user-experience-tweaks/` listed in
  `## Goal and acceptance criteria`, plus the settled decisions above and any later `## Decisions` entries on this file.
- **Binding repository constraints:**
  - `CONTRACT/notifications-notices.md` (`R-HN20X`, `R-K4XZ4`, `R-91YA1`, `R-Q48J6`, `R-W9SPS`, `R-T8NVH`, `R-8P5AM`,
    `R-J7ZH8`, `R-B0B63`, `R-W86AT`, `R-B3WX3`, `R-C3EGT`, `R-D12S8`, `R-K6E7G`, `R-ACM8Z`).
  - `CONTRACT/session-list.md` (`R-EQ5F2`, `R-0BYNZ`, `R-39S32`, `R-BC26T`, `R-H5R6G`).
  - `CONTRACT/sessions-delete.md` (`R-0H21T`, `R-74JV4`, `R-CP3RF`, `R-3SVK0`, `R-BBMQG`, `R-FN8KY`).
  - `CONTRACT/checkouts-trash.md` (`R-W0T59`, `R-SGBA8`, `R-QVWQ1`, `R-DNR1S`, `R-ADFJ2`, `R-HVZFM`, `R-3Q9K1`,
    `R-548ED`, `R-1BFZ9`, `R-WC0GZ`, `R-RXSFZ`, `R-2RKBE`, `R-VBMDN`, `R-M3446`, `R-20W3N`, `R-C5M3Z`, `R-69JHM`,
    `R-P4KQX`).
  - `CONTRACT/global.md` (`R-0GZCQ`, `R-039HR`, `R-BN9KY`, `R-KJ5VF`), `CONTRACT/security.md` (`R-07RYQ`),
    `CONTRACT/file-links.md` (`R-1JGRX`), `CONTRACT/terminal-links.md` (`R-3FK26`), `CONTRACT/desktop-chrome-and-ui.md`
    (`R-4J7VJ`, `R-SXMET`), `CONTRACT/keyboard-focus.md` (`R-W4PPP`, `R-A06TZ`, `R-1AA63`, `R-DK175`, `R-S0XCJ`),
    `CONTRACT/hosts-ui.md` (`R-TNNA4`), `CONTRACT/hosts-connection.md` (`R-SD8RV`), `CONTRACT/helm-connection.md`
    (`R-KD04V`), `CONTRACT/durability-and-upgrades.md` (`R-RATX7`), `CONTRACT/agent-cli-core.md` (`R-XSZ2K`),
    `INTERNALS.md` (`R-7NVTN`, `R-ZM4W8`, `R-3BX7G`, `R-S6GA7`, `R-KT45S`).
  - Module contracts: `crates/farhelm-proto/CONTRACT.md` (`R-GHG95`, `R-62WE3`, `R-BHMV9`, `R-5MTN3`),
    `crates/farhelm-helm/CONTRACT.md` (`R-YFS7C`), `crates/farhelm-helm/INTERNALS.md` (`R-VZZNA`),
    `crates/farhelm-helm/src/notices/CONTRACT.md` (`R-JHPB3`, `R-KFETC`, `R-N9SX3`, `R-DEVQF`, `R-068V0`, `R-T383X`,
    `R-PWMJ4`, `R-GFYXA`, `R-WBM3M`), `crates/farhelm-helm/src/notices/INTERNALS.md` (`R-1NAAH`, `R-DTNGD`),
    `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-CJASV`, `R-APG16`, `R-JEEEJ`, `R-WBB7X`, `R-TD4PH`),
    `crates/farhelm-helm/src/sessions/INTERNALS.md` (`R-D3VHJ`), `crates/farhelm-helm/src/environment/CONTRACT.md`
    (`R-3575J`, `R-5T0NE`, `R-MGMZY`), `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-T4580`, `R-44QNG`),
    `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-S3E58`, `R-BDF96`),
    `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-CF6Z6`),
    `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-N0Z5E`),
    `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` (`R-WYDPA`),
    `crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md` (`R-NN29A`, `R-ZDJQM`, `R-W8JGC`, `R-2CTJ5`, `R-KVBZ1`,
    `R-RJ914`, `R-VE242`), `crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md` (`R-EMGAH`, `R-93NKP`),
    `crates/gui/farhelm-gui/INTERNALS.md` (`R-SAMRN`), `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-J9MZ8`,
    `R-3K871`, `R-N4R0V`), `crates/gui/farhelm-gui/src/layers/INTERNALS.md` (`R-N5WFK`),
    `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-4XB1H`), `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`
    (`R-61PDF`, `R-TJJMT`, `R-BTF02`, `R-3N7MJ`, `R-63DS4`), `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`
    (`R-MF0AN`), `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-6JJR1`, `R-S3PJN`, `R-Y3VKS`, `R-SAQ39`,
    `R-KB6F9`, `R-NJES0`, `R-7KPFS`, `R-BHA03`, `R-KNSJK`), `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-PFA82`,
    `R-H800G`).
  - Repository rules: `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "TODO.md and
    FLAKES.md"), `.agents/spec-compliance-review.md` ("Short UI operations", "Rules that need the maintainer",
    "Repeating a review"), `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/validation.md`,
    `.agents/user-facing-text-review.md`, `website/AGENTS.md` ("Regular changes do not edit docs pages"),
    `efforts/AGENTS.md`, `review_feedback_queue/AGENTS.md` ("Lifecycle").
- **Planner-proposed implementation choices (with rationale):**
  - **One `RetryState` decision in `trash/listing.rs`:** Have `Snapshot::retry_target` delegate to
    `Snapshot::retry_state` so availability and tooltip/progress wording cannot drift apart (`R-KJ5VF`), and track
    in-flight checkout IDs in `trash.rs`'s per-session `Kept` state (added only when the delete starts) so retrying
    checkout A shows `"Retrying…"` on checkout A in both the rail and Checkout Trash while checkout B's rail notice
    truthfully says another cleanup is running.
  - **Shared age `StatusMark` helper between `notices_bell.rs` and `rail_notices.rs`:** Extract one helper so both bells
    share the exact `"now"` / `"<N> ago"` rendering and hover/accessible full timestamp without duplicating ~20 lines,
    and hold `_clock: ticker::clock(cx)` in `NoticesPanel` (`R-6JJR1`, `R-S3PJN`).
  - **Reuse plain `components::copy_button`:** Avoid `copy_button_then` and per-view `CopyFeedback` state in both
    `rail_notices.rs` and `delete_notice.rs`, matching `supervisor-launch-errors.md` and picking up built-in copy
    confirmation cleanly.
  - **`Totals::bytes: Option<u64>` in `trash/listing.rs`:** Represent "no checkout measured" as `None` (folding
    monoidally across hosts) so `(None, false)` formats as `"0 B"` and `(None, true)` formats as `"Size unknown"`, with
    zero extra fields or wrapper structs.
  - **Single `blocking_sessions_message` helper in `checkout_trash.rs`:** Share the exact refusal formatter between
    `guard_session_paths` and all four retained-membership refusal sites (`list`, `delete_with_timing`,
    `resume_retirement`, `remove_retired_with`) so every path names the blocking session(s) and avoids `"archive"`
    jargon consistently.

### PR slicing (3 bite-sized draft PRs in one linear stack)

1. **`plan/rail-notices-and-checkout-trash/01-limit-remedy-and-retry-progress`** —
   `fix: add session-limit remedies and Trash retry progress in rail notices`
   - Covers `session-limit-notice-omits-remedy.md` and `trash-retry-now-shows-no-progress.md`.
   - Edits: `crates/gui/farhelm-gui/src/trash.rs`, `crates/gui/farhelm-gui/src/trash/listing.rs`,
     `crates/gui/farhelm-gui/src/trash/listing/tests.rs`, `crates/gui/farhelm-gui/src/trash/dialog.rs`,
     `crates/gui/farhelm-gui/src/trash/dialog/tests.rs`, `crates/gui/farhelm-gui/src/rail_notices.rs`,
     `crates/gui/farhelm-gui/src/rail_notices/tests.rs`, `CONTRACT/notifications-notices.md` (`R-B3WX3`, `R-8P5AM`),
     `CONTRACT/session-list.md` (`R-EQ5F2`), changelog fragment under `releasing/changelog.d/`, removes the two finding
     files and updates `efforts/user-experience-tweaks/INDEX.md` (bullets and section counts).
2. **`plan/rail-notices-and-checkout-trash/02-delete-notice-context-dates-copy`** —
   `fix: show host, session, timestamps, and Copy path on Delete and rail notices`
   - Covers `delete-notice-omits-host-or-session.md`, `rail-notices-lack-date-and-session.md`, and
     `left-behind-folder-path-not-copyable.md`.
   - Edits: `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-proto/src/notices.rs`,
     `crates/farhelm-supervisor/src/service/teardown.rs`, `crates/farhelm-supervisor/src/service/handlers.rs`,
     `crates/farhelm-helm/src/client.rs`, `crates/farhelm-helm/src/notices.rs`, `crates/farhelm-helm/src/sessions.rs`,
     `crates/farhelm-helm/src/sessions/sandbox.rs`, `crates/farhelm-helm/src/agent_requests.rs`,
     `crates/gui/farhelm-gui/src/notices_bell.rs`, `crates/gui/farhelm-gui/src/rail_notices.rs`,
     `crates/gui/farhelm-gui/src/rail_notices/tests.rs`, `crates/gui/farhelm-gui/src/launcher/launch.rs`,
     `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (pinning `R-74JV4` in `implements_rules`),
     `crates/gui/farhelm-gui/src/session_list/delete_notice.rs`,
     `crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs`,
     `crates/gui/farhelm-gui/src/session_list/delete.rs`, `crates/gui/farhelm-gui/src/session_list/replace.rs`,
     `crates/gui/farhelm-gui/src/session_list/environment_delete.rs`, `crates/gui/farhelm-gui/src/store/CONTRACT.md`
     (`R-H800G`), `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`, `CONTRACT/sessions-delete.md` (`R-74JV4`,
     `R-BBMQG`), `CONTRACT/notifications-notices.md` (`R-HN20X`), `crates/farhelm-helm/src/notices/CONTRACT.md`
     (`R-068V0`), `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-CJASV`, `R-APG16`), affected tests in
     `farhelm-proto`, `farhelm-supervisor`, `farhelm-helm`, and `farhelm-gui` (plus GUI goldens if affected), changelog
     fragment under `releasing/changelog.d/`, removes the three finding files and updates
     `efforts/user-experience-tweaks/INDEX.md` (bullets and section counts).
3. **`plan/rail-notices-and-checkout-trash/03-trash-sizes-and-blocking-sessions`** —
   `fix: show unknown Trash sizes and name blocking sessions in refusals`
   - Covers `trash-hides-unmeasured-checkout-sizes.md` and `trash-refusal-omits-blocking-session.md`.
   - Edits: `crates/farhelm-supervisor/src/store.rs`, `crates/farhelm-supervisor/src/store/CONTRACT.md` (pinning
     `R-RXSFZ` and `R-2RKBE` in `implements_rules`), `crates/farhelm-supervisor/src/working_copies.rs`,
     `crates/farhelm-supervisor/src/checkout_trash.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
     `crates/farhelm-supervisor/src/service/teardown.rs`, `crates/farhelm-supervisor/src/service/trash_remover.rs`,
     `crates/gui/farhelm-gui/src/trash/listing.rs`, `crates/gui/farhelm-gui/src/trash/listing/tests.rs`,
     `crates/gui/farhelm-gui/src/trash/dialog.rs`, `crates/gui/farhelm-gui/src/trash/dialog/tests.rs`,
     `crates/gui/farhelm-gui/src/rail_notices.rs`, `CONTRACT/checkouts-trash.md` (`R-DNR1S`),
     `review_feedback_queue/trash-reading-shown-as-failed-check.md`, `review_feedback_queue/INDEX.md`, affected unit/GUI
     tests (and GUI goldens if affected), changelog fragment under `releasing/changelog.d/`, removes the two finding
     files, updates `efforts/user-experience-tweaks/INDEX.md` (bullets and section counts), and removes this plan's
     entry from `TODO.md`.

### Validation

Choose validation per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`
(`## Finishing work` and applicable entries), and `.agents/test-authoring.md` (using boats or the SSH test worker when
the slot's settings assign them per `plans/.agents/executing.md`, "Executing one plan", step 8):

- Run targeted runtime tests via `python3 scripts/record-test-run.py`:
  - **PR 1:** `farhelm-gui` `rail_notices::` and `trash::` unit/GUI tests.
  - **PR 2:** `farhelm-proto` wire/notices tests, `farhelm-supervisor` `teardown` and `handlers` tests, `farhelm-helm`
    `notices`, `sessions_tests`, `client`, and `agent_requests` tests, and `farhelm-gui` `notices_bell`,
    `rail_notices::`, `delete_notice`, `delete`, `replace`, `environment_delete`, `launcher::launch`, and `bulk` tests.
  - **PR 3:** `farhelm-supervisor` `checkout_trash`, `trash_remover`, `store`, and `working_copies` tests, and
    `farhelm-gui` `trash::` tests.
- Run `scripts/check-gui-goldens.py` on PRs that change rendered GUI elements (updating and publishing goldens if
  rendered scenes intentionally change).
- Structural checks: `cargo clippy` on touched crates with `--all-targets -- -D warnings`, `cargo fmt --check`,
  `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`),
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on touched Markdown files.

## Scope reassessment

Before implementing a substantial departure from the outline above — or if the same component needs repeated corrective
reviews — run a fresh-context review at your own model and effort with this charter verbatim:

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

Supply the request, settled decisions, outline, current diff, and proposed departure (what changed, why it is necessary,
and which simpler alternative was ruled out). A close reuse-versus-duplication call within the agreed scope is a routine
fork: decide it after the reassessment and log it as `DECISION`. Apply the Unattended fallback boundary for anything
outside agreed scope. Keep any same-model sub-agents to bounded units within the outline; unapproved new mechanisms are
outside their task and are reported back honestly rather than invented to satisfy completion.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on the base set up in `plans/.agents/executing.md`,
  "Executing one plan", step 6 (`main@origin`, or this plan's own open PRs when resuming — never another plan's PRs).
  Stay on that step-6 base without rebasing onto `main@origin` mid-stack or before delivery.
- Use bookmarks `plan/rail-notices-and-checkout-trash/01-limit-remedy-and-retry-progress`,
  `plan/rail-notices-and-checkout-trash/02-delete-notice-context-dates-copy`, and
  `plan/rail-notices-and-checkout-trash/03-trash-sizes-and-blocking-sessions`. Keep all PRs as drafts; never mark ready,
  enable auto-merge, or merge.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your
  claim id via `queue status`, push `plan/rail-notices-and-checkout-trash` and `executor` records first, push the
  bookmark, then log pushed commits).
- If a PR needs correction, restructure it in place rather than stacking a fixup PR on top (including across resumed
  runs).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit `plans/`, and never edit user-facing docs under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Per-PR review gate

Before finishing each PR, run an independent review with **Option 4: a single fresh-context agent with the general
charter below on `gpt-6.3-astra` at `medium` reasoning effort, with no skill** (explicit demand — do not substitute
another model or effort). Launch natively when `gpt-6.3-astra` at `medium` reasoning effort is available as a native
sub-agent, or via `$scode-harness-shellout` otherwise; never embed a shell launch command here.

Supply the reviewer with:

- The full charter below,
- The executing checkout's root (resolved at run time),
- The commit range or bookmark to review,
- The full text of `.agents/test-authoring.md` verbatim whenever the PR touches tests or test fixtures (`AGENTS.md`,
  "Tests and validation"), and
- A private findings file path in your scratch directory.

**Review charter:** Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. When test files are changed,
also check them against the supplied `.agents/test-authoring.md` rules. Report findings to the named file, most severe
first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address every finding before moving on to the next PR. Do not run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); the whole-stack spec-compliance review runs once at step
11, followed by the single holistic user-facing text review (`.agents/user-facing-text-review.md`).

## Decision logging

Record consequential design and implementation decisions in `log.md` as they happen with a scannable `DECISION` label
and the alternatives considered.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Fold small, obvious, unambiguous cleanups into the PRs (`plans/AGENTS.md`, "Trivial fixes go in
the work, not the report").

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question tool, no approval prompt, and no optional offers. Every fork is
either decided within scope and logged as `DECISION`, or blocked per `plans/.agents/executing.md`, "Executing one plan",
step 10 (push consistent work, write a self-contained Blocked question per `plans/.agents/maintainer-writing.md`,
"Writing for the maintainer", cold-read it with a sub-agent, push records, run `queue block`, and close without
notifying). A material scope expansion, weakened guarantee, omitted required behavior, or unapproved rule change
qualifying under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Things the
maintainer should know and genuine follow-ups go into the delivery report.

## Done criterion

The goal is achieved when all three draft PRs exist on their `plan/rail-notices-and-checkout-trash/*` bookmarks, pass
their validation checks and `gpt-6.3-astra` `medium` review gates, remove all seven resolved finding files and update
`efforts/user-experience-tweaks/INDEX.md`, `review_feedback_queue/trash-reading-shown-as-failed-check.md`,
`review_feedback_queue/INDEX.md`, and `TODO.md`, and satisfy the latest `## Decisions` entry (if any). Running step 11
whole-stack reviews, writing and cold-reading the delivery report, delivering, and closing are the executor's closing
steps per `plans/.agents/executing.md`, "Executing one plan", steps 11–12.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```
python3 -B scripts/spec-for \
  crates/farhelm-proto/src/lib.rs \
  crates/farhelm-proto/src/notices.rs \
  crates/farhelm-supervisor/src/service/teardown.rs \
  crates/farhelm-supervisor/src/service/handlers.rs \
  crates/farhelm-supervisor/src/service/core.rs \
  crates/farhelm-supervisor/src/service/trash_remover.rs \
  crates/farhelm-supervisor/src/checkout_trash.rs \
  crates/farhelm-supervisor/src/store.rs \
  crates/farhelm-supervisor/src/store/CONTRACT.md \
  crates/farhelm-supervisor/src/working_copies.rs \
  crates/farhelm-helm/src/client.rs \
  crates/farhelm-helm/src/notices.rs \
  crates/farhelm-helm/src/sessions.rs \
  crates/farhelm-helm/src/sessions/sandbox.rs \
  crates/farhelm-helm/src/agent_requests.rs \
  crates/gui/farhelm-gui/src/notices_bell.rs \
  crates/gui/farhelm-gui/src/rail_notices.rs \
  crates/gui/farhelm-gui/src/launcher/launch.rs \
  crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md \
  crates/gui/farhelm-gui/src/session_list/delete_notice.rs \
  crates/gui/farhelm-gui/src/session_list/delete.rs \
  crates/gui/farhelm-gui/src/session_list/replace.rs \
  crates/gui/farhelm-gui/src/session_list/environment_delete.rs \
  crates/gui/farhelm-gui/src/store/CONTRACT.md \
  crates/gui/farhelm-gui/src/trash.rs \
  crates/gui/farhelm-gui/src/trash/listing.rs \
  crates/gui/farhelm-gui/src/trash/dialog.rs

python3 -B scripts/spec-for --part notifications-notices
python3 -B scripts/spec-for --part session-list
python3 -B scripts/spec-for --part sessions-delete
python3 -B scripts/spec-for --part checkouts-trash
```

### Must honor

- `R-B3WX3`, `R-C3EGT`, `R-D12S8`, `R-K6E7G`, `R-1NAAH`, `R-DTNGD`, `R-DK175` (`CONTRACT/notifications-notices.md`,
  `CONTRACT/keyboard-focus.md`, `crates/farhelm-helm/src/notices/INTERNALS.md`): Session ceiling notices explain the
  limit and remedies, offer **Send feedback** returning focus per `R-DK175`, and resolve when their list fits again
  without re-alerting on reopen; the underlying ceiling conditions do not change.
- `R-SXMET`, `R-0BYNZ`, `R-9MZAJ`, `R-39S32`, `R-BC26T`, `R-H5R6G`, `R-DS2K6`, `R-16ZZB`, `R-JM7BE`
  (`CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/session-list.md`, `crates/farhelm-helm/src/session_list/CONTRACT.md`):
  The 500-session cap and filter-before-cut order stay as they are; no wording claims search finds sessions past the cap
  or that a status filter reveals ended sessions.
- `R-8P5AM`, `R-T8NVH`, `R-B0B63`, `R-W86AT`, `R-20W3N`, `R-C5M3Z`, `R-J7ZH8`, `R-69JHM`, `R-P4KQX`, `R-N4R0V`
  (`CONTRACT/notifications-notices.md`, `CONTRACT/checkouts-trash.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`):
  **Retry now** uses Trash's own confirmation and guards (one source of truth); retry acceptance alone never resolves a
  cleanup notice; a recurring failure keeps identity and read state; **Open Trash** stays available.
- `R-HN20X`, `R-K4XZ4`, `R-91YA1`, `R-Q48J6`, `R-W9SPS`, `R-ACM8Z`, `R-J9MZ8`, `R-3K871`, `R-6Z885`, `R-HW2AY`,
  `R-N5WFK` (`CONTRACT/notifications-notices.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/layers/INTERNALS.md`): Rail notices remain newest-first, quiet when resolved, mark shown
  unread items read on close, let Tab through, place hover help beside the menu, and format ages with full local
  timestamps available.
- `R-6JJR1`, `R-S3PJN`, `R-Y3VKS`, `R-SAQ39`, `R-Z07QC` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Ages in
  `NoticesPanel` use one shared 30-second clock handle per open panel, reading time and zone once per draw and
  formatting through `local_time`.
- `R-0H21T`, `R-74JV4`, `R-CP3RF`, `R-3SVK0`, `R-BBMQG`, `R-FN8KY`, `R-XSZ2K`, `R-S3E58`, `R-BDF96`, `R-3575J`,
  `R-5T0NE`, `R-MGMZY`, `R-T4580`, `R-44QNG`, `R-JEEEJ`, `R-WBB7X`, `R-TD4PH`, `R-D3VHJ`, `R-VZZNA`, `R-YFS7C`,
  `R-PWMJ4` (`CONTRACT/sessions-delete.md`, `CONTRACT/agent-cli-core.md`,
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, `crates/farhelm-helm/CONTRACT.md`,
  `crates/farhelm-helm/INTERNALS.md`, `crates/farhelm-helm/src/environment/CONTRACT.md`,
  `crates/farhelm-helm/src/environment/INTERNALS.md`, `crates/farhelm-helm/src/notices/CONTRACT.md`,
  `crates/farhelm-helm/src/sessions/CONTRACT.md`, `crates/farhelm-helm/src/sessions/INTERNALS.md`): Archiving never
  blocks Delete; every Delete or Replace cleanup notice shows in the band and persists once in the bell (dismissing the
  band marks the saved copy read), and failing to save the notice never fails the Delete or drops paths from the app
  reply; app and agent Deletes share one path while agent replies omit `notice_paths`; a sealed Delete shows and saves
  no cleanup notice and no paths in the app (the supervisor still reports teardown failures as its notice per `R-BDF96`;
  the helm discards that notice because the environment is destroyed); whole-environment failures and failed agent
  launches (`R-PWMJ4`) name no session; supervisor-supplied paths are display data and never steer client state.
- `R-068V0`, `R-T383X`, `R-JHPB3`, `R-KFETC`, `R-N9SX3`, `R-DEVQF`, `R-GFYXA`, `R-WBM3M`
  (`crates/farhelm-helm/src/notices/CONTRACT.md`): Cleanup notices and late problems stay separate; repeated trash
  failures keep notice ID, raise time, read state, and last known size; notice marks and clearing stay unchanged.
- `R-GHG95`, `R-62WE3`, `R-BHMV9`, `R-5MTN3`, `R-AF6SM`, `R-399SH`, `R-BE18C`, `R-R013M`
  (`crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-proto/src/gui_api/CONTRACT.md`): Additive
  `#[serde(default, skip_serializing_if = ...)]` fields on tolerantly decoded wire and persisted JSON types keep full
  compatibility with older supervisors and stored `helm.db` rows without a protocol bump; shared shapes stay in proto;
  Delete guards and refusal markers are unchanged.
- `R-CF6Z6`, `R-N0Z5E`, `R-RATX7` (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`,
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`): Never call a session
  `"stopped"` without proof that it ended (`outcome_state == "exited"` only).
- `R-W0T59`, `R-SGBA8`, `R-QVWQ1`, `R-DNR1S`, `R-ADFJ2`, `R-HVZFM`, `R-1BFZ9`, `R-RXSFZ`, `R-M3446`
  (`CONTRACT/checkouts-trash.md`): Directory identity rules stay untouched; UI calls the checkout archive "the trash"
  (never "archive"); Trash preserves confirmation guards, symlink/mount confinement, and retained-session protection.
- `R-NN29A`, `R-ZDJQM`, `R-SJXTQ`, `R-W8JGC`, `R-2CTJ5`, `R-KVBZ1`, `R-FZP2J`, `R-3BW9M`, `R-RJ914`, `R-VE242`,
  `R-EMGAH`, `R-93NKP` (`crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md`,
  `crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md`): Stopped sessions and legacy path spellings continue to
  block permanent deletion without resolving unrelated session directories under admission; `open_archive`,
  `SIZE_BUDGET` (2 s), `SIZE_ENTRY_CAP` (100,000), `MAX_DEPTH` (32), and no-walk-when-`!measure_sizes` stay intact.
- `R-2RKBE`, `R-WYDPA` (`CONTRACT/checkouts-trash.md`, `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`): Startup
  still keeps an accepted-for-removal folder that holds any retained session's working path; Delete of a checkout whose
  identity capture never committed still names and preserves that path.
- `R-3N7MJ`, `R-61PDF`, `R-TJJMT`, `R-BTF02`, `R-63DS4`, `R-MF0AN`, `R-PFA82`, `R-H800G`, `R-KD04V`
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`,
  `crates/gui/farhelm-gui/src/store/CONTRACT.md`, `CONTRACT/helm-connection.md`): Size text never moves Trash rows or
  restarts the settle pause, while per-checkout in-flight label changes (`"Retrying…"` / `"Retry"`) are fingerprinted in
  `layout`; global/per-host/entry delete guards stay unchanged; failed host or registry reads are disclosed and never
  reported as disconnections or active checks; in-flight IDs and Delete band state (including its kept session title and
  host name) reset with the UI session.
- `R-SAMRN` (`crates/gui/farhelm-gui/INTERNALS.md`): Each **Copy path** button's element ID comes from its notice's ID
  and its path, never from its position.
- `R-1JGRX`, `R-KB6F9`, `R-3FK26`, `R-4J7VJ`, `R-NJES0`, `R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-TNNA4`,
  `R-SD8RV`, `R-039HR`, `R-BN9KY`, `R-KJ5VF`, `R-0GZCQ`, `R-W4PPP`, `R-A06TZ`, `R-KNSJK`, `R-1AA63`, `R-S0XCJ`,
  `R-DK175`, `R-4XB1H` (`CONTRACT/global.md`, `CONTRACT/security.md`, `CONTRACT/file-links.md`,
  `CONTRACT/terminal-links.md`, `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/hosts-ui.md`,
  `CONTRACT/hosts-connection.md`, `CONTRACT/keyboard-focus.md`, `crates/gui/farhelm-gui/src/components/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md`): Every Copy path control uses plain `components::copy_button` (counted
  through `write_clipboard`, silent on failure, with hover help, copying raw paths that are never shortened); host names
  use display names and all host-supplied text renders escaped via `HostText`/`HostSentence`; rail **Retry now** and
  Trash row **Retry** share live `"Retrying…"` state (`R-KJ5VF`); the Delete band keeps its scroll stop whatever its
  notices hold and opts its scroller into `focus::scroll_region` so Tab brings below-the-fold Copy path buttons into
  view (`R-4XB1H`); every Trash refusal over a session names that session and the remedy.
- `R-7NVTN`, `R-ZM4W8`, `R-3BX7G`, `R-S6GA7`, `R-KT45S` (`INTERNALS.md`): No new start-up sweep or inter-process lock;
  persisted notice changes remain backward-compatible additive JSON; supervisor-supplied paths carry no authority beyond
  their host.

### Must change

All edits below are routine feature-level updates that follow directly from the settled UX fixes; none meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security boundary, no cross-cutting product
principle, and no genuine product ambiguity).

1. **`R-B3WX3` (`CONTRACT/notifications-notices.md`, PR 1 — follows directly from settled behavior):**
   - **Current summary:**
     `Session ceiling notices explain the limit and offer **Send feedback**, which opens the feedback dialog and returns focus as R-DK175 says when closed (the bell if it held focus).`
   - **Proposed summary:**
     `Session ceiling notices explain the limit and how to see hidden sessions again (deleting sessions no longer needed; for the fleet limit, also choosing one host, or a status for sessions that have not ended), say that a capped host may hide older sessions that are still running, and offer **Send feedback**, which opens the feedback dialog and returns focus as R-DK175 says when closed (the bell if it held focus).`
2. **`R-EQ5F2` (`CONTRACT/session-list.md`, PR 1 — follows directly from settled behavior):**
   - **Current summary:**
     `A fleet that outgrows the cap is out of scope; the count's warning and a bell notice asking for feedback are the whole answer (accepted).`
   - **Proposed summary:**
     `A fleet that outgrows the cap is out of scope; the count's warning and a bell notice that says how to see hidden sessions and asks for feedback are the whole answer (accepted).`
   - **Current detail sentence:**
     `The notice in the navigation rail's bell explains which list was cut and asks for feedback.`
   - **Proposed detail sentence:**
     `The notice in the navigation rail's bell explains which list was cut and how to see hidden sessions again, and asks for feedback (R-B3WX3).`
3. **`R-8P5AM` (`CONTRACT/notifications-notices.md`, PR 1 — follows directly from settled behavior):**
   - **Current summary:**
     `**Retry now** asks the same question as a Trash row's Retry (R-HVZFM), then makes one cleanup attempt through existing checks; unavailable without a current connected listing showing that checkout stuck, or while a guarded operation blocks it.`
   - **Proposed summary:**
     `**Retry now** asks the same question as a Trash row's Retry (R-HVZFM), then makes one cleanup attempt through existing checks; shows retrying progress while this window awaits the answer to a delete of that checkout or the host's current listing shows it being removed, and is otherwise unavailable with the specific reason when there is no current connected listing showing that checkout stuck or while a guarded operation blocks it.`
4. **`R-HN20X` (`CONTRACT/notifications-notices.md`, PR 2 — follows directly from settled behavior):**
   - **Current summary:** `Clicking the rail bell opens newest-first notice history beside the bell.`
   - **Proposed summary:**
     `Clicking the rail bell opens newest-first notice history beside the bell, showing when each notice was raised (with the full local timestamp available, or last failure time for stuck Trash notices).`
5. **`R-74JV4` (`CONTRACT/sessions-delete.md`, PR 2 — follows directly from settled behavior):**
   - **Current summary:**
     `A Delete or Replace that leaves a checkout unarchived is never silent: a not-archived notice naming the path and, where known, why, shows wherever the result is shown and is also saved in the rail's notices bell (best effort), and a later Delete's result never replaces it.`
   - **Proposed summary:**
     `A Delete or Replace that leaves a checkout unarchived is never silent: a not-archived notice naming the path and, where known, why, shows wherever the result is shown (with host and session context in the app's band, and Copy path for recorded left-behind folder paths) and is also saved in the rail's notices bell (best effort), and a later Delete's result never replaces it.`
   - **Proposed detail addition** (after `Wherever Delete's result is shown, the notice is shown with it.`):
     `The app's window names the session and host with it when known, and offers Copy path for each left-behind folder path kept with the notice (R-068V0). When a failed move leaves the folder's location uncertain, that includes the archive destination when it is known.`
6. **`R-BBMQG` (`CONTRACT/sessions-delete.md`, PR 2 — follows directly from settled behavior):**
   - **Current summary:**
     `A Delete or Replace notice in the bell names the host and shows the cleanup details (checkout left behind with path and reason, unconfirmed container stop), or, for one that ended after its reply deadline, names the session and says that the Delete or Replace failed or could not be confirmed, and why. A late failure to delete a whole sandbox or container names the host, says which of the two it is and why it failed, and names no session (R-3575J).`
   - **Proposed summary:**
     `A Delete or Replace notice in the bell names the host and session (when known) and shows the cleanup details (checkout left behind with path, Copy path when recorded, and reason, or unconfirmed container stop), or, for one that ended after its reply deadline, names the session and says that the Delete or Replace failed or could not be confirmed, and why. A late failure to delete a whole sandbox or container names the host, says which of the two it is and why it failed, and names no session (R-3575J).`
   - **Current detail (first paragraph):**
     `Beyond R-CP3RF (which notices are saved), such a notice names the host. A whole-environment failure names the sandbox or container alone (R-3575J). If a session Delete or Replace failed, it names the session, says so and gives the reason. If its outcome could not be confirmed, it says that instead and never calls it a failure. Otherwise it shows the Delete's cleanup details, including the path and reason for any checkout left behind and any container whose stop could not be confirmed.`
   - **Proposed detail (first paragraph):**
     `Beyond R-CP3RF (which notices are saved), such a notice names the host and, when it was recorded, the session. A whole-environment failure names the sandbox or container alone (R-3575J). If a session Delete or Replace failed, it says so and gives the reason. If its outcome could not be confirmed, it says that instead and never calls it a failure. Otherwise it shows the Delete's cleanup details, including the path and reason for any checkout left behind and any container whose stop could not be confirmed. Each left-behind folder path kept with the notice has Copy path (R-068V0). Older saved notices have neither the button nor, for a cleanup notice, the session.`
7. **`R-068V0` (`crates/farhelm-helm/src/notices/CONTRACT.md`, PR 2 — follows directly from settled behavior):**
   - **Current summary (opening sentences):**
     `Save each Delete or Replace cleanup notice once per host and session, best effort, whoever asked and however the reply went. Wake the feed on insert, preserve the original notice and read state on repeat, and include the saved ID in a timely app reply.`
   - **Proposed summary addition** (inserted right after `and include the saved ID in a timely app reply.`):
     `A saved cleanup notice also keeps the session's title and the left-behind folder paths it could keep, when known.`
   - **Proposed detail paragraph** (inserted after the first paragraph):
     `Besides the supervisor's words, a cleanup notice keeps the session's title from before the Delete and the folders the supervisor listed. Both are optional: a notice saved earlier has neither, and one from a supervisor that sends no list has no folders. The title is bounded like a late problem's. A path too long to keep, or beyond the number kept, is left out whole, never shortened, because the app offers it for copying; the notice's words still come from the supervisor unchanged.`
8. **`R-CJASV` (`crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 2 — follows directly from settled behavior):**
   - **Current summary:**
     ``The session Delete reply includes `archived: true` only when its last-reference teardown moved a checkout. The app gets `notice_id` exactly when the cleanup notice was saved. An agent never gets the ID. Other replies keep their JSON shapes.``
   - **Proposed summary:**
     ``The session Delete reply includes `archived: true` only when its last-reference teardown moved a checkout. The app gets `notice_id` exactly when the cleanup notice was saved, and `notice_paths` whenever the supervisor listed a left-behind folder path within R-068V0's limits, saved or not. An agent never gets the ID or the paths. Other replies keep their JSON shapes.``
   - **Current detail (second and third sentences):**
     ``A cleanup notice that could not be saved is sent without `notice_id` (R-TD4PH). An agent's Delete reply never carries the ID, although it uses the same type.``
   - **Proposed detail (second and third sentences):**
     ``A cleanup notice that could not be saved is sent without `notice_id` but still with its `notice_paths` (R-TD4PH). An agent's Delete reply never carries the ID or `notice_paths`, although it uses the same type; the notice's own words name the folders.``
9. **`R-APG16` (`crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 2 — follows directly from settled behavior):**
   - **Current summary:**
     ``A Replace's reply carries its source Delete's notice, shown wherever that Delete's result is, and `delete_notice_id` when that notice was saved in the notices bell.``
   - **Proposed summary:**
     ``A Replace's reply carries its source Delete's notice, shown wherever that Delete's result is, with `delete_notice_id` when that notice was saved in the notices bell and `delete_notice_paths` whenever that Delete listed a left-behind folder path within R-068V0's limits, saved or not.``
10. **`R-H800G` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`, PR 2 — follows directly from settled behavior):**
    - **Current summary (end):** `(exceptions in detail, including labels for the exit warning).`
    - **Proposed summary (end):**
      `(exceptions in detail, including labels for the exit warning and the Delete notice band).`
    - **Proposed detail paragraph** (inserted before `enforced_by:`):
      `Beside a notice in the Delete notice band (R-74JV4), the band may keep the title and host display name the session had when its Delete or Replace was sent, because the session is gone by the time the notice shows. They may predate a rename. Dismiss or a UI reset discards them.`
    - **History** (`spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`, dated when the edit is made):
      `(R-H800G): the Delete notice band names a session that is already gone, so it may keep the title and host name from when the request was sent. Source: plan rail-notices-and-checkout-trash.`
11. **`R-DNR1S` (`CONTRACT/checkouts-trash.md`, PR 3 — follows directly from settled behavior):**
    - **Current summary:**
      `Unreachable hosts stay visible in Trash but cannot be checked or deleted; unknown sizes make totals explicitly partial.`
    - **Proposed summary:**
      `Unreachable hosts stay visible in Trash but cannot be checked or deleted; unmeasured rows say "Size unknown", and unknown sizes make totals say "Size unknown" when nothing was measured or explicitly partial when some sizes were measured.`

### Concern checklist

- **Root `INTERNALS.md` triggers:**
  - `R-3BX7G` (helm–supervisor wire compatibility): **Yes (additive only).** Opened `crates/farhelm-proto/CONTRACT.md`
    (`R-GHG95`, `R-62WE3`, `R-BHMV9`) and `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-CJASV`): adding
    `#[serde(default, skip_serializing_if = "Vec::is_empty")] notice_paths: Vec<String>` to tolerantly decoded
    `ControlMsg::SessionDeleted` / `SessionDeletedOrSealed` is additive and requires no protocol version bump; agent
    Delete replies clear `notice_paths` so the agent relay shape stays unchanged.
  - `R-6D400` (terminal/agent host wire): No.
  - `R-RDJKN` (release site / web fetches / feedback endpoint): No.
  - `R-ZM4W8` (persisted state across restarts): **Yes (additive JSON only).** Opened
    `crates/farhelm-helm/src/notices/CONTRACT.md` (`R-JHPB3`, `R-068V0`) and `crates/farhelm-proto/src/notices.rs`:
    `session_title` and `paths` on `NoticeContent::LateDelete` use `#[serde(default, skip_serializing_if = ...)]`, so
    existing `helm.db` rows decode cleanly with no schema migration; `LateProblem.session_title` stays untouched.
  - `R-QMPWJ` (running sessions from older builds): No.
  - `R-C5698` (installer/updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Wire/protocol/persisted format/default/snapshot fixture: **Yes (additive only)** — `notice_paths` on Delete wire
     messages/replies, `delete_notice_paths` on `SessionReplaceReply`, and `session_title`/`paths` on
     `NoticeContent::LateDelete` (opened `crates/farhelm-proto/CONTRACT.md`,
     `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `crates/farhelm-helm/src/notices/CONTRACT.md`, and
     `crates/farhelm-helm/src/sessions/CONTRACT.md`). No HTTP contract fixture pins these shapes.
  2. Survives restart / running session after update: **Yes** — persisted `NoticeContent::LateDelete` rows survive helm
     restarts with full backward compatibility; no new supervisor in-memory state is added.
  3. Installer/updater/Mac bundle/release site: No.
  4. CLI surface agents are taught / terminal view: No (`farhelm agent delete` relays the supervisor's `notice` text
     unchanged, and agent Delete replies omit `notice_paths` per `R-CJASV`).
  5. Outbound connection / credential flow / trust decision / destructive action: **Yes — permanent Trash deletion guard
     wording and supervisor-supplied Copy path.** Opened `CONTRACT/checkouts-trash.md`,
     `crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md`, `CONTRACT/file-links.md`, and
     `crates/gui/farhelm-gui/src/components/CONTRACT.md`. Permanent deletion guards (`R-RXSFZ`, `R-NN29A`, `R-ZDJQM`)
     remain strictly unchanged (only their refusal messages name the blocking session(s)), and left-behind paths are
     never shortened (`R-039HR`), rendered escaped in monospace `HostText` beside plain `components::copy_button`
     (`R-07RYQ`, `R-7KPFS`, `R-1JGRX`, `R-KB6F9`).
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules" maps: No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - Every new **Copy path** button performs an instantaneous synchronous local clipboard write via plain
    `components::copy_button` (`R-1JGRX`, `R-KB6F9`, `R-3FK26`), introducing no async overlap.
  - Trash **Retry now** keeps its existing modal confirmation (`TrashButton::ask_retry`, `R-8P5AM`, `R-HVZFM`) and
    existing single-delete-in-flight serialization (`R-1BFZ9`); the change only surfaces live retrying state and exact
    unavailable reasons in the rail notice (and mirrors `"Retrying…"` on the matching Trash dialog row per `R-KJ5VF`)
    while removal runs asynchronously in the background (`R-69JHM`).

### Execution-time spec review

Before delivery, run the whole-stack spec-compliance review once per `plans/.agents/executing.md`, "Executing one plan",
step 11 (followed by the single holistic user-facing text review per `.agents/user-facing-text-review.md`), and follow
`.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up fixes. Any rule change not listed under
`### Must change` above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a
block at step 10. Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

## Release note

No release note needed.
