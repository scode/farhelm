# Explain why a moved Mac app cannot update and keep retrying busy installs

## Goal and decisions

Implement the following entry from `TODO.md`, "Plan follow-ups".

- **Explain when a released Mac app can no longer update and keep busy installs on the retry schedule.**
  - On opening a release outside the Applications folder in the user's home folder, warn visibly that updates cannot run
    there. Explain how to move it back, distinguishing a second copy when Farhelm is already there. Have the installer
    say to keep it there. Leave development builds quiet (R-PVVC8,
    `review_feedback_queue/moved-app-stops-updating-silently.md`).
  - Retry automatic checks every minute while another installation is running, even if the clock moves backwards. A
    manual check that finds the lock busy must leave the automatic schedule alone. Reconcile R-HYJF9 and R-ZM85R.

  From plan `app-updates-keep-choices`.

The maintainer adopted recommendations 4 and 5 in
`product-council/decisions/2026-12-26-app-updates-keep-choices-review.md`. Moving Farhelm to the Mac's shared
Applications folder can silently cost the user every future fix. Warn on opening that copy. Keep self-update confined to
the existing installation path. An active check made before quitting already handles a missing installation separately.
Keep that behavior. The automatic retry promise holds through clock corrections. Leave other council items, including
release-test log matching, out of this plan.

## Proposed stack and acceptance checks

### 01-location

- In `crates/farhelm-desktop/src/updater.rs`, extend the classification behind `active_bundle` and `start`. Use the
  existing development-build predicate, explicit Mac platform boundary, main-program bundle recognition, canonical
  comparison and versioned layout. Recognize the running release independently of whether the expected bundle still
  exists. Only the same canonical installed bundle starts a worker, including access by symlink. Development builds,
  Linux, loose binaries and old layouts stay quiet.
- Pass the reason for an inactive moved copy through the existing desktop host handoff in
  `crates/farhelm-desktop/src/lib.rs`, `crates/gui/farhelm-gui/src/bootstrap.rs` and `desktop/updates.rs` in the GUI
  source directory. Have the desktop classify once before the window opens. Keep an updater handle, commands, settings,
  highlights and feed absent in this case. Bootstrap passes values through. No GUI filesystem checks.
- Render a short, persistent, wrapping warning just below the sidebar header in `crates/gui/farhelm-gui/src/sidebar.rs`.
  Keep the plain version, its hover, keyboard order, drag area and available controls unchanged. The words themselves
  must be visible without hover and readable by assistive technology. Say this copy cannot update here. If the usual
  place is empty, tell the user to quit, move Farhelm.app back to Applications in their home folder and reopen it there.
  If Farhelm is already there, explain they opened another copy and should quit and use the home copy. Reuse the
  lock-free read behind `crates/farhelm-desktop/src/bundle.rs` (`read_installation_at`, widening internal visibility if
  needed). Only a readable complete installation record with Installed evidence supports advice to open it. A matching
  path shape alone proves nothing. Check for a directory before opening and treat a dangling link as occupied. If the
  destination is occupied by something else or cannot be checked, say to check it first and never replace anything. Keep
  advice conditional against changes since launch. No search, installer redirection, automatic move, reinstall
  suggestion in the warning or new lock.
- In `scripts/install.sh` tell users on successful install and update to leave Farhelm there for updates. Preserve the
  launch and restart advice, feedback invitation on fresh installs, kept-file notices and uninstall command. Test both
  branches in `scripts/test-install-sh.sh`. Also print the advice after successful older-installer handoff, qualifying
  that self-updating releases need this location without promising old versions support updates. Test both handoff
  outcomes. Keep delegated environment and exit status unchanged, including on output failure. Never announce success on
  a failed handoff. Update the check inventories per `AGENTS.md`, "Tests and validation".
- Test the classifier against isolated bundle trees including aliases, both copy cases, unreadable or ambiguous
  destinations, and all exclusions. Exercise real host-to-window wiring and sidebar rendering, accessibility text and
  minimum sidebar width with a populated attention list, checking that the last session and rail footer remain
  reachable. Check no update action or update traffic appears, and the normal installed readout still works. Include
  native Mac file behavior per R-X1137. Keep tests off the live install.
