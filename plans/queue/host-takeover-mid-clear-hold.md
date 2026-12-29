# Return `/clear`-held prompts as unsent drafts when another Farhelm takes over a host

## Goal

Execute triage outcome `trailing-completed-replacement-clear-receive-held.md` per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": whenever a host's connection state
reports that another Farhelm installation took over the host (`HostStateView::OwnedElsewhere`), immediately return all
locally held `/clear` prompts across every affected chat session on that host (mounted, parked, hidden by a filter, or
unmounted) as unsent drafts (into the session's empty prompt box, or into `Up` history if the editor is occupied), while
leaving normal auto-sending across ordinary network disconnects intact. Update `R-A70GF` in
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, add the narrow `R-H800G` outbox-host exception in
`crates/gui/farhelm-gui/src/store/CONTRACT.md`, record both in `spec-lore/`, and add regression tests.

### Complexity stop-gate (mandatory)

Verbatim from the maintainer's 2026-12-28 triage decision in `TRIAGE_OUTCOMES.md`:

> "If this turns out significantly more complicated during implementation, the plan should simply stop, and as a
> follow-up item, inform that it was not taken because of complexity."

Keep this strictly a small GUI-only change (on the order of ~30–50 lines of production Rust across `outbox.rs`,
`view.rs`, `drafts.rs`, and `session.rs`, plus the `R-A70GF` and `R-H800G` spec updates, `HISTORY.md` entries, and
tests). Add no wire protocol fields, no helm or supervisor changes, no durable clear correlation IDs, and no cross-crate
plumbing.

If during implementation this turns out significantly more complicated than that bounded GUI-only change, **stop
implementation immediately**: do not force a complex patch, do not edit `TRIAGE_OUTCOMES.md` or delete
`review_feedback_queue/trailing-completed-replacement-clear-receive-held.md`, push no broken or partial PR, and block
via `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`) with the concrete evidence of why it
proved significantly more complicated so the maintainer can close the plan as a follow-up noting that
`trailing-completed-replacement-clear-receive-held.md` was not taken because of complexity.

### Acceptance criteria

1. When the UI channel delivers a `Collection::Hosts` update showing a host in `HostStateView::OwnedElsewhere { .. }`:
   - Every session belonging to that host in `PromptDrafts` (mounted, parked, hidden by a filter — including a session
     filtered out before `/clear` — or unmounted) has its held `/clear` prompts (`State::Held` and `State::Ready`, i.e.,
     `entry.held()`) transitioned to `State::Returned(HandedBack::CutOff)`, with `opening = false` and
     `opening_id = None`.
   - If the host is later taken back and the chat reconnects to a snapshot with `conversation == old + 1` (for example,
     another installation abandoned or failed the first `/clear` and completed a replacement `/clear`), those returned
     prompts are never auto-sent into that conversation.
   - While the unavailable card is displayed under `OwnedElsewhere`, the surface stays inert (`put_back` does not run)
     and `unavailable_messages` continues to expose the returned prompts as `Delivery::NotSent`.
   - Once the host is taken back and the editor is drawn, `put_back` places the oldest returned prompt into an empty
     editor (with its chips and recordings), or into `Up` history (`Place::History`) if the user has since typed text,
     added chips, started an upload, or entered a history walk; any additional returned prompts go into `Up` history.
2. Ordinary network disconnects (`Connecting`, `Unreachable`, stream drops without `OwnedElsewhere`) continue to keep
   `/clear`-held prompts held and auto-send them into the immediate successor conversation (`old + 1`) on reconnect.
