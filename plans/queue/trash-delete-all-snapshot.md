# Bind Trash Delete all controls to their presented checkout batches

Execute triage outcome `trailing-trash-delete-all-rebuilds-checkout.md` per
`review_feedback_queue/.agents/execute-outcomes.md`: bind Trash's **Delete all** and per-host **Delete all on \<host\>**
buttons to the exact checkout batches presented on screen through `ActionFrame` / `ShownAction`, and refuse a press if
the live eligible set, host incarnation, host name, or totals changed (or a host listing became unsettled) before the
press.

## Checkout

This goal runs in the checkout the executing session starts in, which must be a checkout of `scode/farhelm`. The
checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts as
well as a `.git` directory); never fall back to an enclosing checkout if the nearest one fails.

Your first action is to verify that at least one remote of that nearest checkout points to `scode/farhelm`, comparing
host, owner, and repository name (SSH and HTTPS URLs match, with or without `.git`). If not, stop before the resume
protocol, write nothing (including the working log), and report that this goal must start from a checkout of
`scode/farhelm`.

Every project path in this file is relative to the executing checkout's root.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/trash-delete-all-snapshot` (`plans/.agents/outside-files.md`, "Files outside the
repository"): `log.md` in the directory that command prints is the working log, and `notes/` beside it holds artifacts
for later claimers. Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path.

If `log.md` already exists or open `plan/trash-delete-all-snapshot/*` PRs exist on GitHub, read the entire log, the open
PRs, and any `## Decisions` section on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative
for what was pushed), and resume from where the earlier run left off per `plans/.agents/executing.md`, "Executing one
plan", step 7. If neither `log.md` nor open plan PRs exist, this is a fresh start. Push records before every
GitHub-mutating step per `plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`,
"Executing one plan", step 9.

## Execution mode

This plan runs in explicit **no-workhorse mode** (settled by the maintainer on 2026-12-29):

- Do not delegate any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit `no-workhorse` choice is the maintainer's instruction to stop it
  immediately before continuing.
- Sub-agents at your own model and effort are allowed and worth considering when independent work can finish sooner
  without costing quality, at your judgment. Concurrent writers that might conflict may use separate Git worktrees or jj
  workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with
  explicit model and effort where supported, and use `scode-harness-shellout` when a required model is not available
  natively.
- Exempt reviews and required sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded in
  the Review gate section; scope reassessment runs at your own model and effort; and every sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of a Blocked question or report, the
  whole-stack spec-compliance review at step 11, and — if any user-visible in-app wording changes — the holistic
  user-facing text review) is exempt from any delegation ban and never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` watchdog immediately after the resume protocol and before any delegation, and keep it
running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-trash-delete-all-snapshot-watchdog.json` in the parent directory of
  the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the outermost
  `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take its parent
  directory) — never inside the `plan/trash-delete-all-snapshot` record directory (`plans/.agents/outside-files.md`,
  "Files outside the repository").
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
  Stop owned monitors when the plan closes (`plans/.agents/executing.md`, step 12).

## Goal, requirement sources, and acceptance criteria

### Source 1: Maintainer request and settled decisions

From `TRIAGE_OUTCOMES.md`, section `trailing-trash-delete-all-rebuilds-checkout.md`:

- **Outcome:** `fix code`
- **Decision:** Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-DT3YT and R-2TZ5M state the required behavior directly with no `open-question:`, HEAD contradicts them, and
  the fix follows the sibling `ShownAction` pattern in the same file.
- **Completion criteria (verbatim):** Bind Delete all and Delete all on `<host>` to the presented batches (hosts,
  incarnations, and eligible checkout IDs) via `ShownAction`, refuse the press if the live eligible set or host
  incarnation changed (or is unsettled) while preserving `R-ADFJ2` exclusion of ongoing removals, and add tests covering
  a listing refresh substituting checkouts with identical totals before the press. If this takes more than about 100
  lines of diff (code, tests, and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog
  fragment), block and bring the item back to the user.

Planning-page decisions settled on 2026-12-29:

- Execution mode is explicit `no-workhorse`.
- Per-PR review gate is a single fresh-context agent with the general charter on `opus` at `high` effort.
- Release note is `No release note needed.` (recorded in `## Release note` below).

### Source 2: Binding repository constraints

- Triage outcome execution and single-PR bookkeeping rules: `review_feedback_queue/.agents/execute-outcomes.md`.
- Plan execution, no mid-run rebase, push fencing, and step 11 whole-stack reviews: `plans/.agents/executing.md` and
  `plans/AGENTS.md`.