- Apply the PR 1 spec and manifest edits below. Correct the inactive-updater comments in desktop `lib.rs`, `updater.rs`,
  GUI `desktop.rs` and `desktop/updates.rs` to distinguish the passive warning from the handle, citing R-K1TMQ at its
  owner. In the updater’s `start` docstring replace “read on every wake for the automatic-updates setting” with
  “consulted for the automatic-updates setting when a scheduled check is due” per R-SHDSH and R-NBFN5. Keep the
  classification outside GUI code. Avoid promising that moving the app preserves paths held by sessions, and explain the
  opening and recovery cases in `docs/install_uninstall.md`. Close
  `review_feedback_queue/moved-app-stops-updating-silently.md` and its index entry per
  `review_feedback_queue/AGENTS.md`. The speculative installer search is outside the adopted fix. Leave the distinct
  uninstall issue alone.

### 02-busy-retry

- In `Engine::run_check`, use the existing automatic flag captured at start. On automatic `CheckResult::Busy` clear the
  in-memory `last_check` so the existing worker finds work due again next minute even after clock rollback. A manual
  busy result leaves it untouched, including a quick retry already due. Joining an automatic run still gives the user
  its outcome without changing who started it. Preserve all non-busy bookkeeping, advisory reads, single flight, daily
  scheduling, automatic opt-out, failure streaks and notice rules. No second timer, persisted state or lock changes.
- With the injected clock and existing worker tests, complete a check, advance a day to a busy automatic check, roll
  back into the prior day's interval and drive successive minute wakes. Verify repeated quiet attempts while busy,
  including installer statuses 74 and 75, and return to daily scheduling after completion. Cover rollback before the
  previous check too. Test manual busy both between scheduled checks and with a retry pending, a manual join, disabled
  automatic checks and distinct failure and floor refusal handling. Use no sleeps.
- Correct the timestamp comment to explain the rollback case, apply the PR 2 spec edit below and update
  `docs/install_uninstall.md` on busy checks. In this last code PR remove the entire quoted entry from `TODO.md`,
  including its assignment. In either PR close or narrow any other feedback actually covered in the change that fixes
  it.

## Execution

First confirm the nearest Git worktree or jj workspace containing the working directory has a remote for GitHub
`scode/farhelm` (SSH or HTTPS, optional Git suffix, Git file counts). Never try an enclosing checkout. On mismatch stop
before writing anything, including logs, and report that the goal needs a Farhelm checkout. All repository paths are
relative to the checkout the executing session runs in.

After claim, follow `plans/.agents/executing.md`, "Executing one plan", steps 5–7 and `plans/.agents/outside-files.md`,
"Files outside the repository". Immediately invoke `agent-resumeable` on the resolved absolute path of `log.md` in the
directory printed by `cargo xtask records path plan/mac-moved-app-and-retry-schedule`. Start fresh only if absent.
Otherwise read all of it, reconcile with the actual VCS state, GitHub PRs and current Decisions, and resume. Log
consequential decisions and alternatives as DECISION when made.

### Resource watchdog

Immediately after resume setup, before delegation, resolve `scripts/watchdog` beside the `scode-build-goal` skill with
`realpath`. Use that Deno watchdog throughout. Put `farhelm-plan-mac-moved-app-and-retry-schedule-watchdog.json` in the
executing checkout's parent directory per `plans/.agents/outside-files.md`, outside the record. Pass this as `--status`
to all commands. Sample every 60 seconds with one `--path` each for checkout, home, system temp, status directory and
session scratch. Restart adding any worktree or build directory on another filesystem. Use default thresholds (disk
below 5 GiB or a quarter on disks under 20 GiB, or below both 10% and 20 GiB, memory including cgroups below both 10%
and 4 GiB). Alerts repeat on each further quarter lost and on recovery.

Log paths, handles, run directories, mechanism and state through every handoff. Reconcile a fresh old heartbeat by
stopping that sampler via logged handles or its verified PID before starting your own. Ignore foreign callbacks. Each
session first verify delivery with separate scratch statuses and `--interval 5` under the real mechanism. Prove
`--synthetic-alert` delivers ALERT, killing the recorded sampler PID reports exit, and observer first with
`--stall-after 2` reports STALE within two missed intervals. Stop throwaways.

- Claude Code uses two maximum 30-minute Monitors, `observe` first then `sample`. Treat every line as a notification.
  Rearm both together in order on expiry or restart and check. Unexpected exit is a failure.
- Interactive Codex uses `skillette-codex-wake-on-exit` separately for `observe --exit-on-event` then continuous
  `sample`. Check immediately. On turn-end observer callback (10), acknowledge and rearm. On STALE stop the sampler by
  handle with `wake-on-exit stop`, inspect its stdout log for alerts and restart it, then check. Unexpected sampler exit
  means failure.