3. Implementation shape stays minimal and clean:
   - In `crates/gui/farhelm-gui/src/direct_agent/outbox.rs`: add `Outbox::return_held(&mut self) -> bool` clearing
     `opening` and `opening_id` and transitioning every `entry.held()` entry to `State::Returned(HandedBack::CutOff)`
     (keeping it separate from `Outbox::clearing` and `Outbox::close`).
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs`: add thin `SessionOutbox::return_held(&self) -> bool`.
   - In `crates/gui/farhelm-gui/src/drafts.rs`: store `host: Option<i64>` directly beside each `SessionOutbox` in
     `PromptDrafts.outboxes` (no separate `outbox_hosts` map, no `observe_launch` hook, no nonexistent `host_taken_over`
     hook). Populate `host` once in `drafts::outbox` from `session::current_store(cx)` ->
     `collections().get::<SessionRow>(session).map(|r| r.host)`, backfill it in one line inside `remember_hidden` if
     still `None` right before a `SessionRow` is removed, and discard it automatically on a UI reset
     (`drafts.ui != ui`). Add `pub(crate) fn return_held_for_host(host: i64, rows: &Collections, cx: &mut App)` that
     checks the live `rows.get::<SessionRow>(key).map(|r| r.host)` first and falls back to the co-located `host`, calls
     `outbox.return_held()`, and calls `cx.refresh_windows()` if any outbox changed.
   - In `crates/gui/farhelm-gui/src/session.rs`: in `ChannelEvent::Changes(changes)`, right after
     `store.apply(&changes, cx)`, when `changes.collection == Collection::Hosts`, check each upserted host key in
     `changes.upsert`; when `store.collections().get::<HostView>(key)` is `HostStateView::OwnedElsewhere { .. }`, call
     `crate::drafts::return_held_for_host(host.id, store.collections(), cx)`.
4. Update specs and history in the same PR (exact planned wording in `## Spec compliance`, `### Must change`):
   - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: `R-A70GF` (and wire new takeover test names into
     `enforced_by:`). Leave the four existing `no longer` occurrences in `R-A70GF` intact — they describe live runtime
     state transitions, not history.
   - `crates/gui/farhelm-gui/src/store/CONTRACT.md`: narrow `R-H800G` exception permitting `PromptDrafts` to keep the
     host registry ID beside each outbox, reading the live session row first and discarding it on a UI reset (and wire
     the hidden-session / UI-reset cache test into `enforced_by:`).
   - Add dated decision entries in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (citing `R-A70GF`) and
     `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md` (citing `R-H800G`).
5. Add regression tests in `crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs` (plus unit tests in `outbox.rs`
   and `drafts.rs` as appropriate) covering:
   - `OwnedElsewhere` mid-`/clear` (both `State::Held` and `State::Ready` under a veil), followed by taking the host
     back and reconnecting to `conversation == OLD + 1` -> held prompt is returned to the empty editor, never auto-sent.
   - Same takeover when the user already typed a new draft -> returned prompt goes to `Up` history without overwriting
     the draft or sending.
   - Multiple affected sessions on the taken-over host — mounted, parked/unmounted, and filtered-out/hidden where
     `SessionRow` is absent from `store.collections()` (including verifying the co-located host cache clears on UI
     reset) — all return their held prompts, while a held prompt on a different unaffected host stays held.
   - Ordinary disconnect (`Unreachable` / `Connecting`) still auto-sends on reconnect to `OLD + 1`.
6. Complete triage bookkeeping in the same single PR per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute
   triage outcomes": delete `review_feedback_queue/trailing-completed-replacement-clear-receive-held.md`, remove its
   entry from `review_feedback_queue/INDEX.md`, move its entry (with updated `Execution:` recording change ID, bookmark,
   and PR URL) from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a `kind: fixed` changelog
   fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").

## Decisions already made

### Maintainer's request and settled decisions (from `TRIAGE_OUTCOMES.md` and planning)