- Module and product rules in `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-DT3YT`, `R-2TZ5M`, `R-TS3VJ`,
  `R-CYFE7`, `R-45WFZ`), `CONTRACT/checkouts-trash.md` (`R-ADFJ2`, `R-3Q9K1`, `R-SD38R`, `R-D9SQ8`, `R-1BFZ9`,
  `R-DNR1S`), `CONTRACT/destructive-consent.md` (`R-MSEN9`, `R-2SRFP`, `R-HXPNJ`),
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-61PDF`, `R-3N7MJ`, `R-ERKQK`),
  `crates/gui/farhelm-gui/INTERNALS.md` (`R-SAMRN`, `R-RQX27`), and `crates/INTERNALS.md` (`R-WKWRY`).
- Regular code PRs never edit `plans/` (`plans/AGENTS.md`, "Editing rules") and never edit user-facing docs under
  `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Test rules and validation: `AGENTS.md`, "Tests and validation", `.agents/test-authoring.md`, `.agents/validation.md`,
  and `.agents/test-evidence.md`.

### Acceptance criteria

1. **~100-line diff size gate:** Total diff across code, tests, and docs — not counting `TRIAGE_OUTCOMES.md`,
   `TRIAGE_OUTCOMES_ARCHIVE.md`, the `review_feedback_queue/` file removal and index update, or the
   `releasing/changelog.d/` fragment — stays at or under about 100 lines. If it will exceed that gate, stop and block
   per `plans/.agents/executing.md`, "Executing one plan", step 10 so the item returns to the maintainer.
2. Both **Delete all** (`trash-delete-all`) and per-host **Delete all on \<host\>** (`trash-host-delete-<id>`) capture
   their presented `Option<Vec<Batch>>` through `ActionFrame::capture` -> `ShownAction` in
   `crates/gui/farhelm-gui/src/trash/dialog.rs`, keyed by domain IDs
   `(ElementId::from("trash-delete-all"), "trash-bulk")` and
   `(ElementId::from(format!("trash-host-delete-{id}")), "trash-bulk")` (`R-SAMRN`).
3. On press (click or keyboard activation):
   - If `batches.shown_before_press(cx)` returns `None` or captured `None` (not presented before the press, held press
     across a batch change, or no eligible batches), do nothing.
   - Recheck live `snapshot(cx)` through a shared `live_batches` helper: if `!snapshot.hosts_known`,
     `snapshot.delete_in_flight`, live batches are `None` (unsettled/pending listing, unreachable/busy host, above
     `MAX_SELECTION`, or nothing eligible), or live batches differ from the presented batches under **full `Batch`
     equality** (`live.as_slice() == shown` — comparing `target` [host, incarnation, eligible checkout/issue IDs],
     `name`, and `totals` [count, unchecked, bytes, partial]), refuse the press and open no question.
   - When live state still matches, open the confirmation using the presented `shown` snapshot (`confirmation(shown)`),
     preserving `R-2TZ5M` and `R-ADFJ2` exclusion of ongoing removals.
4. Keep the 700 ms row-move settle pause (`self.settled`) scoped to entry Deletes (`Allowed.entries`) per `R-3N7MJ`; "or
   is unsettled" in the completion criteria means unsettled host listings (`host.pending` / `!snapshot.all_ready()`),
   which already make `HostSnapshot::batch()` / `Snapshot::global_batches()` return `None`.
5. Gate `TrashDialog::ask` with `#[cfg(test)]` (so `crates/gui/farhelm-gui/src/goldens/other_dialogs.rs` continues
   compiling untouched while non-test builds have no dead code under `R-WKWRY` and no production bypass of
   `ShownAction`), and remove or inline `Allowed::bulk` so `host.batch()` is computed once per host render and no dead
   code remains.
6. Regression tests in `crates/gui/farhelm-gui/src/trash/dialog/tests.rs` cover:
   - Removing the `if control == "trash-entry-delete-1-a"` guard in
     `a_focused_button_keeps_focus_through_its_hosts_recheck` so `trash-host-delete-1` also verifies an unpresented
     Enter after a recheck is ignored.
   - Both `trash-delete-all` and `trash-host-delete-1` across both defense layers: (a) unpresented redraw / held-press
     substitution where a refresh replaces a checkout with another of identical host, count, and size (4096 B) refuses
     to open a confirmation until presented, after which a fresh press opens confirmation freezing the new ID; and (b)
     pre-redraw live-recheck refusal (`ask_presented`, e.g., via `test_support::click_before_redraw`) after an
     equal-totals substitution, an unsettled refresh (`pending = true`), or a host reconnect changing `incarnation`
     (plus, if comfortably inside the ~100-line cap, a same-ID transition between verified checkout and unchecked
     diagnostic issue).