- In codex exec, without callbacks or on failed verification, log why and use a background sampler and boundary checks.
  Never timer-poll. Missing Deno pauses launches until installed.

Run `check` before every workload launch and at natural boundaries including returns, PR completion and handoff. On
ALERT, WORSE or shortage pause launches, free only owned gated worktrees and caches, wait for or stop the responsible
owned delegate. On STALE, ERROR, exit or bad heartbeat/source pause launches and restore monitoring, stopping a hung
sampler first. Log an unresolved shortage, repeated pre-sample death or persistent unreadable source as a blocker and
retry failed monitoring only at the next boundary. Resume only after check passes. Check on FRESH or RECOVERED too. Stop
your monitors by handle at close.

### Delegation and review

Use no-workhorse mode. Stop any active galaxy-brain. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate a unit to a weaker model or lower effort. Consider same-model, same-effort
delegates when faster without losing quality. Isolate conflicting work in separate worktrees or jj workspaces and
integrate it yourself. Bound assignments to the outline. Leave unexpected mechanisms unimplemented and report
dependencies, checks and incomplete work at handoff. Use native agents or `scode-harness-shellout` for unavailable
native models.

Exempt the independent PR gate and the sub-agents in `plans/AGENTS.md`, "Sub-agents this file requires", including
resume check, cold reads of blocks and reports, spec compliance and final user-facing text review. Use their required
models and procedures.

Before any substantial departure or another round of repeated repairs to one component, reassess necessity with a fresh
reviewer at your model and effort, reusing an independent checkpoint if suitable. Supply the request, decisions,
outline, diff, proposed change, why needed, simpler alternative rejected and private findings file. Give the full
charter.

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

Build a linear `jjstack` stack of small draft PRs with bookmarks
`plan/mac-moved-app-and-retry-schedule/<nn>-<short-name>`. Use step 6's `main@origin` base or this plan's own resumed
open stack only. Stay on that base through delivery. Apply step 9's claim and records fence before every push.
Restructure corrections into their owning PRs, including earlier runs. Never mark ready or merge. Never edit `plans/`,
`website/src/content/docs/` or `scripts/docs-shots/`. Only the queue script changes state. Follow root `AGENTS.md`,
"Conventional Commits", "Changelog fragments", "Tests and validation" and "Instructions by path". Run focused recorded
checks for the affected updater, GUI and installer cases and structural checks. Use the slot settings for slow work.

Before finishing each PR require one fresh-context **opus high** reviewer. Give the runtime checkout root, bookmark or
range, goal, private findings file and applicable test checklist. Review correctness, bugs, missed cases, invariants and
acceptance criteria, design fit and simpler alternatives, and idiomatic usage in each language. Report most severe first
with file, quoted code, problem and smallest fix. Change nothing else and touch no VCS state. Address findings before
moving on.

Never ask questions or make offers in conversation. Decide routine forks, remove unnecessary machinery and log choices.
No review or log authorizes scope expansion, omitted behavior or weaker guarantees. Without an agreed fallback, continue
independent work and block dependent work under step 10 with the concrete tradeoff. Apply any scope reduction to code
and checks. Put things to know and possible follow-ups in the report. Done means all draft PRs exist, passed their gates
and together fulfill the goal and latest `## Decisions`, which take precedence. Report and close under steps 11–12
afterwards.

## Spec compliance

### Must honor

- R-R73TB, R-JWE42, R-GP4WH, R-0J7PF and R-3WG6J — Keep distinct installer exits, interruption handling and lock
  refusals.
- R-83D64, R-5AK0E and R-EET3F — Preserve side-by-side versions, the stable forwarder and installer environment.
- R-NR7SZ, R-R5MY8, R-EJ3YB, R-DCHSH and R-M0TFZ — Preserve ready-pill actions, reminders, withdrawal guards and status
  lifetime.
- R-WSGMQ, R-FPE95, R-E2SJQ and R-XDAA9 — Preserve approval access, virtualized row exposure, title controls and
  warnings during marking.
- R-H800G, R-936S3 and R-J2DFA — Keep launch facts local and remote update dismissal and settings independent.

- R-H5R6G — Keep every session row reachable by scrolling with the warning present.
- R-0SAFR and R-0T985 — Preserve truthful installer reporting and same-account safeguards.
- R-P6SWG, R-82WNQ and R-4KNT1 — Preserve existing complete, interrupted and two-field ownership record semantics.
- R-X8329, R-RWWQV, R-VJ0SC and R-XK6S0 — Keep version and release marks, verification and warning behavior unchanged.

