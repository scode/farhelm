# Require a fresh dictation press on Mac activation

## Request and settled scope

- **Require a fresh modifier press for dictation when returning to Farhelm on a Mac.** Switching windows with Command
  down must neither open the microphone nor send an unfinished hands-free recording (R-6VHWT, R-QSGV2). Read the live
  macOS modifiers on activation. Require release and a new press for any already held, and accept the first deliberate
  press when none were held. Cover both returns with and without hands-free recording in automated tests. From plan
  `keyboards-type-their-letters`.

The maintainer adopted Q2 in `product-council/decisions/2026-12-26-keyboards-type-their-letters-review.md`. Limit this
plan to the entry above.

## Proposed implementation and acceptance

On Mac, returning with Left Command held must never open the microphone or stop and submit an unfinished hands-free
recording. Treat this as a defensive fix. A particular app-switcher event sequence hasn't been established. A release in
another app must not swallow the first intentional press back in Farhelm.

1. Extend the activation observer in `crates/gui/farhelm-gui/src/focus.rs` and voice key handling in `actions.rs`.
   Verify GPUI has refreshed the window's logical modifiers from macOS before sampling them. Seed the owning window's
   `voice/mod.rs` ModifierTracker with whether any are down and no candidate or pending lone action. Apply the same
   baseline on initial active attachment once the pane owns the window. Preserve the all-up guard across key-capture
   resets while active. Keep blur cleanup, inactive-window guards, and hands-free audio intact. Don't dispatch a
   synthetic shortcut. Keep GPUI's focus reset and ordinary native side-sensitive deduplication. No vendor patch or new
   event source expected.
2. Keep the tracker disarmed across duplicate reports (including richer side bits), overlapping modifiers and releases
   until all are up. A clean subsequent press still uses the physical side. Leave Settings capture, shortcuts, Linux
   input, recording limits and delivery policy unchanged.
3. Extend `voice/tests.rs` and the existing `session_pane/tests.rs` voice harness. Cross held versus released on arrival
   with idle versus hands-free. Exercise the activation observer with injected platform flags (GPUI's test window
   otherwise reports none), duplicate event or none, release and first genuine gesture. Check recorder opens and sends,
   including zero on activation and inherited release, audio retained, and exactly one normal response to the fresh
   gesture. Cover wrong side, overlap and release while away. Run focused automated checks including applicable Mac
   coverage. No manual Mac test. Update both rules below in the same PR.

## Running the goal

First verify the nearest Git worktree or jj workspace containing the session (a .git file counts) has a remote for
`scode/farhelm` on GitHub. On mismatch stop before resume, write nothing, and report that the goal needs a Farhelm
checkout. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claim resolve record
`plan/mac-dictation-activation-modifiers` with `cargo xtask records path plan/mac-dictation-activation-modifiers` per
`plans/.agents/outside-files.md`, "Files outside the repository". Invoke `agent-resumeable` on the resolved absolute
path of its `log.md`. An absent prior log means a fresh start. Otherwise read it all and resume, reconciling the current
goal and Decisions, working copy and actual open PRs per steps 5–7. GitHub settles what was pushed. Keep handoff
material in the record's notes and follow "When records are pushed".

No-workhorse mode is required. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Send no implementation work to weaker models or lower effort. Consider bounded same-model,
same-effort parallel work when it saves time without costing quality, in separate checkouts or jj workspaces. Integrate
it yourself. Use native agents where available and `scode-harness-shellout` otherwise. The independent reviews below and
all checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt and retain their prescribed routing,
including resume verification, cold reads of blocks and reports, spec review and applicable wording review.

### Resource watchdog

Immediately after resume setup and before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with `realpath`. Use `farhelm-plan-mac-dictation-activation-modifiers-watchdog.json` in the parent directory of
the executing checkout, outside the record. Reconcile prior monitors from the log and heartbeat. Stop an earlier live
sampler for this plan by its handles or verified status PID before starting your own. Log handles, paths, delivery and
state at every handoff. Ignore other runs' callbacks. Without Deno pause launches until it is available.