7. Single-PR bookkeeping per `review_feedback_queue/.agents/execute-outcomes.md`: delete
   `review_feedback_queue/trailing-trash-delete-all-rebuilds-checkout.md`, remove its entry from
   `review_feedback_queue/INDEX.md`, move the `trailing-trash-delete-all-rebuilds-checkout.md` entry with its final
   `Execution:` field (change ID, bookmark, and PR URL) from `TRIAGE_OUTCOMES.md` to the end of
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a `kind: fixed` changelog fragment under `releasing/changelog.d/`.

## Implementation outline (planner-proposed choices)

### Existing mechanisms reused

- `crates/gui/farhelm-gui/src/trash/listing.rs` (unchanged): `Target` and `Batch` already derive
  `Clone, Debug, PartialEq`; `HostSnapshot::batch()` already checks `connected && !pending && !busy`, excludes
  `checkout.removing` (`R-ADFJ2`), and deduplicates IDs; `Snapshot::global_batches()` already enforces `all_ready()` and
  `MAX_SELECTION`.
- `crates/gui/farhelm-gui/src/prompt.rs` (unchanged): `ActionFrame::capture` and `ShownAction::shown_before_press(cx)`
  handle frame-presentation and held-mouse-press gating (matching `settings/configured.rs` and sibling `entry()` in
  `trash/dialog.rs`).

### Planned edits

- **`crates/gui/farhelm-gui/src/trash/dialog.rs`:**
  - Extract a private `live_batches(&self, host: Option<i64>, cx: &App) -> Option<Vec<Batch>>` helper checking
    `snapshot.hosts_known && !snapshot.delete_in_flight`, returning `snapshot.global_batches()` for `None` or the host's
    `batch().map(|b| vec![b])` for `Some(id)`.
  - Mark `TrashDialog::ask` as `#[cfg(test)] pub(crate) fn ask(...) -> bool`, delegating through `self.live_batches` and
    updating its doc comment to note it is the screenshot-golden helper (`R-WKWRY`, `R-RQX27`).
  - Add private
    `fn ask_presented(&mut self, host: Option<i64>, shown: &[Batch], window: &mut Window, cx: &mut Context<Self>)`
    returning `()` (matching sibling `ask_entry`): fetch
    `let Some(live) = self.live_batches(host, cx) else { return; };`, return early if `live.as_slice() != shown`, and
    otherwise call `self.ask_selection(host, confirmation(shown), window, cx)`. Full `Batch` equality matches
    `ActionFrame::capture`'s `PartialEq` check and prevents an ID shifting between verified checkout and unchecked
    diagnostic issue (or changing totals or host name) from opening stale confirmation wording.
  - Update `Handles::ask` to accept `(host: Option<i64>, batches: ShownAction<Option<Vec<Batch>>>)`, check
    `if let Some(Some(shown)) = batches.shown_before_press(cx)`, and call
    `dialog.ask_presented(host, shown, window, cx)`. Update its doc comment to point to `ask_presented` and
    `ShownAction`.
  - In `TrashDialog::render` for `trash-delete-all`: compute
    `let global_batches = asks.then(|| snapshot.global_batches()).flatten();`, capture via
    `window.use_keyed_state((ElementId::from("trash-delete-all"), "trash-bulk"), cx, |_, _| ActionFrame::default())` ->
    `frame.capture(global_batches, (), window)` (note that vendored GPUI implements `From<(ElementId, T)>`, not
    `From<(&str, &str)>`), keep `.busy(global_batches_is_none)` derived from the single computation, and pass the
    captured `ShownAction` to `handles.ask(None, ...)`.
  - In `host_section` for `trash-host-delete-{id}`: compute `host_batches` once (removing `Allowed::bulk`, or changing
    it to return `Option<Vec<Batch>>` / `Option<Batch>` so `host.batch()` is never run twice per host render), pass
    `host_batches.is_some()` to `drawing.offered(...)`, capture via
    `window.use_keyed_state((ElementId::from(format!("trash-host-delete-{id}")), "trash-bulk"), cx, |_, _| ActionFrame::default())`,
    and pass the captured `ShownAction` to `drawing.handles.ask(Some(id), ...)`.