- **Triage outcome (`trailing-completed-replacement-clear-receive-held.md`):** `fix spec+code`.
- **Decision (verbatim):** Maintainer chose "Return `/clear`-held messages as unsent drafts whenever another
  installation takes over" (`fix spec+code`) on 2026-12-28 (submitted 2026-12-29T05:04Z), with explicit complexity gate:
  "If this turns out significantly more complicated during implementation, the plan should simply stop, and as a
  follow-up item, inform that it was not taken because of complexity." Update
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` R-A70GF.
- **Completion criteria (verbatim):** When a host disconnects because another installation took it over
  (`OwnedElsewhere`), return all locally held `/clear` prompts across affected sessions to each session's prompt box (or
  Up history if the user has since typed something else), while preserving normal auto-sending across ordinary network
  disconnects. Update R-A70GF and add regression tests. Complexity gate: if implementation turns out significantly more
  complicated than the expected GUI-only change (~30–50 lines), stop and report as a follow-up that it was not taken due
  to complexity.
- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort.
- **Release note:** `No release note needed.` (settled on the planning questions page; the PR still leaves a
  `kind: fixed` changelog fragment for the folded full list).

### Binding repository constraints

- `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": one PR per outcome; never split
  `fix spec+code` across PRs; record change ID, bookmark, and PR URL in `TRIAGE_OUTCOMES_ARCHIVE.md` in the same PR.
- `plans/.agents/executing.md`, "Executing one plan": stay on the step-6 base without rebasing mid-run or before
  delivery; no per-PR spec-compliance review at step 8; run one whole-stack spec-compliance review at step 11. Step 11's
  user-facing text review is skipped because this change reuses `HandedBack::CutOff` / `UNSENT_TEXT` /
  `Delivery::NotSent` with no new or modified user-visible wording.
- `plans/AGENTS.md`, "Editing rules" and `website/AGENTS.md`, "Regular changes do not edit docs pages": never edit
  `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.
- `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`,
  and `docs/test-sleep-check.md`: run tests via `python3 scripts/record-test-run.py` (using boats or the SSH test worker
  per `plans/.agents/outside-files.md`, "The maintainer's settings"), apply `.agents/test-authoring.md` and supply it
  verbatim to the PR reviewer, and run `python -B scripts/check-test-sleeps.py`.

### Planner-proposed implementation choices

- **Store `host: Option<i64>` directly beside each `SessionOutbox` in `PromptDrafts.outboxes`** instead of adding a
  parallel `outbox_hosts: HashMap<String, i64>` synced across extra hooks or broadening `ExitLabel`'s lifetime. Because
  `HostView.entry_uuid` is `#[serde(skip)]` on the wire, `SessionRow.host: i64` (immutable per `R-C8037`) is how the GUI
  matches sessions to hosts. Co-locating `Option<i64>` beside each outbox (populated in `drafts::outbox` with a 1-line
  backfill in `remember_hidden`) covers even pre-filtered-before-`/clear` sessions cleanly without extra lookup tables
  or blurring `ExitLabel`'s retention contract, paired with the narrow `R-H800G` exception.
- **Keep `Outbox::return_held` separate from `Outbox::clearing` and `Outbox::close`:** `clearing(false)` intentionally
  leaves `State::Ready` alone (a ready-under-veil batch must survive setup completion), while `close()` marks non-held
  unsettled entries `closed = true`, which would be wrong on `OwnedElsewhere` because the agent run has not ended.
- **Dispatch from `session.rs`'s `ChannelEvent::Changes` on `Collection::Hosts` only** (not `ChannelEvent::Snapshot`,
  which installs a fresh `UiSession` that already resets `PromptDrafts`, and not per-view `follow_store`, which would
  miss unmounted outboxes).

## Implementation outline and requirement sources

### Existing paths and mechanisms reused

- `crates/gui/farhelm-gui/src/direct_agent/outbox.rs`: reuses `Entry::held()`
  (`matches!(self.state, State::Held | State::Ready)`), `HandedBack::CutOff`, and `Outbox::snapshot` (which already
  leaves `State::Returned(_)` untouched on subsequent reconnects).