Use `sample --status <file>` every 60 seconds with one `--path` each for checkout, home, system temporary directory,
status directory and session scratch. Restart with any worktree or build on another filesystem added. Use default alerts
(disk below 5 GiB or a quarter on volumes under 20 GiB, or below both 10% and 20 GiB, memory including cgroups below
both 10% and 4 GiB). Expect the initial shortage, each further quarter lost and recovery.

In each session verify delivery first on disposable scratch statuses with `--interval 5`. Require ALERT from
`--synthetic-alert`, exit on killing a test sampler by its status PID, and STALE within two intervals of a missed sample
with `--stall-after 2` and observer armed first. Stop test runs. In Claude Code run `observe --status <file>` then
sample under separate maximum-duration Monitors. Act on every line. On expiry rearm both observer first and check. Exit
is failure. In interactive Codex use skillette's `skillette-codex-wake-on-exit` for two runs, observer first with
`--exit-on-event`, then sampler. Acknowledge exit 10 at turn end and rearm the observer. On STALE stop the hung sampler
by handle, attend to its stdout log alerts and restart it. Check after arming. In exec, with no mechanism or failed
verification, log why and sample in the background with mandatory checks. Never poll.

Run `check --status <file>` after startup or recovery, before every workload and at returns, PR boundaries and handoffs.
ALERT, WORSE, stale heartbeat, exit, ERROR or failed check pauses launches until healthy. Free owned gated worktrees and
caches or wait for or stop the responsible delegate. Stop a hung sampler before replacing it. Log an unresolved shortage
or repeated startup or source failure as a blocker and retry no sooner than the next natural boundary. Check on
RECOVERED or FRESH. Stop owned monitors at step 12 using TaskStop, wake-on-exit stop or the owned fallback PID.

### Scope and review

Use `jjstack` for a linear stack of small draft PRs. Expect one coherent PR with tests. Use
`plan/mac-dictation-activation-modifiers/<nn>-<short-name>` from step 6's `main@origin` or this plan's own resumed stack
only. Stay on that base through delivery. Restructure corrections into their owning PRs including earlier runs. Verify
the claim and push records before each bookmark per step 9. Never mark ready or merge. Only queue commands move state.
Never edit `plans/`, `website/src/content/docs/` or `scripts/docs-shots/`. Remove the named TODO in the last code PR.
Remove or narrow any covered `review_feedback_queue/` item in the fixing PR.

Apply `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Code rules" and "Tests and validation", including the
documentation pass and test evidence requirements. Follow step 8 for worker settings and release notes. Route actual
paths with `scripts/spec-for` before editing. Keep rule summaries conservative, check history, update enforcement
references, and check manifests and mapped pages without editing docs prose.

Before finishing each PR launch one independent fresh-context **opus high** reviewer. Supply this goal, runtime checkout
root, exact range or bookmark, named private findings file, and `.agents/test-authoring.md` verbatim for test changes.
Review correctness against acceptance criteria, bugs, missed cases and invariants, design fit and simpler alternatives,
and language idioms. Report most severe first with file, quoted code, fault and smallest fix. Edit nothing else and
touch no VCS state. Resolve findings before proceeding.

Before substantial departures or another round of repeated repairs, get a fresh review at your model and effort. Reuse a
suitable independent checkpoint. Supply the original request, decisions, outline, diff, proposed departure, why needed,
simpler option ruled out and private findings file.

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

Keep delegates within the outline. Have them report unsupported dependencies, checks and unfinished work at handoff.
Drop needless machinery. Log consequential choices and alternatives as DECISION as they arise. Never ask or offer
anything in conversation. Decide routine forks and log them. Put things to know and possible follow-ups in the report.
Without a settled fallback for expanded scope, weakened guarantees, omitted requirements or missing authorization,
continue independent work and block dependent work per step 10. A review or log cannot grant approval. Remove excluded
work and gates if scope is reduced.

Done when all acceptance criteria and the latest `## Decisions` are satisfied and all draft PRs exist and have passed
review. Decisions override this body. Report delivery and close follow separately.

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for one whole-stack spec review and applicable final
text review. Apply `.agents/spec-compliance-review.md`, "Repeating a review". Verified local wording and spec
corrections do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 on an unlisted
rule change needing maintainer approval unless Decisions cover it.