- **`crates/gui/farhelm-gui/src/trash/dialog/tests.rs`:**
  - Remove the `if control == "trash-entry-delete-1-a"` guard in
    `a_focused_button_keeps_focus_through_its_hosts_recheck` and update its doc comment to drop the entry-Delete-only
    caveat.
  - Add concise regression test(s) covering the scenarios in Acceptance criterion 6 while keeping total non-bookkeeping
    diff comfortably under ~100 lines.
- **No spec edits:** Outcome is `fix code`; omit optional `enforced_by` edits on `R-DT3YT` / `R-2TZ5M` by default so the
  diff stays purely `fix code` and well within the ~100-line gate.

### PR slicing and validation

- **Single PR:** `plan/trash-delete-all-snapshot/01-bind-bulk-trash-batches`
  (`fix: bind Trash Delete all to presented checkout batches`), per `review_feedback_queue/.agents/execute-outcomes.md`.
- **Validation** (following `AGENTS.md`, "Tests and validation", `.agents/validation.md`, `.agents/test-evidence.md`,
  and `.agents/test-authoring.md`):
  - `python3 scripts/record-test-run.py ... -- cargo nextest run -p farhelm-gui --lib -E 'test(/^trash::/)'`
  - `cargo clippy -p farhelm-gui --all-targets -- -D warnings` (checks both non-test and test targets for dead code)
  - `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
  - `python3 releasing/check-changelog.py format`
  - `dprint check` on touched Markdown files; `cargo fmt --check`
  - Verify non-bookkeeping diff size is at or under ~100 lines.
  - No user-visible in-app wording changes are planned, so Step 11 user-facing text review does not apply unless
    execution changes user-visible wording.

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A new parser, registry, recovery protocol,
or compatibility layer, or a new mechanism overlapping an existing one, signals such a departure. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. Apply the Unattended fallback boundary for anything outside agreed scope. Keep any same-model sub-agents
to bounded units within the outline; unapproved new mechanisms are outside their task and are reported back honestly
rather than invented to satisfy completion.

## PR discipline

- Build one draft PR using the `jjstack` skill on the base set up in `plans/.agents/executing.md`, "Executing one plan",
  step 6 (`main@origin`, or this plan's own open PR when resuming — never another plan's PRs). Stay on that step-6 base
  without rebasing onto `main@origin` mid-run or before delivery.
- Use bookmark `plan/trash-delete-all-snapshot/01-bind-bulk-trash-batches`. Keep PRs as drafts; never mark ready, enable
  auto-merge, or merge.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your
  claim id via `queue status`, push `plan/trash-delete-all-snapshot` and `executor` records first, push the bookmark,
  then log pushed commits).
- If the PR needs correction, restructure it in place rather than stacking a fixup PR on top (including across resumed
  runs).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", and
  `review_feedback_queue/.agents/execute-outcomes.md` (record change ID and bookmark in the archived outcome before
  creating the PR, then add the PR URL to the same change and update the PR).
- Never edit `plans/`, and never edit user-facing docs under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Per-PR review gate

Before finishing the PR, run an independent review with **a single fresh-context agent with the general charter below on
`opus` at `high` effort** (explicit demand — do not substitute another model or effort). Launch natively when `opus` at
`high` effort is available as a native sub-agent, or via `scode-harness-shellout` otherwise.

Supply the reviewer with:

- The full charter below,
- The executing checkout's root (resolved at run time),
- The commit range or bookmark to review,
- The full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests and validation"), and
- A private findings file path in your scratch directory.

**Review charter:** Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. Check test changes against the
supplied `.agents/test-authoring.md` rules. Report findings to the named file, most severe first, with the file, the
quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address every finding before marking the PR finished. Do not run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); the whole-stack spec-compliance review runs once at step
11.

## Decision logging

Record consequential design and implementation decisions in `log.md` as they happen with a scannable `DECISION` label
and the alternatives considered.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery if the agreed behavior and repository constraints
still hold. Fold small, obvious, unambiguous cleanups into the PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not
the report").

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question tool, no approval prompt, and no optional offers. Every fork is
either decided within scope and logged as `DECISION`, or blocked per `plans/.agents/executing.md`, "Executing one plan",
step 10 (push consistent work, write a self-contained Blocked question per `plans/.agents/maintainer-writing.md`,
cold-read it with a sub-agent, push records, run `queue block`, and close without notifying). A material scope
expansion, weakened guarantee, omitted required behavior, unapproved rule change needing the maintainer, or exceeding
the ~100-line diff gate is a block. Things the maintainer should know and genuine follow-ups go into the delivery
report.

## Done criterion

The goal is achieved when the draft PR exists on `plan/trash-delete-all-snapshot/01-bind-bulk-trash-batches`, passes its
validation checks and `opus` `high` review gate, stays within the ~100-line diff gate, and satisfies the latest
`## Decisions` entry (if any). Running step 11 whole-stack reviews, writing and cold-reading the delivery report,
delivering, and closing are the executor's closing steps per `plans/.agents/executing.md`, "Executing one plan", steps
11–12.