- R-STXSN — preserve the product promise when resolving the schedule disagreement.
- R-SMCM7 — distinguish confirmed behavior from evidence of implementation.
- R-F64VS — preserve earlier confirmed decisions unless expressly superseded.
- R-4DGJ9 — reconcile dependent contracts when confirmed obligations change.
- R-7NVTN — introduce no startup sweep, new lock, widened lock or ownership marker.
- R-0GZCQ — provide visible and actionable failure guidance.
- R-EF0DR — explain unsupported operation clearly.
- R-569FE — protect against ordinary accidental replacement.
- R-GKP1N — preserve canonical symlink comparison.
- R-039HR — retain the existing unsupported-path boundary.
- R-AXJCJ — keep ordinary recovery available without a command line.
- R-KJ5VF — retain consistent behavior across updater controls.
- R-X654M — preserve the outbound inventory and automatic opt-out.
- R-765KA — retain narrowly specified busy and handoff cases.
- R-PVVC8 — keep self-update restricted to the existing release and layout gate.
- R-V4RB9 — keep update work native to the desktop.
- R-36BCY — keep upgrade highlights restricted to installed stable Mac releases.
- R-0Z1WY — retain joined progress and quiet unjoined work.
- R-B4A43 — preserve reinstall notice lifetime.
- R-ZYV1J — preserve verification refusal presentation.
- R-BYZY5 — retain single flight and joined outcomes.
- R-SHDSH — retain minute wakes and Installed refresh.
- R-MYEV3 — keep scheduling in memory and separate from the probe streak.
- R-CTYXR — retain advisory requests and opt-out behavior.
- R-7DF2T — keep advisory failures separate from probe and install failures.
- R-8J0G9 — preserve the three failure classes.
- R-AXW72 — keep exit 76 outside busy retry.
- R-BZ2CF — preserve floor and verification warning semantics.
- R-NBFN5 — preserve automatic-update defaults and read failure handling.
- R-Z68F2 — preserve persisted probe-streak semantics.
- R-VZ9HG — retain authoritative in-memory streak handling.
- R-XMSDR — retain status and state-file lock order.
- R-9Y26F — preserve streak reset on re-enabling automatic updates.
- R-EFNDQ — keep non-native behavior automatically testable.
- R-JG7GH — preserve startup installation-record ordering.
- R-QN65Y — retain the existing same-installation reopen case.
- R-80HT9 — retain reopened-instance identity and retry limits.
- R-KG9RG — preserve compiled-version program selection.
- R-NZQBG — preserve the existing version-lock lifetime.
- R-GAM94 — retain missing or busy version startup refusal.
- R-HYEXX — retain installation-record-specific refusal advice.
- R-8A7GJ — preserve pre-window failure reporting.
- R-BT3NF — preserve the Mac installation and Terminal link.
- R-QSWBR — retain the bundle’s launcher identity.
- R-KR3ZZ — preserve fresh and in-place installation semantics.
- R-AHHJP — preserve Launch Services registration.
- R-9VYV9 — preserve installer serialization.
- R-79F3Y — retain installation ownership checks.
- R-C22GX — retain release preflight checks.
- R-AZEA4 — preserve older-installer handoff and exit status.
- R-DT3KE — keep the release mark’s existing meaning.
- R-H8H0A — preserve the release-site layout.
- R-5EK31 — preserve signed checksum and payload verification.
- R-81DPC — preserve the advisories interface.
- R-0GZCQ, R-EF0DR and R-GKP1N — Provide concrete recovery guidance and preserve canonical-path semantics.
- R-7NVTN — No new or widened lock, ownership marker or startup sweep.
- R-FCGYX, R-0HWDW and R-8JGY2 — Preserve platform and build exclusions, opt-out and voluntary restart.
- R-VA304, R-A2W40, R-WJQWR, R-MQ7CY, R-RFQ5K and R-C87GV — Preserve update and highlights eligibility.
- R-0711V, R-MGK8H, R-D93D2 and R-2GE82 — Preserve existing missing, unreadable, interrupted and missing-version
  behavior.
- R-SKPW1, R-K3BGZ, R-YNAR0 and R-K3NRV — Preserve automatic retries, manual busy feedback and advisory eligibility.
- R-E56Z2, R-68QRQ, R-2M1X2, R-C5R6A, R-E5MAA and R-03PZA — Preserve real failure scheduling and notices, floor refusal
  and waiting-update handling.
