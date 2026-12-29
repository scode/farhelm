# Approval card agent names and keyboard scrolling

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It addresses two
items from the `user-experience-tweaks` effort (`efforts/user-experience-tweaks.md`) as a two-PR linear stack of draft
PRs:

1. `efforts/user-experience-tweaks/approval-cards-use-internal-agent-names.md` (open)
2. `efforts/user-experience-tweaks/link-card-text-unreachable-by-keyboard.md` (partially addressed by `#7174`, which
   wired `PageUp`/`PageDown`/`Home`/`End` from card controls; the body's own keyboard scroll stop and long-link
   regression test remain)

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
`cargo xtask records path plan/approval-card-safety` (`plans/.agents/outside-files.md`, "Files outside the repository").
Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder needs. Never
create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists or open `plan/approval-card-safety/*` PRs exist on GitHub, read the entire log and
  cross-check it against reality (VCS state, open PRs on GitHub, and any `## Decisions` section appended to this goal
  file) before resuming where the previous session left off (`plans/.agents/executing.md`, "Executing one plan", step
  7). Never start over and never inspect another holder's checkout or scratch directory.
- If neither exists, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-approval-card-safety-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/approval-card-safety` record directory. Resolve the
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
- The per-PR review gate keeps its demanded model and effort (`opus` at `high` effort), and scope reassessment runs at
  your own model and effort.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation ban and are never routed through galaxy-brain: the resume check, the cold reads of Blocked questions
  and delivery reports, the whole-stack spec-compliance review (`.agents/spec-compliance-review.md`), and the final
  holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort
  via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` watchdog
(`scripts/watchdog` in the `scode-build-goal` skill directory, resolved with `realpath`) writing to
`farhelm-plan-approval-card-safety-watchdog.json` in the parent directory of the executing checkout:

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

Make agent approval cards identify agents by their product names (and custom agent display names alongside their
registration IDs) instead of internal slugs, pause the answer buttons if a waiting card's displayed custom agent name
changes, and let keyboard users reach and scroll an overflowing approval card body that holds no focusable controls.

### Acceptance criteria