## Spec compliance

### Must honor

- `R-DT3YT` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Both **Delete all** and **Delete all on \<host\>** carry
  their presented `Option<Vec<Batch>>` snapshot via `ActionFrame` / `ShownAction::shown_before_press` so unpresented
  redraws and held clicks across a refresh cannot open a confirmation for substituted checkouts.
- `R-2TZ5M` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Recheck live `snapshot(cx)` at press time
  (`live.as_slice() == shown`) to refuse missing, unavailable, unsettled, busy, reconnected, or changed
  targets/totals/names, and open the confirmation from the presented `shown` snapshot (`confirmation(shown)`).
- `R-TS3VJ` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Admit bulk opener snapshots only after frame presentation
  (`prompt::when_shown` via `ActionFrame::capture`), replacing superseded handlers on redraw.
- `R-CYFE7` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Freeze the presented `Batch` targets, consequences, and
  confirmation text inside the opened inline prompt.
- `R-45WFZ` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Keep prompt answer presentation and held-click gating
  intact on the opened inline confirmation.
- `R-G9KB0` & `R-XRNS6` (`CONTRACT/helm-connection.md`): Act only on the frame shown; ignore unpresented frames and
  background-refresh substitutions while allowing presses across unchanged redraws.
- `R-MSEN9`, `R-2SRFP`, `R-HXPNJ` (`CONTRACT/destructive-consent.md`): Permanent trash deletion consent covers only the
  exact hosts and checkouts presented on screen, requires currency for what the confirmation shows, and is never skipped
  even when Skip session confirmations is enabled.
- `R-ADFJ2` (`CONTRACT/checkouts-trash.md`): Ask once in place naming hosts, count, size, and lost-work warning; exclude
  checkouts already marked `removing`; skip unreachable hosts on global delete and wait for every reachable host to
  settle; keep unavailable when nothing eligible remains.
- `R-61PDF` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): Global cleanup requires settled listings from every
  reachable host and refuses hosts above `MAX_SELECTION` (10,000 IDs).
- `R-3N7MJ` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): Keep the 700 ms row-move settle pause
  (`self.settled`) scoped to entry Deletes, not bulk confirmation openers.