- R-38TP3, R-KQ5YV and R-CN3TN — Preserve visible joined progress, quiet automatic work and accessibility.
- R-8QWNH, R-1JJ7G, R-MC7MN, R-S8460, R-7E97J and R-19ZMS — Preserve installer scope, uninstall guidance, historical
  handoff, ownership and running updates.
- R-1FC7C — Keep quiet minute retries even when another local account holds the lock.
- R-GD5AH, R-C7RX7, R-8VVRD and R-X1137 — Update the installation document alongside each behavior change and test
  native Mac file behavior.
- R-0PJT2, R-5FJH2, R-4WWXP, R-4ZYPQ and R-F0AFV — Preserve the bundle layout and Installed semantics.
- R-YYY18, R-G364H, R-MF6M5 and R-NS21G — Preserve locked snapshots and distinctions between absent, unreadable and
  interrupted installations.
- R-ZM85R, R-S32AJ and R-2MV73 — Treat statuses 74 and 75 as busy, preserve manual scheduling and keep 76 distinct.
- R-92E25 and R-YSM2V — Preserve installer inputs and Installed-based success evidence.
- R-TZV51, R-C9Q55, R-B7QRR and R-5GHFY — Preserve installer ownership of locked work and existing lock behavior.
- R-ZD3T1, R-4GQ1R and R-ABBFH — Pass through desktop classification before the first frame using the shared build
  predicate.
- R-656ZK, R-Z7WHP, R-S1EJY, R-NCGJ2, R-YCZ4C, R-WE2S2 and R-PHEPN — Preserve the title band, build display, version
  help and active-only controls.
- R-J3YS3 and R-X71FE — Preserve notice identity and outcome lifetime.
- R-AP3N5, R-CZ05J and R-TSR6T — Preserve active-only Settings and Help actions and the inactive local row’s existing
  explanation.
- R-R6TZG, R-GF2M4, R-AMCX3, R-35JH4, R-48FS7 and R-M97AP — Keep the warning accessible, passive and separate from
  window banners.
- R-A373P, R-N25GD, R-M3ANW, R-VJJZA and R-3WZ1J — Preserve minimum geometry, floating header behavior and sidebar
  resizing.
- R-RAXFJ, R-BTJAS, R-SH1ET and R-DKCFE — Keep rail controls, attention actions and session rows reachable.
- R-T2TN6, R-8MRC4, R-TNE41, R-CCZHS and R-Q02ZC — Preserve GUI ownership, bootstrap and deterministic execution
  constraints.
- R-T7BJX, R-RQX27 and R-VE9DD — Test production rendering with real text layout and a rendered frame.
- R-5BHQ2, R-A9CWW and R-ZXHK1 — Preserve definite list height, shrinking behavior and theme tokens.
- R-8YYQY and R-VYXY7 — Preserve highlights request restrictions.
- R-KGEXY, R-ND8DR, R-DA984, R-QG9WJ, R-X1JQC and R-T1RQ1 — Preserve running-session paths and restart behavior.

### Must change

The maintainer confirmed the behaviors by adopting recommendations 4 and 5. These text changes follow directly from
those decisions. The wording is proposed. Check histories, align summaries and details in the same PR and cite the
enforcing tests. Record the adopted behavior with rule IDs per R-SMCM7 in `spec-lore/HISTORY.md` for the product rules
and `spec-lore/crates/farhelm-desktop/src/updater/HISTORY.md` for the updater rules in their owning PRs.

- PR 1, `crates/gui/farhelm-gui/CONTRACT.md`. The sidebar currently lacks pins for R-T6ZEB and R-H5R6G. Append both to
  `implements_rules` so sidebar work sees the warning and every session row stays reachable in the remaining height. In
  `website/CONTRACT.md` change the `get-started/install.md` docs mapping from `parts = ["global","install-local"]` to
  `parts = ["global","install-local","app-updates"]` for its automatic update promise. These are routine routing
  corrections. Leave page prose alone.