1. **Product agent names, custom agent display names, and live-rename pause on approval cards (PR 1):**
   - On launch and Restart cards (structured agent launches and command launches declaring an agent, new-environment and
     goal cards included) and template write/delete cards, show the agent's product name from `crate::harness::name`
     (`Antigravity (Farhelm)`, `Codex (Farhelm)`, `Grok (old)`, `Grok Build 2.x`, `Claude Code`, `Muse Code`,
     `Custom agent`, matching session rows and the card's shell row) instead of serialized wire slugs
     (`antigravity-acp`, `grok`, `custom`). Leave the existing `shell` row unchanged.
   - When a launch, Restart, declared command agent, or template names a custom agent registration ID:
     - Look up the registration in the store's `Collections` (`CustomAgent`).
     - If registered, show its display name as host-supplied text under `Custom agent` (`HostText::from_host`) and show
       its stable registration ID separately under `Custom agent ID` (`Fact::Identity("custom agent ID", ...)`, strict
       identity spelling) as extra detail.
     - If not registered (for example, deleted from the catalog), fall back to showing `Custom agent ID` alone with the
       raw registration ID (`Fact::Identity("custom agent ID", ...)`), matching the existing `Host` / `Host ID` fallback
       in `template_facts`.
     - If a template explicitly clears `custom_agent` (`Some(None)`), keep `Custom agent: None` unchanged.
   - Restart the 700 ms answer pause whenever the expanded card's displayed custom agent name changes while the card
     waits (rename, deletion, or registration appearing), retiring any prior pressed snapshot even when the answer bar
     does not move, while leaving unrelated custom agent changes free of pauses (`R-6DGH0`, `R-4VRJV`).
   - Update affected comments so none become false (`word`, the module docs, `Card`, `Fact::Identity`, and the
     registration comment in `template_facts` in `approvals/model.rs`, module docs in `approvals/card.rs`, `Arming` and
     `observe_card` docs in `approvals/answers.rs`, and `every_kind_shows_exactly_the_old_cards_content` docs in
     `approvals/model_tests.rs`), citing `R-4VRJV` or `R-PQBQ7` instead of restating cross-cutting contracts.
   - Update `R-4VRJV` (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`) and `R-PQBQ7` / `R-Z7K9Q`
     (`CONTRACT/agent-cli-approvals.md`) per `## Spec compliance` `### Must change`.
   - Keep unchanged unit/card test call sites contained via small local helpers passing `&Collections::default()`. Add
     model/card tests covering product names (`AntigravityAcp`, `CodexDirect`, `Grok`, `GrokBuild`, `Claude`, `Muse`,
     `Custom`), registered custom agents (escaped display name + strict identity ID), and deleted/unregistered custom
     agents across launch, command, Restart, and template cards, checking that `custom_agent_name` agrees with the name
     each card shows, plus a region test verifying a custom agent rename pauses the answers without moving the bar (no
     answer at 699 ms, answers at 700 ms) while an unrelated registration change starts no pause.
   - Update and publish affected GUI screenshot goldens (`crates/gui/farhelm-gui/tests/goldens.txt`) after inspecting
     the rendered diffs.
   - Remove `efforts/user-experience-tweaks/approval-cards-use-internal-agent-names.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (and update the section's item count in `INDEX.md`).
2. **Keyboard scroll stop on overflowing approval card bodies with no focusable controls (PR 2):**
   - Keep the existing `PageUp`/`PageDown`/`Home`/`End` scrolling from card buttons (`Copy ID`, answer buttons) wired by
     `components::scroll_from_controls` in `approvals/region.rs` (`#7174`).
   - When an approval card's body scrolls within the card (`!place.scrolls`), overflows (`max_offset().y >= px(1.)`),
     and holds no focusable controls (such as an `OpenUrl` link card with a long wrapped URL and short site, or a host
     card whose one-line facts fit), give the body its own named keyboard scroll stop via
     `components::scroll_stop_on_axis` (`Role::Region`, accessible name `"Request details"`, `Axis::Vertical`, inset
     focus ring, and `focus::OnPress::Keep` so pointer clicks never move focus onto the card per `R-EN4P4` / `R-PQ114`).
   - While that body scroll stop holds focus, keep it mounted on the same focus handle until focus leaves it — including
     if a layout change adds a focusable control inside the body, removes the overflow, or switches the region to
     whole-region scrolling (`R-1AA63`, `R-GF2M4`, `R-KNSJK`).
   - When the card body does not overflow (short cards like `https://example.com/`), or when it already holds a
     focusable control (a `ScrollBox` command/prompt, a target/source `Copy` button, or an overflowing `FactLine`), add
     no extra Tab stop so existing Tab walks (`restricted_tab_walks_the_card_and_waiting_headers_on_the_page`) stay
     compact and unchanged.
   - When the viewport is too short to pin (`place.scrolls == true`, `R-AVDHZ`), add no new body stop and reset any
     stale `body_scroll` offset. A body stop that already holds focus stays mounted on the same focus handle until focus
     leaves it; meanwhile its keys scroll `region_scroll`.
   - Update `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-KNSJK`, `R-4QMTF`, `R-PQ114`) and
     `CONTRACT/keyboard-focus.md` (`enforced_by` on `R-A06TZ`) per `## Spec compliance` `### Must change`.
   - Add focused real-text-system tests (`with_real_text_system`, `R-VE9DD`) in `approvals/region_tests.rs` on a link
     approval card with a 1500-character address and local-network note in a small window (without re-testing shared
     scroll-box keys, tiny-window button paging, or short-card Tab walk already covered elsewhere):
     - `End` from `Open`/`Allow` reveals the URL's tail and the local-network note.
     - `Tab` from `Copy ID` reaches the body's named scroll stop (`Role::Region`, `"Request details"`), and a line key
       (`Down`) and `End` scroll it to reveal the tail and note.
     - Clicking inside the body leaves keyboard focus where it was (`R-EN4P4`, `R-PQ114`).
     - Focusing the body stop and pushing a second waiting request so the region starts scrolling as a whole
       (`place.scrolls == true`) keeps focus on the body stop and lets `Down` and `End` scroll `region_scroll`; a window
       resize that removes overflow also keeps the focused stop mounted until focus leaves it (`R-1AA63`, `R-GF2M4`,
       `R-KNSJK`).
   - Remove `efforts/user-experience-tweaks/link-card-text-unreachable-by-keyboard.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (and update the section's item count in `INDEX.md`).
   - Remove this plan's `TODO.md` entry in this final code PR.
3. **Effort brief discipline:**
   - This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched (do NOT edit `Status:`,
     direction, existing decisions, `## Review of ...`, or add new TODOs). Reassess the effort in the delivery report,
     explaining what you learned and recommending how much to take on next.

## Decisions already made

Do not silently reverse any of these settled decisions:

1. **Focused scope and Product Council principles:** Drop out-of-scope polish (do not redesign `launch kind` or `effort`
   formatting, do not convert the existing `shell` row, do not touch unrelated approval card copy or `waiting_header`,
   and do not edit user-facing docs pages). Keep changes focused, minimal, and unambiguous.
2. **Overflow-gated body scroll stop with `focus::OnPress::Keep` and focus retention:** Match `FactLine` in
   `approvals/card.rs` for adding the stop only on overflow and using `focus::OnPress::Keep` (so clicking the body
   leaves keyboard focus untouched per `R-EN4P4` / `R-PQ114`, and short cards add no dead Tab stop), and match
   `DialogFrame`'s `region_with_stop` (`components/dialog.rs`) for `RegionReport` and keeping a focused stop mounted
   until focus leaves it (`R-1AA63`, `R-GF2M4`, `R-KNSJK`), scrolling `region_scroll` if the region switches to
   whole-region scrolling while the stop holds focus.
3. **Execution mode and review gate:** Explicit `no-workhorse` mode; per-PR review gate Option 1 (single fresh-context
   `opus` reviewer at `high` effort with the general charter; no per-PR spec-compliance review).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The two findings in `efforts/user-experience-tweaks/`
  (`approval-cards-use-internal-agent-names.md` and `link-card-text-unreachable-by-keyboard.md`), this triage's settled
  scope/mode/review decisions, and the `efforts/user-experience-tweaks.md` brief (ordinary code plan; leave the brief to
  plan review and keep `efforts/user-experience-tweaks/INDEX.md` and individual report files in step).
- **Binding repository constraints:** `AGENTS.md` (Conventional Commits, Changelog fragments, Tests and validation, Code
  rules), `plans/AGENTS.md`, `plans/.agents/executing.md`, `website/AGENTS.md` ("Regular changes do not edit docs
  pages"), and the rules in `## Spec compliance` (notably `R-6DGH0`, `R-4VRJV`, `R-PQBQ7`, `R-Z7K9Q`, `R-V4DS0`,
  `R-07RYQ`, `R-9KBGZ`, `R-7KPFS`, `R-N9C6S`, `R-A06TZ`, `R-W4PPP`, `R-HHRNV`, `R-1AA63`, `R-GF2M4`, `R-EN4P4`,
  `R-KNSJK`, `R-2ZY9Q`, `R-PQ114`, `R-4QMTF`, `R-8AQQD`, `R-ZGZWJ`, `R-AVDHZ`, `R-83KZX`, `R-48XTJ`, `R-6A4K7`,
  `R-VE9DD`, `R-SAMRN`, `R-ZXHK1`).
- **Planner-proposed implementation choices (with reasons and reuse analysis):**
  - **PR 1 (`approvals/model.rs`, `approvals/region.rs`, `approvals/answers.rs`):**
    - Reuse `crate::harness::name(harness)` via `Fact::Words("agent", crate::harness::name(...))` and
      `Fact::Words("declared agent", crate::harness::name(...))` (`Fact::Words` uses `own_words`, giving screen readers
      `"Agent: Antigravity (Farhelm)"` while preserving every product name's casing through `sentence_case`). Leave the
      existing `shell` row untouched. Keep `Fact::Value` only for host/user text (custom agent display name).
    - Pass `collections: &farhelm_helm_client::Collections` into `Card::of`, `facts`, `launch_facts`, and
      `template_facts`. `Collections` is a pure Rust type in `farhelm-helm-client` with `Collections::default()`, so
      unit tests in `model_tests.rs` stay window-free without mocking GPUI state. Add small local test helpers in
      `model_tests.rs` and `card_tests.rs` that supply `&Collections::default()` so unchanged tests do not churn (and to
      minimize overlap with `stop-card-pinned-tab-summary`).
    - Add a small helper `custom_agent_facts(id: &str, collections: &Collections, facts: &mut Vec<Fact>)` in
      `approvals/model.rs` that looks up `collections.get::<CustomAgent>(id)`: if present, pushes
      `value("custom agent", &agent.display_name)` (`HostText::from_host`) followed by
      `Fact::Identity("custom agent ID", id.to_owned())`; if absent, pushes
      `Fact::Identity("custom agent ID", id.to_owned())` alone. Use `"custom agent ID"` directly as the key (matching
      `Fact::Identity("host ID", ...)` in `template_facts` — no `compact()` arm needed, as `sentence_case` capitalizes
      only the first letter). Do **not** change `harness::custom_name`, which serves surfaces wanting a single fallback
      string without distinguishing registered vs deleted IDs.
    - Add a small helper (for example
      `pub(super) fn custom_agent_name(action: &ApprovalAction, collections: &Collections) -> Option<String>`) returning
      the currently displayed custom agent display name for any action that displays one (every launch and Restart kind,
      whether the agent is chosen or declared, and template write/delete; `None` when none is named or registered).
      Match `ApprovalAction` with no wildcard arm, as `first_message` does, so a new kind must decide. In
      `Region::card`, pass the store's `collections()` to `Card::of`; in `Region::observe`, resolve that
      `Option<String>` from the same `collections()` and pass it to `Arming::observe_card` alongside `stop`. In
      `Arming::observe_card` (`answers.rs`), store and compare it alongside `stop` so any change bumps `revision`
      (retiring prior pressed snapshots) and restarts the 700 ms pause (`R-6DGH0`, `R-4VRJV`).
    - Do **not** change `fields.kind` or `effort` formatting. Update comments made false by the change (`word`, the
      module docs, `Card`, `Fact::Identity`, and the registration comment in `template_facts` in `approvals/model.rs`,
      module docs in `approvals/card.rs`, `Arming`/`observe_card` docs in `approvals/answers.rs`, and
      `every_kind_shows_exactly_the_old_cards_content` docs in `approvals/model_tests.rs`).
  - **PR 2 (`approvals/card.rs`, `approvals/region.rs`):**
    - Reuse `components::scroll_stop_on_axis` (already imported and used by `FactLine` in `approvals/card.rs`) and
      `focus::scroll_region(...).report(&report)` (already used by `DialogFrame`'s `region_with_stop` in
      `components/dialog.rs`). Do **not** duplicate scroll-key or focus-ring logic, and do **not** refactor
      `DialogFrame`'s `region_with_stop` (which serves a different contract: non-overflow-gated, `OnPress::Focus`, and
      an invisible return-focus placeholder for macOS dialog questions).
    - Keep `CardState.body_scroll` as `Some(body_scroll)` even when `place.scrolls` is true (GPUI clamps its offset and
      `MoreBelow` stays blank because the body has full height), and add `region_scroll: Option<ScrollHandle>` on
      `CardState` set to `place.scrolls.then(|| self.region_scroll.clone())` (mirroring `BarWatch.region_scroll`). When
      `place.scrolls` is true, reset any stale `body_scroll` offset.
    - Extract a small `#[derive(IntoElement)] struct CardBody` (`RenderOnce`) inside `approvals/card.rs` (matching
      `FactLine`, `LongText`, and `MoreBelow` in the same file). Keep only `RegionReport` and the stop's focus handle in
      keyed state — do **not** add an `overflows: Rc<Cell<bool>>` cell, because `ScrollHandle` already retains the last
      layout's extent across frames (`MoreBelow` and `LongText` follow the same pattern). Compute
      `let overflows = body_scroll.max_offset().y >= px(1.);` in `render`, compare it again in `on_children_prepainted`
      with deferred `window.refresh()` on change (`R-6A4K7`), and mount `components::scroll_stop_on_axis`
      (`Role::Region`, label `"Request details"`, `Axis::Vertical`, `Ring::default()`, `focus::OnPress::Keep`) outside
      the `focus::scroll_region` it reports on (as in `region_with_stop`, so the stop does not count itself) when
      `focused || (region_scroll.is_none() && overflows && !holds_stops)`, passing
      `region_scroll.as_ref().unwrap_or(&body_scroll)` as the stop's scroll target so a stop that already holds focus
      when `place.scrolls` becomes true stays mounted and scrolls `region_scroll`.

### PR slicing (2 bite-sized PRs in one linear stack)

1. **PR 1 (`plan/approval-card-safety/01-approval-card-agent-names`):**
   - Update `crates/gui/farhelm-gui/src/approvals/model.rs` (`Card::of`, `facts`, `launch_facts`, `template_facts`,
     `custom_agent_facts`, `custom_agent_name`, and the affected doc/inline comments),
     `crates/gui/farhelm-gui/src/approvals/region.rs` (pass store `collections()` into `Card::of` and resolve custom
     agent display name in `Region::observe`), `crates/gui/farhelm-gui/src/approvals/answers.rs` (compare custom agent
     display name alongside Stop facts in `Arming::observe_card` and update `Arming`/`observe_card` docs), and
     `crates/gui/farhelm-gui/src/approvals/card.rs` (update module doc noting custom agent registrations are read).
   - Update `crates/gui/farhelm-gui/src/approvals/model_tests.rs` (helper passing `&Collections::default()`, updated
     `every_kind_shows_exactly_the_old_cards_content` doc comment, product-name and registered/deleted custom-agent
     tests across launch, command, Restart, and template cards plus `custom_agent_name` agreement check),
     `crates/gui/farhelm-gui/src/approvals/card_tests.rs` (helper + custom-agent escaping/identity coverage),
     `crates/gui/farhelm-gui/src/approvals/region_tests.rs` (custom-agent rename pause test modeled on
     `stop_facts_pause_every_answer_without_moving_the_bar`), and `crates/gui/farhelm-gui/src/goldens/approvals.rs`.
   - Regenerate, inspect, and publish affected GUI goldens (`crates/gui/farhelm-gui/tests/goldens.txt`).
   - Update `R-4VRJV` in `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` and `R-PQBQ7` / `R-Z7K9Q` in
     `CONTRACT/agent-cli-approvals.md` per `## Spec compliance` `### Must change`.
   - Remove `efforts/user-experience-tweaks/approval-cards-use-internal-agent-names.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the category count).
   - Add a changelog fragment under `releasing/changelog.d/`.
2. **PR 2 (`plan/approval-card-safety/02-approval-card-body-scroll-stop`):**
   - Add `CardBody` (`RenderOnce`) with overflow-gated, focus-preserving `components::scroll_stop_on_axis` in
     `crates/gui/farhelm-gui/src/approvals/card.rs`, and pass
     `region_scroll: place.scrolls.then(|| self.region_scroll.clone())` (while keeping `body_scroll: Some(body_scroll)`
     and resetting `body_scroll` offset when `place.scrolls` is true) in
     `crates/gui/farhelm-gui/src/approvals/region.rs`.
   - Add focused real-text-system tests in `crates/gui/farhelm-gui/src/approvals/region_tests.rs` for the 1500-char
     local-network link card (`End` from `Open`/`Allow`, `Tab` to `"Request details"` with `Down`/`End`, click keeps
     focus, and focused stop surviving both an arriving request switching to whole-region scroll — with `Down`/`End`
     scrolling `region_scroll` — and a resize removing overflow).
   - Update `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-KNSJK`, `R-4QMTF`, `R-PQ114`) and
     `CONTRACT/keyboard-focus.md` (`enforced_by` on `R-A06TZ`) per `## Spec compliance` `### Must change`.
   - Remove `efforts/user-experience-tweaks/link-card-text-unreachable-by-keyboard.md`, its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the category count), and this plan's `TODO.md` entry.
   - Add a changelog fragment under `releasing/changelog.d/`.

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`,
`.agents/test-authoring.md` (supply `.agents/test-authoring.md` verbatim to the per-PR reviewer when tests change), and
`plans/.agents/outside-files.md`, "The maintainer's settings" (use boats or the SSH test worker when configured):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- Recorded nextest run via `python3 scripts/record-test-run.py` covering `farhelm-gui` approval tests
  (`test(/^approvals::/)`)
- Recorded GUI golden check (`scripts/check-gui-goldens.py`, plus `--update` and `scripts/gui-goldens.py publish` in PR
  1 after inspecting rendered diffs)
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
- `python3 -B scripts/spec-for check`
- `python3 -B scripts/todo-picker.py check`
- `python3 releasing/check-changelog.py format`
- `dprint check` on touched Markdown files

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, refactoring `DialogFrame`'s
`region_with_stop` across all dialogs, changing `farhelm-proto` wire types, or redesigning unrelated approval card
facts), or if repeated corrective reviews hit the same component, run a fresh-context review at your own model and
effort using this exact charter:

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

- Use the `jjstack` skill to build the two-PR linear stack of draft PRs on `main@origin` (or on this plan's own open PRs
  when resuming — never another plan's PRs, and never rebase mid-stack or before delivery; see
  `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/approval-card-safety/01-approval-card-agent-names` and
  `plan/approval-card-safety/02-approval-card-body-scroll-stop`.
- Keep PRs as drafts; never mark ready and never merge. Restructure a PR in place rather than stacking a fixup PR on top
  (including an open PR from an earlier run of this plan).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit anything under `plans/` (`plans/AGENTS.md`, "Editing rules").
- Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"); leave a brief factual pointer note in `website/docs-notes.d/` only if a
  non-obvious gotcha could otherwise be missed during a future docs refresh.
- Before every push, follow `plans/.agents/executing.md`, step 9 (confirm your claim id via `queue status`, push records
  before pushing the bookmark, and log pushed commits).

## Review gate

Before finishing each PR in the stack, delegate an independent review of that PR's changes to a **single fresh-context
agent on `opus` at `high` effort** (Option 1 — explicit demand). Launch natively if your harness supports `opus` at
`high` effort natively, or through `$scode-harness-shellout` otherwise; do not embed harness launch commands here.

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
this plan changes user-visible in-app wording (`Custom agent ID`, `"Request details"`, and agent display names on
cards), remember to run the single final holistic user-facing text review (`gemini-4-neon` at `high` effort via
Antigravity per `.agents/user-facing-text-review.md`) at step 11 right after the whole-stack spec-compliance review.

## Decision logging

Log every major design or implementation decision in `log.md` (inside the `plan/approval-card-safety` record) as it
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

None.

## Done criterion

The goal is achieved when both draft PRs exist in one linear stack on the step-6 base, each has passed its `opus`
(`high`) review gate and required validation checks (including GUI golden verification), both kept findings are removed
from `efforts/user-experience-tweaks/` and its `INDEX.md`, this plan's `TODO.md` entry is removed in PR 2, and any
`## Decisions` entry is satisfied. Whole-stack spec-compliance review, holistic user-facing text review, and delivering
the report (including the `user-experience-tweaks` effort reassessment) are the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", step 11).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Planned paths** (2 shards — 203.6 KB must-read, 0 KB legacy):
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/approvals/model.rs \
    crates/gui/farhelm-gui/src/approvals/card.rs \
    crates/gui/farhelm-gui/src/approvals/region.rs \
    crates/gui/farhelm-gui/src/approvals/answers.rs \
    crates/gui/farhelm-gui/src/approvals/model_tests.rs \
    crates/gui/farhelm-gui/src/approvals/card_tests.rs \
    crates/gui/farhelm-gui/src/approvals/region_tests.rs \
    crates/gui/farhelm-gui/src/goldens/approvals.rs \
    crates/gui/farhelm-gui/tests/goldens.txt \
    crates/gui/farhelm-gui/src/approvals/INTERNALS.md \
    crates/gui/farhelm-gui/src/components/CONTRACT.md \
    CONTRACT/agent-cli-approvals.md \
    CONTRACT/keyboard-focus.md
  ```
- **Affected product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part agent-cli-approvals`
  - `python3 -B scripts/spec-for --part keyboard-focus`
  - `python3 -B scripts/spec-for --part harness-custom`
  - `python3 -B scripts/spec-for --part open-url-and-tunnels`