- `R-3Q9K1`, `R-HVZFM`, `R-ERKQK`, `R-HYK37`, `R-D4W55`, `R-1BFZ9`, `R-RDTK2`, `R-DNR1S` (`CONTRACT/checkouts-trash.md`,
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`):
  Preserve single-entry Delete/Retry guards, dialog close and frozen per-host batch dispatch on confirmation, host
  incarnation/op-key rechecks, single-delete-in-flight serialization, non-deletable unreachable hosts, and Close/Escape
  availability.
- `R-SD38R`, `R-DK175`, `R-1AA63`, `R-YNKQ8`, `R-KR9GC`, `R-A06TZ`, `R-D9SQ8` (`CONTRACT/checkouts-trash.md`,
  `CONTRACT/keyboard-focus.md`): Preserve inline confirmation placement, prior-focus return, Tab order, archive-list
  fallback stop, `.busy` focus retention on `trash-delete-all`, and `drawing.offered` on `trash-host-delete-{id}`.
- `R-665XY`, `R-XY93X` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Keep danger tiers on bulk buttons and keep
  unavailable buttons busy/disabled so held presses end on unavailable frames.
- `R-SAMRN` (`crates/gui/farhelm-gui/INTERNALS.md`): Key `ActionFrame` state by domain IDs (`trash-delete-all` and host
  registry `id`), never list indices.
- `R-WKWRY` (`crates/INTERNALS.md`) & `R-RQX27` (`crates/gui/farhelm-gui/INTERNALS.md`): Gate golden-only
  `TrashDialog::ask` behind `#[cfg(test)]` and leave no dead `Allowed::bulk` so
  `cargo clippy --all-targets -- -D warnings` stays green without adding test branches to production paths.

### Must change

None (`Outcome: fix code`; existing rules already state the required behavior directly).

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:** `R-3BX7G` (supervisor wire): No. `R-6D400` (terminal/agent host wire): No. `R-RDJKN`
  (release site/web): No. `R-ZM4W8` (persisted state): No (`ActionFrame` is transient per-window state). `R-QMPWJ`
  (running sessions): No. `R-C5698` (installer/updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Wire/protocol/persisted format/default/snapshot fixture: No (`goldens/other_dialogs.rs` continues calling
     `#[cfg(test)] pub(crate) fn ask` with unchanged visual output).
  2. Survives restart / running session after update: No.
  3. Installer/updater/Mac bundle/release site: No.
  4. CLI surface agents are taught / terminal view: No.
  5. Outbound connection / credential flow / trust decision / destructive action: **Yes — destructive-action
     confirmation gating.** Opened `CONTRACT/checkouts-trash.md`, `CONTRACT/destructive-consent.md`,
     `CONTRACT/helm-connection.md`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`,
     `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, and `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`.
  6. Per-harness or per-provider branch outside `AGENTS.md` maps: No.
- **Short UI operations:** Opening the inline bulk Trash confirmation is synchronous inside the modal dialog; confirming
  bulk delete remains serialized by `snapshot.delete_in_flight` and per-host operation keys (`R-1BFZ9`, `R-D4W55`).

### Execution-time review

Before delivery, run the whole-stack spec-compliance review once per `plans/.agents/executing.md`, "Executing one plan",
step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up fixes. Any rule change
not listed under Must change above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block at step 10. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.

## Decisions

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim 19185f).
>
> In Trash, Delete all covers all reachable hosts and Delete all on a host covers that host alone. Suppose you see
> checkout A and a refresh swaps in B of the same size just before your click. Either button could ask about B under the
> same totals. The first click opens the question. Confirming it permanently deletes B's folder, including any work you
> haven't saved elsewhere. The draft ignores the first click if the listing changed. You must see the updated selection
> and press again.
>
> May this fix use up to 160 changed lines instead of about 100 for code and tests, and may we accept a clean lint
> result for the changed code with existing warnings reported separately? I recommend both exceptions for this plan
> only.
>
> The current diff is 104 lines excluding bookkeeping. It tests a swap with identical totals before redraw and before
> presentation. The reviewer also wants tests that release a held click after the new listing appears, press during a
> pending read and press after a host reconnect. A held click is particularly important because the new listing may
> already be visible when the mouse button goes up. The extra room would let us exercise those cases directly. Keeping
> the original limit would mean leaving some transitions without direct coverage or deferring this fix.
>
> The required Clippy command treats every warning as an error. It stops before checking Trash because an unchanged
> protocol message has a large enum variant. Allowing only verified existing warnings would let us check the GUI without
> changing unrelated code. Keeping the full lint requirement means waiting for a separate cleanup before delivering this
> fix.

The maintainer's answer:

Answered by the landing monitor on the maintainer's behalf, under the standing delegation for blocked plans. This was
not put to the product council, because neither question changes what the user gets: a **Delete all** press still acts
only on the checkouts that were on screen, and otherwise does nothing until the user sees the new list and presses
again.

**Size: yes, up to about 160 changed lines** for code, tests and docs, counted the way the plan already counts them. Use
the extra room for the missing tests: a click held while the list changes and released once the new list is on screen, a
press while a host's list is still being read, and a press after a host reconnected. Cover both **Delete all** and
**Delete all on \<host\>** where one test can do so without much repetition. The room is for tests. If the fix itself
needs a new mechanism, or the total goes well past 160 lines, block again. The tradeoff is a somewhat larger change to
review in return for direct tests of a permanent deletion.

**Lint: yes, accept the existing warnings.** Run Clippy on the desktop app with warnings as errors, allowing only
`large_enum_variant` and `cloned_ref_to_slice_refs`, which already fail in code this plan does not touch. Landings
already check main this way. Any other warning, or one of these two in a line this plan changes, still has to be fixed.
Do not change the protocol message or other unrelated code to satisfy the lint. Name the allowed warnings in the report.

Both answers apply to this plan only. In the report, under "things you should know" or "open questions and possible
follow-ups", describe the original block and these choices, so the maintainer can revisit them.