- PR 1, `CONTRACT/app-updates.md`, R-A2W40. The current summary says “On-demand update checks run from the version
  readout, the local host row's Update, or Check for updates in Settings → App or the ? menu, and install a newer
  unwithdrawn release.” The detail says “the local machine's host row's Update (the session-list part)” and “Each route
  checks now and installs a newer unwithdrawn release if there is one, even while an earlier unwithdrawn update already
  waits for a restart”. Align both with the existing controls. Use “With an active updater, check on demand from the
  local host row's Update, Check for updates in Settings → App or the ? menu, or the version when it is a check button.
  Install a newer unwithdrawn release unless a withdrawn update waits (R-DCHSH).” In the detail use “The local host
  row's Update (R-TSR6T in the hosts-ui part) and both Check for updates commands still check while an unwithdrawn
  update waits. Selecting the version checks when it is a check button (R-VA304). The update pill opens its menu
  (R-R5MY8). The result appears beside the version in the sidebar. A check installs a newer unwithdrawn release if there
  is one, unless a withdrawn update waits (R-DCHSH).” Retain the accepted tradeoff and tests. This wording and citation
  correction preserves behavior and needs no further approval.
- PR 1, `CONTRACT/app-updates.md`, R-T6ZEB. Keep “The installed Mac app (in the standard layout, not a build from main)
  checks for the latest stable release shortly after start and again once a wall-clock day has passed since its last
  check.” Append “Opening a versioned Mac release outside its installed location visibly explains that this copy cannot
  update there. Tell the user to quit and reopen Farhelm from Applications in their home folder. If a complete, readable
  installation with an Installed version is already there, explain that this is another copy. Otherwise tell them to
  move Farhelm.app back only if its place is empty, to check first if that is uncertain or something else is there, and
  never to replace anything.”
- PR 1, `crates/farhelm-desktop/src/updater/CONTRACT.md`, R-K1TMQ. Replace “Outside the updater's gate nothing
  updater-related is registered in the window's context.” with “Outside the activation gate the window gets no updater
  handle, feed or working update controls. A versioned Mac release opened elsewhere gets a passive location warning
  (R-T6ZEB). This does not suppress explanations on unavailable controls.” Replace the detail ending “whether to offer
  anything update-related at all” under a matching heading with “The handle exists only when the updater started. Its
  absence keeps the version plain (R-VA304) and makes updater commands, settings and upgrade highlights unavailable. The
  desktop can separately supply the location warning of R-T6ZEB without starting an updater.”
- PR 1, `CONTRACT/install-local.md`, R-5M9VZ. Keep “no custom install directory.” Append “On success the Mac installer
  tells the user to keep Farhelm in Applications in their home folder for updates, including after successful
  older-installer handoff, without promising that older releases can self-update.”
- PR 2, `crates/farhelm-desktop/src/updater/INTERNALS.md`, R-HYJF9. Replace “The automatic check runs only when
  automatic updates are on and either 24 hours of wall-clock time have passed since the last check or the clock reads
  earlier than the last check; a check that ended busy does not count as the last check (R-ZM85R).” and detail “A check
  that ended busy, whoever asked for it, leaves the time of the last check as it was.” with “When automatic updates are
  enabled, check shortly after startup, after 24 hours of wall-clock time since the last check or if the clock reads
  earlier than the last check. An automatic run ending busy stays due on the next minute tick regardless of clock
  changes, even if a user joined. A user-started busy check leaves the automatic schedule intact, including pending
  retries (R-ZM85R).” Retain the sleep rationale. R-ZM85R already requires continued retries.

### Concerns

- R-3BX7G and R-6D400 — no wire, negotiation, terminal, snapshot or replay changes. R-ZM4W8 and R-QMPWJ — no persisted
  data, defaults, restart, adoption or running-session compatibility changes. Recompute the warning at launch.
- R-C5698 — yes, location evidence at opening and installer instructions. Checked `SHARED/mac-bundle-layout.md`,
  `SHARED/updater-installer.md`, `SHARED/release-site.md`, `CONTRACT/install-local.md` and `CONTRACT/app-updates.md`. No
  layout, payload, release output format or compatibility change. R-RDJKN — no new fetch or feedback contract, only
  timing of existing checks.
- No agent command, parsed CLI, terminal behavior, new outbound destination, credential, trust, destructive operation or
  harness/provider branch. Existing handoff may change public Rust types. Check all host constructors and consumers,
  manifest ownership, dependencies and website mappings, preserve the passive warning boundary and test references, and
  cite cross-module rules in comments. The open dialog drag question R-8DCBW is unrelated.

Run `plans/.agents/executing.md`, "Executing one plan", step 11 on the whole stack, including the final wording review.
Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec corrections do not
restart ordinary review, scope reassessment or unaffected runtime checks. Block for any unlisted change needing the
maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