### Must honor

- `CONTRACT/agent-cli-approvals.md` (`R-6DGH0`, `R-FAE6X`, `R-V4DS0`, `R-TV19V`, `R-NXJE0`, `R-ZGZWJ`, `R-AVDHZ`,
  `R-J2DEK`, `R-ZT5HP`, `R-AWCHE`, `R-2SP52`, `R-WSGMQ`): Pause answers for 700 ms on every displayed change (including
  a custom agent's displayed name changing while waiting, on Restart cards too); show accurate facts as labelled data in
  one card shape; keep URLs wrapping in full, identifiers on one line with overflow cues, `MoreBelow` pinned above
  answers (blank when the whole region scrolls), Copy ID as the shortcut landing stop, and permissions/template display
  intact.
- `CONTRACT/agent-cli-environments.md` (`R-GHTWC`), `CONTRACT/agent-cli-launch.md` (`R-2Q33Z`),
  `CONTRACT/agent-cli-core.md` (`R-1K60C`), & `CONTRACT/open-url-and-tunnels.md` (`R-5Q2Z8`, `R-FHWR1`): New-environment
  cards follow `R-PQBQ7`; keep full prompts, full URLs, local-network explanations, and Stop-reading pauses intact.
- `CONTRACT/keyboard-focus.md` (`R-1AA63`, `R-GF2M4`, `R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-54J4H`, `R-613A0`, `R-R6TZG`):
  Arriving requests and layout shifts never move focus (a focused body stop stays mounted until focus leaves it); give
  overflowing approval card bodies that hold no focusable controls a named `Role::Region` tab stop reachable on macOS
  and Linux; leave short cards and cards with focusable body controls free of extra Tab stops; keep `Copy ID` as the
  approval shortcut landing stop; keep rows accessible as field+value labels.
- `CONTRACT/security.md` (`R-07RYQ`, `R-ZTSHZ`) & `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-7KPFS`,
  `R-BHA03`, `R-9KBGZ`, `R-V21EK`, `R-N9C6S`): Escape and direction-isolate custom agent display names as `HostText` and
  draw custom agent registration IDs with strict identity spelling (`Fact::Identity`), never concatenating host text
  into app prose outside `HostSentence`.