- `crates/gui/farhelm-gui/src/direct_agent/view.rs`: reuses `SessionOutbox`, `DirectAgentView::put_back`, `composer`
  (which skips `put_back` while `self.inert`), and `unavailable_messages` (which already exposes
  `State::Returned(HandedBack::CutOff)` with `place != Some(Place::Editor)` as `Delivery::NotSent`).
- `crates/gui/farhelm-gui/src/drafts.rs`: reuses `PromptDrafts.outboxes` and its automatic UI-session reset, plus
  `remember_hidden` and `cx.refresh_windows()` (matching `drafts::refresh_unavailable` / `keep_initial`).
- `crates/gui/farhelm-gui/src/session.rs`: reuses `ChannelEvent::Changes(changes)` post-`store.apply` dispatch beside
  `remember_hidden` and `remember_removed_hosts`, passing `store.collections()` from inside `store.update(...)` to avoid
  GPUI re-entrant borrows on `HelmStore`.

### PR slicing and validation

- **Single PR:** `plan/host-takeover-mid-clear-hold/01-return-held-on-takeover`
  (`fix: return /clear-held prompts when another Farhelm takes over the host` or equivalent Conventional Commit title
  per `AGENTS.md`, "Conventional Commits"). Contains the code changes, `R-A70GF` and `R-H800G` spec updates,
  `HISTORY.md` entries, tests, changelog fragment, and triage bookkeeping.