### Must honor

- R-AM5N4 preserves the selected side and Settings capture.
- R-2P4J5, R-3J7J9 and R-EF4P7 preserve recording limits, interruptions, retention and explicit controls.
- R-Y35VV and R-TJPYT preserve keyboard priority and held-key guards. Do not consume unrelated typing.

- R-06NS4 and R-569FE require deliberate local input to start capture or submit speech.
- R-MC1DX, R-D30DP and R-27FD6 keep the audio limit and terminal and chat delivery guards.
- R-22S1P and R-37E83 preserve recorder deadlines and ownership of undelivered speech.
- R-8E0C9 and R-P7CB7 exclude switching windows and lone modifiers from moving on.
- R-REG31, R-R3P45, R-54985, R-ZTWH0, R-08A13, R-KMZ31 and R-9ZHBH retain Escape, capture, reset and interceptor
  precedence.
- R-X3YRT, R-B6QNX, R-WDPFA and R-DYCFS preserve key ordering and repeat guards.
- R-0Y33Y, R-11XY6, R-8XZ82 and R-46MDH count genuine interactions only.
- R-VZAZZ, R-1CA9Z and R-F8C4B keep Linux behavior and existing GUI ownership.
- R-T2TN6, R-9CBSD and R-RQX27 exercise the production path in process.
- R-SMCM7, R-F64VS and R-4DGJ9 preserve confirmed decisions.

- R-X7RG1 — Preserve ordinary typing, Escape precedence and after-close protection.
- R-KD04V, R-TQH4R, R-J76YW — Preserve reset semantics without carrying a pending gesture through a reset.
- R-G645K, R-Q02ZC — Use existing GUI owners and safe platform callbacks. Sample initial state after registration and
  window construction.
- R-T7BJX, R-HSMRA — Exercise the production observer in-process with injected flags and the shared deterministic
  harness.

### Must change

Both additions follow directly from adopted Q2. Append to each summary and corresponding detail, keeping the other cases
and adding test references. Record adoption of Q2 in `spec-lore/HISTORY.md` against both IDs per R-SMCM7, including
deliberate pre-holds and the dependency on timely macOS flags.

- R-6VHWT in `CONTRACT/voice-dictation.md`. Current “Ignore repeats.” Detail “Start opening the microphone on the
  press.” Add “On Mac activation, a modifier macOS reports already down cannot start or finish dictation as a lone
  shortcut. Release all modifiers and press anew. With none held the first deliberate press works immediately.” In
  detail replace “Release sooner to keep recording hands-free until the next press or a click on Send.” with “Release
  sooner to keep recording hands-free until the next shortcut gesture or a click on Send. For a lone modifier, wait for
  its release before sending, so a chord leaves the recording running.” This preserves the existing release rule. Note
  in detail that this relies on macOS reporting current flags at activation.
- R-QSGV2 in `crates/gui/farhelm-gui/src/voice/CONTRACT.md`. Current “Track the configured physical side through
  release.” Add to the summary “On Mac activation clear pending lone presses and wait for all live macOS modifier flags
  to be up.” In detail add “On Mac activation start from the live logical modifiers with no lone press pending. Until
  all are up, even a repeated report carrying physical side information cannot begin a gesture.” Preserve side tracking
  for fresh presses.

### Concerns

R-ZM4W8 and R-QMPWJ are no. Only transient gesture state changes. No persisted preferences, audio survival, older data,
defaults, fixture formats or running session requirements change. Check focus and voice contracts against terminal and
chat callers. No new public integration or trust boundary. The existing local user's gesture remains required.

R-3BX7G and R-6D400 are no. Supervisor and long-lived host wire formats and handovers stay unchanged. R-RDJKN and
R-C5698 are no. No site, installer, updater, or Mac bundle changes. No new agent CLI or terminal behavior, connections,
credentials, trust decisions, destructive actions or shared harness or provider branches. No new file claims or docs
mappings expected. Verify against the actual diff.

## Release note

No release note now; ask during the release.