- `CONTRACT/helm-connection.md` (`R-G9KB0`): Input acts on the frame shown (retire prior pressed snapshots when the
  displayed custom agent name changes).
- `CONTRACT/harness-custom.md` (`R-H4WEE`) & `crates/farhelm-helm/src/approvals/CONTRACT.md` (`R-6CE4M`): Existing
  launches keep their commands when a registration changes; what the card shows matches what the approval executes
  (display-only name lookup; helm still resolves by registration ID).
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-EN4P4`, `R-P1QYF`) &
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-2ZY9Q`, `R-N004A`, `R-8AQQD`, `R-Q56DY`, `R-ZXHK1`): Build the
  body scroll stop on `components::scroll_stop_on_axis` with `focus::OnPress::Keep` so clicking never moves keyboard
  focus onto a card; keys apply only while focused; `scroll_from_controls` keeps `PageUp`/`PageDown`/`Home`/`End`
  working from card buttons; affected GUI goldens stay refreshed and green.
- `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` (`R-B9RH8`) & `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`
  (`R-P3E9Z`, `R-83KZX`): Answers continue to use the approval ID and session references keep Copy (registration IDs
  need no Copy button); keep header, From line, `MoreBelow`, and answer bar fixed inside the cap, with whole-window and
  whole-region fallbacks intact.