- **Validation:** choose and report checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
  `.agents/validation.md`, running slow builds/tests on boats or the SSH test worker when configured
  (`plans/.agents/outside-files.md`, "The maintainer's settings"):
  - `python3 scripts/record-test-run.py nextest -p farhelm-gui --lib -E 'test(direct_agent::outbox::) | test(direct_agent::tests::clear_hold::) | test(drafts::tests::)'`
  - `cargo clippy -p farhelm-gui --all-targets -- -D warnings`
  - `cargo fmt --check`
  - `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
  - `python3 -B scripts/spec-for check`
  - `python3 releasing/check-changelog.py format`
  - `dprint check` on touched Markdown files
  - Step 11 whole-stack spec-compliance review (user-facing text review skipped since no user-visible wording changes).

## Scope reassessment

Before implementing any substantial departure from the outline above, first check the maintainer's complexity stop-gate
above (if the departure would make the work significantly more complicated than the bounded ~30–50-line GUI-only change,
stop and block under that gate rather than expanding). For any bounded departure within the complexity gate, run a
fresh-context review at the executing session's own model and effort with this exact charter:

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

Supply the original triage request, settled decisions, outline, current diff, and proposed departure (what changed, why
it is necessary, and what simpler alternative was ruled out). A new wire field, supervisor hook, durable correlation ID,
separate lookup map, recovery protocol, or unplanned generalization signals such a departure (examples, not a
blacklist). A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option
stays within agreed scope and within the complexity gate: decide it after reassessment and log it as `DECISION`.
Repeated corrective reviews of the same component also require reassessing its necessity before another repair round.
Reuse an existing review checkpoint rather than scheduling periodic swarms or reviewing every helper. Give any
same-model sub-agent bounded units within the outline; unapproved new mechanisms are outside its task, and if discovered
mid-unit it leaves that part unimplemented and reports the dependency honestly.

## The checkout

This goal runs inside a checkout of `scode/farhelm` (never named by path). The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory; never fall
back to an enclosing checkout). Before starting the resume protocol, confirm that at least one remote of that nearest
checkout points to `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs with or without
`.git` match). If it does not, stop immediately, write nothing (not even a log), and report that the session must start
from a checkout of `scode/farhelm`. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/host-takeover-mid-clear-hold` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory (never create a log file beside the
checkout). If `log.md` already exists or open `plan/host-takeover-mid-clear-hold/*` PRs exist, read the whole log, the
open PRs, and any `## Decisions`, write the "where this stands" entry, and run the required sub-agent resume check per
`plans/.agents/executing.md`, "Executing one plan", step 7 before resuming where the previous holder left off. If
`log.md` does not exist and no open PRs exist, treat this as a fresh start and open the claim with an entry naming your
slot and claim id.

## Execution mode

This goal runs in explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a
lower effort than your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
point. If `scode-galaxy-brain` is already active when the run starts, this explicit `no-workhorse` choice is the
maintainer's express instruction to stop it.

Sub-agents at your own model and effort are allowed and worth considering when they will finish the work sooner without
costing quality, at your judgment (using separate worktrees or jj workspaces if concurrent writers could otherwise
conflict, merging results back while you own the `jjstack` stack and every PR). The scope reassessment review runs at
your own model and effort, and the per-PR review gate keeps its demanded model and effort (`opus` at `high` effort).
Whenever a needed model is not available as a native sub-agent type, launch it through `scode-harness-shellout`.

The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
any delegation restriction and are never routed through galaxy-brain: the resume check (step 7), cold reads of Blocked
questions and delivery reports (steps 10 and 11), the whole-stack spec-compliance review (step 11,
`.agents/spec-compliance-review.md`, on your own model), and the holistic user-facing text review (step 11,
`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity — skipped here
unless user-visible wording changes).

## PR discipline

- Build a linear stack using the `jjstack` skill, starting from the step-6 base (`main@origin`, or this plan's own open
  PRs on resume — never another plan's PRs; do not rebase onto `main@origin` mid-run or before delivery per
  `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmark `plan/host-takeover-mid-clear-hold/01-return-held-on-takeover` (`plan/<slug>/<nn>-<short-name>`).
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure a PR in place rather than stacking a corrective commit on top (including across resumed runs).
- Never edit `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits", `AGENTS.md`, "Changelog fragments", and
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
- Never edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"). Leave a brief factual pointer note in `website/docs-notes.d/` only if a
  subtle gotcha would otherwise be missed from the diff and `CONTRACT/`.

## Review gate

Before finishing any PR in the stack, delegate a review of its changes to a single fresh-context agent on **`opus`** at
**`high`** reasoning effort (no skill), launched natively if available or through `scode-harness-shellout` (never copy a
launch command into the plan or invent custom shell-out flags; follow `scode-harness-shellout`). Supply the full charter
below, the root of the executing checkout (filled in at run time), the commit range or bookmark to review,
`.agents/test-authoring.md` verbatim (since tests change), and a private findings file path inside your scratch
directory:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address all valid findings in the PR before moving on. Do **not** run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); the single whole-stack spec-compliance review runs at
step 11.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-host-takeover-mid-clear-hold-watchdog.json` in the parent directory of
  the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the `plan/<slug>` record
  directory, per `plans/.agents/outside-files.md`). Pass `--path` for: the executing checkout root (added at run time),
  the user's home directory, the system temporary directory, the directory holding the status file, the executing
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

## Decision logging

Log major design decisions in the plan's working log (`log.md` in `plan/host-takeover-mid-clear-hold`) as they happen,
tagged with `DECISION`, naming the alternatives considered and why the chosen path won.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not a direct question, not a harness
question tool prompt, not an optional offer, and not a menu of next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope (and within the complexity stop-gate), log
consequential choices as `DECISION`, and drop unnecessary planner-invented machinery whenever agreed behavior and
repository constraints still hold.

Every fork that only the maintainer can decide — triggering the complexity stop-gate above, a material scope expansion,
a weakened guarantee, an omitted required behavior without an agreed fallback, or an unlisted spec rule change requiring
the maintainer under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" — is a block per
`plans/.agents/executing.md`, "Executing one plan", step 10 (push consistent work if any, write and cold-read the
Blocked question, push records, run `queue block`, and close). Things the maintainer should know and possible follow-ups
go into the delivery report, not conversation.

## Done criterion

The goal is achieved when the single draft PR (`plan/host-takeover-mid-clear-hold/01-return-held-on-takeover`) exists on
GitHub, satisfies every acceptance criterion and any latest `## Decisions` entry, passes all required validation checks,
and has passed its `opus` (`high`) review gate — unless the maintainer's complexity stop-gate triggers, in which case
the run stops and blocks per `## Goal`, `### Complexity stop-gate (mandatory)` instead of forcing a complex patch.
Running step 11's whole-stack spec-compliance review and delivering the report are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", steps 11–12), not part of the goal itself.

## Spec compliance

### Planning routing commands

- **Planned paths (1 shard; 173.1 KB must-read specs, 0 legacy bytes):**
  `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/store/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/outbox.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/drafts.rs crates/gui/farhelm-gui/src/session.rs crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs`
- **Affected product parts (1 shard each):**
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part hosts-connection`

### Must honor

- `R-PKF9T` (`INTERNALS.md`): Keep the change strictly GUI-local reacting to `HostStateView::OwnedElsewhere`; add no
  multi-helm sharing state, wire fields, or supervisor coordination.
- `R-48XTJ` (`INTERNALS.md`): Handle all direct-agent harnesses uniformly with no per-harness branches.
- `R-ATSYP` (`CONTRACT/direct-agents.md`): Continue holding `/clear` prompts across ordinary disconnects and
  auto-sending them in order into the immediate successor conversation (`old + 1`), while returning them on takeover.
- `R-QHC43` (`CONTRACT/direct-agents.md`): Never retry `/clear` and preserve cut-off `/clear` note behavior and existing
  `/clear` preconditions.
- `R-BWGME` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Keep supervisor `/clear` semantics untouched.
- `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Keep parked-set protection active while returned
  prompts await placement (`place: None`) or are named/counted outside the editor.
- `R-F8PMQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep outboxes, prompt history, and co-located
  outbox host IDs scoped to the current UI session so every UI reset clears them.
- `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep Escape/`Ctrl+C` semantics accurate for
  returned vs. held prompts and inert surfaces.
- `R-08DR0`, `R-WHJ9X`, `R-58N4A` (`CONTRACT/session-view.md`): Keep the open surface inert behind the `OwnedElsewhere`
  unavailable card without calling `put_back` while inert, continue exposing returned prompts as `Delivery::NotSent` on
  the card, and never auto-send returned prompts on reconnect after taking the host back.
- `R-WP6AH` (`CONTRACT/attachments.md`): Preserve Quit, close, Restart-to-update, and Replace loss warnings for returned
  prompts until placed or retired.
- `R-RBT5F` (`CONTRACT/keyboard-focus.md`): Never overwrite or join a non-empty editor (text, chips, upload, or history
  walk); put returned prompts into `Up` history when occupied.
- `R-PFA82`, `R-XC6EG`, `R-KD04V` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`, `CONTRACT/helm-connection.md`):
  Ensure a fresh `ChannelEvent::Snapshot` / UI reset drops all prior outboxes and co-located host IDs.
- `R-NY4Y2` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): Refresh windows whenever `return_held_for_host` mutates an
  outbox.
- `R-SWKP0` (`crates/gui/farhelm-gui/src/store/INTERNALS.md`): Keep `HelmStore::apply` generic across collections.
- `R-JBJRM`, `R-T95MM`, `R-QPEP8`, `R-SKZ9H` (`CONTRACT/hosts-connection.md`,
  `crates/farhelm-helm/src/manager/CONTRACT.md`): Leave host ownership enforcement, Take over confirmation, and
  connection state machine unchanged.
- `R-C3KTG`, `R-07KG1`, `R-G645K`, `R-8MRC4`, `R-4K6V3`, `R-WKWRY` (`crates/INTERNALS.md`, `crates/gui/INTERNALS.md`):
  Keep GUI layering, no panicking `unwrap`/`expect` in production paths, no threads/sleeps/clocks/detached tasks, and
  clean clippy.

### Must change

Both edits are explicit steps in PR 1 (`plan/host-takeover-mid-clear-hold/01-return-held-on-takeover`), follow directly
from the maintainer's 2026-12-28 triage decision in `TRIAGE_OUTCOMES.md`
(`trailing-completed-replacement-clear-receive-held.md`), and require no separate maintainer approval:

1. **`R-A70GF`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` +
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`) — _follows directly from settled triage decision_
   - **Current summary excerpt:**
     `During a /clear, hold prompts for the next conversation only. Require exactly one advance in the same known run and explain a skipped conversation when giving them back. Send only when live and able to send to that conversation, otherwise give them back as detailed below.`
   - **Planned summary excerpt:**
     `During a /clear, hold prompts for the next conversation only. Require exactly one advance in the same known run and explain a skipped conversation when giving them back. Give them back as unsent if another Farhelm installation takes over the host. Send only when live and able to send to that conversation, otherwise give them back as detailed below.`
   - **Current detail excerpt:**
     `Send the held prompts to it in order once the surface is live and no longer inert, even during setup. Give them back instead if the run closes, the run or conversation changes again, or another clear is already waiting for a conversation or starts before they go out.`
   - **Planned detail excerpt:**
     `Send the held prompts to it in order once the surface is live and no longer inert, even during setup. Give them back instead if another Farhelm installation takes over the host (leaving ordinary network disconnects holding them), if the run closes, if the run or conversation changes again, or if another clear is already waiting for a conversation or starts before they go out.`
   - Add the new host-takeover regression test name(s) to `enforced_by:` and append a dated `HISTORY.md` entry citing
     `R-A70GF`.

2. **`R-H800G`** (`crates/gui/farhelm-gui/src/store/CONTRACT.md` +
   `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`) — _follows directly from settled triage decision_
   - **Summary:** unchanged
     (`The store holds what the helm pushed; views read it when they draw and never keep their own copy of shared state (exceptions in detail, including labels for the exit warning).`).
   - **Current detail:** enumerates `drafts::PromptDrafts` exceptions solely for the `R-WP6AH` loss check and exit
     warning labels.
   - **Planned detail addition (appended to the `drafts::PromptDrafts` paragraph):**
     `For returning /clear-held prompts when another Farhelm installation takes over a host (R-A70GF), drafts::PromptDrafts may also keep the host registry ID for each session key that owns an outbox, reading the live session row first and discarding it on a UI reset.`
   - Add the hidden-session / UI-reset cache test to `enforced_by:` and append a dated `HISTORY.md` entry citing
     `R-H800G`.

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No (`Outbox` and `PromptDrafts` live in UI-session memory only, `R-F8PMQ`).
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component compatibility: No.
  - Restart survival or running sessions after update: No (held prompts are already in-memory per UI session and lost on
    app close/UI reset, `R-A70GF`, `R-KD04V`).
  - Installer/updater layout, Mac bundle, or release site: No.
  - CLI surface agents are taught or terminal view: No.
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes** (prevents automatic, unasked
    prompt submission after host ownership transfers to another Farhelm installation and back) — opened
    `CONTRACT/hosts-connection.md` (`R-JBJRM`, `R-T95MM`, `R-QPEP8`), `CONTRACT/direct-agents.md` (`R-ATSYP`,
    `R-QHC43`), and `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-A70GF`). Strictly tightens safety under
    one-owning-helm takeover (`R-PKF9T`).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies. Holding prompts
  locally during `/clear` is existing specified behavior (`R-ATSYP`, `R-A70GF`); this plan reacts synchronously in
  memory to pushed `Collection::Hosts` `OwnedElsewhere` updates and introduces no new overlapping UI operation.

### Execution-time review rule

Run the execution-time spec-compliance review once for the whole stack at step 11 (`plans/.agents/executing.md`,
"Executing one plan", step 11), governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change
not listed under `### Must change` above that needs the maintainer under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