- `INTERNALS.md` (`R-48XTJ`) & `crates/gui/farhelm-gui/INTERNALS.md` (`R-6A4K7`, `R-SAMRN`, `R-VE9DD`, `R-A9CWW`):
  Dispatch agent product names through `crate::harness::name` with no per-harness branches in `approvals/`; defer
  refresh from prepaint; keep distinct card-scoped keys (`custom agent` vs `custom agent ID`); test layout-dependent
  scrolling under `with_real_text_system`.

### Must change

Routine spec alignments (none qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer"):

1. **`R-4VRJV` (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`)** — _PR 1; follows directly from `R-6DGH0`
   (unchanged)_:
   - **Current Summary parenthesis:** `(including the Stop target's displayed status, tab count or freshness)`
   - **Proposed Summary parenthesis:**
     `(including the Stop target's displayed status, tab count or freshness, or a custom agent's displayed name)`
   - **Current Detail second sentence:**
     `A change in the Stop information restarts the pause even when the buttons stay put.`
   - **Proposed Detail second sentence:**
     `A change in the Stop information or in a custom agent's displayed name restarts the pause even when the buttons stay put.`
   - **`enforced_by`:** Append the new custom-agent rename pause test in `approvals/region_tests.rs`.
2. **`R-PQBQ7` (`CONTRACT/agent-cli-approvals.md`)** — _PR 1; follows directly from settled user-requested display
   (registration ID stays visible; no permission, default, or answer changes)_:
   - **Current Summary phrase:** `agent and its choices with its full start command`
   - **Proposed Summary phrase:**
     `agent by its product name (a custom agent also by its registration ID and, while registered, its current display name) and its choices with its full start command`
   - **Proposed Detail addition** (new paragraph after the one beginning
     `An agent's card shows the agent and its choices`):
     ``Launch and Restart cards name an agent type, declared ones included, by its product name (`Antigravity (Farhelm)`), never its internal word. A custom agent shows its current display name and, as a separate fact, its registration ID, since the name can change or be shared. When the registration is gone, the ID stands alone.``
   - **`enforced_by`:** Append the new model tests for product names and for registered and deleted custom agents
     (including a Restart card).
3. **`R-Z7K9Q` (`CONTRACT/agent-cli-approvals.md`)** — _PR 1; follows directly from `R-PQBQ7` and settled request_:
   - **Proposed Detail addition** (new last sentence):
     `The card names the template's agent and custom agent as a launch card does (R-PQBQ7).`
   - **`enforced_by`:** Append the new template-card test in `approvals/model_tests.rs`.
4. **`R-KNSJK` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`)** — _PR 2; follows directly from settled behavior
   and `R-1AA63`_:
   - **Current Summary:**
     `A region with nothing focusable gets its named tab stop from the component layer's one scroll stop; a dialog's stop that has focus stays until focus leaves it.`
   - **Proposed Summary:**
     `A region with nothing focusable gets its named tab stop from the component layer's one scroll stop; a dialog's stop or an approval card body's that has focus stays until focus leaves it.`
   - **Current Detail last sentence:**
     `A dialog's stop that has focus stays until focus leaves it, also when the body holds a tab stop again (R-1AA63).`
   - **Proposed Detail replacement:**
     `An approval card's body gets the stop only while it also overflows, and not while the region scrolls as a whole (R-AVDHZ), so a short card adds no tab stop. A dialog's stop or an approval card body's that has focus stays until focus leaves it, also when the body holds a tab stop again (R-1AA63). The card's also stays when its body no longer overflows or the region starts to scroll as a whole. While the region scrolls as a whole, the stop's keys scroll the region.`
   - **`enforced_by`:** Append the new body-stop and focus-retention tests in `approvals/region_tests.rs`.
5. **`R-4QMTF` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`)** — _PR 2; records existing `#7174` behavior and
   `R-W4PPP`_:
   - **Proposed Detail addition** (inserted after
     `The answers to an anchored question also scroll its capped host-value line.`):
     `An approval card's buttons scroll its body, or the whole region when that scrolls instead (R-AVDHZ).`
   - **`enforced_by`:** Append the new long-link card test in `approvals/region_tests.rs`.
6. **`R-PQ114` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`)** — _PR 2; follows directly from `R-EN4P4`_:
   - **Current Detail sentence:**
     `An approval card's scrolling boxes and values don't take focus from a press either, so a click there can't leave focus on a card that is about to go (R-EN4P4).`
   - **Proposed Detail sentence:**
     `An approval card's scrolling boxes, values and body don't take focus from a press either, so a click there can't leave focus on a card that is about to go (R-EN4P4).`
   - **`enforced_by`:** Append the new click-keeps-focus body-stop test in `approvals/region_tests.rs`.
7. **`R-A06TZ` (`CONTRACT/keyboard-focus.md`)** — _PR 2; mechanical `enforced_by` update only (no rule text change)_:
   - Append the new approval-card body scroll-stop test in `approvals/region_tests.rs` to `enforced_by`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Wire/persisted compatibility or snapshot fixtures: No wire or persisted format change; GUI golden fixtures in
     `crates/gui/farhelm-gui/tests/goldens.txt` (`approval_*` scenes showing agent names) change visually in PR 1 and
     are refreshed, inspected, and published in PR 1.
  2. Surviving restart or running session after update: No.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes (display and pause trigger)** —
     changes consent-card text (agent product names and live custom agent display names with registration IDs) and
     extends the 700 ms answer pause to custom agent name changes while waiting, plus adds keyboard body scrolling for
     full URLs/notes. Opened `CONTRACT/agent-cli-approvals.md`, `CONTRACT/security.md`, `CONTRACT/keyboard-focus.md`,
     `CONTRACT/harness-custom.md`, `CONTRACT/open-url-and-tunnels.md`,
     `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`, `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`,
     `crates/gui/farhelm-gui/src/components/CONTRACT.md`, and `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (manifest
     edges caught all but `harness-custom`, which needs no edge).
  6. Per-harness or per-provider branch outside `AGENTS.md` Code rules (`R-48XTJ`): No — calls `crate::harness::name`
     and `CustomAgent` catalog lookup.
- **Short UI operations:** Satisfied — no new asynchronous operation or overlapping action is introduced; approval card
  rendering is synchronous and answers remain serialized under `OpKey::approval(&approval.id)` and the 700 ms pause.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11, and
handle any follow-up edits under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed
above that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
