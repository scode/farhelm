# Remember why a session launched without tracking hooks

## Settled request

- **Remember why a session launched without tracking hooks.** Persist and refresh the per-launch reason for Claude, Pi,
  OMP and host opt-outs. Use it after reopen in Restart, Restart with and agent refusals. Preserve captured
  conversations and distinguish commands lacking resume configuration. Cover
  disabled-hooks-restart-promises-availability.md. From plan `claude-settings-flag-clash`.

## Implementation and acceptance

Keep the launch decision, its persistence and its consumers together. If splitting the stack, prepare the compatible
data path first and the user-visible explanations with their rules last.

1. Reuse the actual spawn decision. `agent_kind/mod.rs` already owns `settings_flag_conflict`,
   `reporter_extension_args`, and `AgentHooks::silences`. The last covers Claude, Codex, Goose, Pi, OMP and Muse,
   excluding persistent callbacks, direct and unsupported agents. Use it even when no notification is due. In
   `service/core.rs::with_farhelm_args_using` take the decision for the command actually expanded, including resume.
   Don't inspect saved argv on reload, compare log strings, reread the environment, persist raw flags, or derive it from
   `!launch_hooked`. `notifications::HookSkip` alone cannot work. It omits deliberate opt-outs and carries unrelated
   legacy text and persistent setup errors. Share the typed facts at their source with notification handling, keeping
   admission and wording separate. Don't turn silence, missing records, a rejected OMP report, or unsupported tracking
   into a known skip.
2. One optional reason on the supervisor session row suffices. Extend `store.rs::record_persistent_hook_setup`'s
   generation-fenced update alongside `launch_hooked` before the terminal starts. Leave silent-warning evidence and OMP
   provenance independent. Migrate old rows to unknown. Use the existing schema ladder, fresh schema and historical
   fixtures. Reset on relaunch claim and pending create retry that takes over to launch again. Preserve the original
   evidence on replay or an unresolved attempt. Replace or clear on each actual decision, restore with `PriorRun` on
   rollback. Check failed-before-host clears, retained and ambiguous starts, retries and later runs discovered after
   restoring an older database. Don't attribute the backup's reason to a different generation. While a later launch is
   unreadable suppress the backup reason in memory only. Clear it durably on adopting that later launch. Carry the same
   result through PreparedLaunch, host_launch, host_restart, live session publication, recovery, reload and the refusal
   snapshot. Updating only SQLite or only successful starts leaves stale explanations. No side table, historical log,
   polling, startup rescan or new RPC.
3. Add an optional defaulted reason on tolerant `SessionInfo`, omitted when absent. Keep the launch fact in the
   supervisor. Project a skip blocker into SessionInfo only where the supervisor would give that explanation on refusal.
   Publish a listing hint when the projected value changes, even with the same offer. Replace any previous cached
   explanation on refresh, including when absent. This lets the helm's existing cached JSON carry it. Stay out of strict
   `SessionLaunch`, retry fingerprints, the four `RestartOffer` values and the agent listing. `PersistentHookSetup` is
   the right precedent but the wrong type. Its setup consent, failure detail, still-working callbacks and Settings
   remedy belong to Grok and Antigravity. Reuse the shared proto blocker wording pattern for neutral and user-facing
   messages. No new harness branches in the GUI or shared supervisor code.
4. Explain only where missing capture actually blocks resumption. The supervisor already revalidates in `core.rs` and
   uses `RestartOffer::unavailable_reason` for plain and unnamed edited restarts. Preserve compatibility, unverified
   records and unsaved direct IDs. A usable capture still wins, and a command without a resume command still says so.
   `NotCaptured` alone does not prove no prior identity exists. Preserve the existing named-start clearing rules and
   Claude fresh fallback. The agent CLI gets the supervisor refusal through the existing request.
5. Cover `session_list/restart.rs`'s reason and `feedback_note`, `launcher/entry.rs::not_captured_reason` and the
   required conversation help in `launcher/view/more_options.rs` using `Restart.source` to look up the current row at
   draw time as in `launcher/view.rs::source_title`. Never cache this reason on the draft. Show it only while the row
   still reports it for this launch and missing capture still blocks resume. Omit it on missing evidence. Preserve user
   edits, the original form baseline, launch guard and conversation requirement. A resumable agent's Restart with stays
   enabled and asks for an ID or file. Merely patching the disabled menu misses that editor. A command with Resume but
   no capture gets a greyed entry with the same reason. Keep tooltip, accessible text and recovery card consistent.
   Explain the launch in past tense, including the agent and FARHELM_AGENT_HOOKS for host policy. Don't promise a prompt
   will help or solicit feedback about a known skip. Keep normal timing for unknown launches. No new notice or
   notification replay.

### Tests

Extend `launch_hook_policy_is_fenced_and_reset_on_relaunch`, `a_create_retry_rewrites_its_launch_hook_policy` and
migration coverage. Exercise stale writes, rollback and reopening after a skip, changed cause and successful
reinjection. In `hook_skips_notify_except_for_the_users_own_opt_out` and
`claude_settings_win_on_command_start_and_resume` cover explicit opt-out, omitted Codex from a list, Pi and OMP reporter
failures, and the Claude boundary with and without Resume. Use injected policy, never mutate the test process
environment. Check actual reopened listings and refusal text under changed policy, a carried capture, named restart
clears, unknown old rows, and existing persistent-hook tests. Extend `restart_with_names_why_it_is_not_offered` and
required field tests with running and ended cases plus accessible text and no feedback. Check replay versus takeover,
refresh to an omitted reason, and an open editor when the cause changes without a change in offer. Keep normal reporter
timing tests. Include queue removal under its own flow during implementation. Remove
`review_feedback_queue/disabled-hooks-restart-promises-availability.md` and its index entry with the fix if still open.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/remember-skipped-tracking` record with `cargo xtask records path plan/remember-skipped-tracking` and invoke
`agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile with
the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-remember-skipped-tracking-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile and stop any surviving sampler for this plan before starting your own. Verify alert, exit and stale
delivery with throwaway five-second runs. Arm observer before sampler using the skill's harness procedure or logged
background fallback. Sample every 60 seconds at default thresholds, covering checkout, home, system temporary directory,
status directory, session workspace for temporary files and any new worktree or build filesystem. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before launches, on resume and at boundaries. Pause
launches on shortages or monitoring failure until corrected and checked, log unresolved blockers and stop owned monitors
at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation or investigation to a weaker model or lower effort. Consider
bounded same-model, same-effort parallel work in isolated checkouts when useful. Integrate it yourself. The resume
check, cold reads of a block and report, spec-compliance review and final user-facing text review in `plans/AGENTS.md`,
“Sub-agents this file requires”, are exempt and keep their prescribed settings. Use `scode-harness-shellout` for
required models unavailable natively.

### Scope and decisions

Before a substantial departure or another round of repeated repairs, get a fresh-context review at your own model and
effort. Reuse an appropriate checkpoint. Give the reviewer the request, decisions, outline, constraints, relevant paths,
diff, proposed departure, why it's needed, simpler option ruled out and a private findings file. Use this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and gaps. Remove unnecessary machinery.
Log consequential choices and alternatives as DECISION. Never ask in conversation, even for optional work. Decide
routine forks within scope. For an uncovered approval, expanded scope, weaker guarantee or omitted requirement, finish
independent work and block under step 10. A review or log entry grants no authority. Apply any later scope reduction to
code and checks. Put useful context and possible follow-ups in the report.

### Draft PRs and review

Use `jjstack` for a linear stack of small draft PRs on step 6's `main@origin` base or this plan's own resumed stack.
Never build on another plan or rebase mid-run or before delivery. Use
`plan/remember-skipped-tracking/<nn>-<short-name>`. Restructure the owning PR, including earlier runs, instead of
stacking corrections. Apply step 9 before each push. Never mark ready or merge. Only the queue script changes plan
state. Leave `plans/`, docs pages and screenshot specs untouched.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”, including targeted
regression checks and a final assessment of the combined diff. Remove the covered `TODO.md` entry in the last code PR.
Remove any open `review_feedback_queue/` item explicitly fixed in its fixing PR following that queue's rules.

Before finishing each PR require one fresh-context **Opus high** reviewer, with no author conversation. Supply checkout
root, range or bookmark, acceptance criteria, a private findings filename and the full test checklist for test changes.
Review general correctness, bugs, missed cases, invariants, goal compliance, design fit, simpler alternatives and
language idioms. Write findings only to that file, most severe first, with path, quoted code, defect and smallest fix.
Change nothing else, including VCS state. Address findings before moving on.

Done means the open draft stack passes every PR gate and meets the acceptance criteria and latest `## Decisions`, which
control on conflict. Finish reviews and deliver the report under step 11, then close under step 12.

## Spec compliance

Run `scripts/spec-for` on the actual paths and affected parts before editing. Check history, routing, consumers and
enforcement, and run `python3 -B scripts/spec-for check`. Apply every listed edit with the code it governs, keeping
summaries and details consistent. These routine changes follow directly from the settled request. No separate approval
is implied.

### Must honor

- R-48XTJ, R-ESR6G, R-85Y2P, R-MN1BR, R-4JYT3, R-AX2Y8, R-QCJFR, R-X8YP0, R-7WX44, R-3S0KP and R-CB872 preserve harness
  ownership, tracking decision boundaries, notice admission, timers and persistent callbacks.
- R-75ND8, R-3XDE5, R-S249S, R-0ASFV, R-K9YVJ, R-7ST9B, R-XV9Y4, R-KFY26, R-F9K19, R-G0SAA, R-BPK4S, R-46TP5, R-CTR2H,
  R-0B625, R-GAJC1, R-AVXBQ, R-CRBR1 and R-B9YFG preserve offer, named/manual resumption, command requirements,
  accessibility and agent revalidation.

- R-48XTJ, R-V7NRR, R-7PZ55, R-T37C2, R-QGPGP, R-CFJJ1, R-ESR6G — derive the cause once at the harness boundary from the
  actual phase and policy.
- R-ZW5KV, R-46AQ9, R-Y307A, R-K84W7, R-KRQ5X, R-ANBTV, R-T4TAR, R-V10HW, R-EM332, R-QXYF0, R-YMM23 — preserve reporter
  injection, profiles, legacy commands and instructions.
- R-4Y697, R-A5AER, R-2XND9, R-C1SZ9, R-G0SAA, R-BPK4S, R-Z3TQ4, R-AB6EZ — retain explicit command declarations and
  resume requirements.
- R-3S0KP, R-64K90, R-VH2PB, R-SF10P, R-CB872 — keep persistent setup and surviving callbacks separate.
- R-MN1BR, R-QCJ51, R-Q5QBJ, R-KNZ9K, R-S25PS, R-7WX44, R-JPCEW, R-NEB0H — retain existing warning conditions and
  history.
- R-C7QWK, R-FYSQJ, R-AX2Y8, R-QCJFR, R-X8YP0, R-4JYT3, R-TPNTJ, R-4WRGJ, R-RT1AZ, R-MTD4G — preserve the silent-hook
  timer and its evidence.
- R-KX083, R-KK4K6, R-EZETZ, R-W6C2T, R-WBQ3F, R-JZAHN — preserve mismatch and resolution rules.
- R-75ND8, R-3XDE5, R-S249S, R-F9K19, R-28TJF, R-8J5JV, R-VE4WN, R-RG0ME, R-4ANQM, R-95QEF — keep offers and pre-stop
  checks, including named starts.
- R-H4XZZ, R-SMPC8, R-YNEAA, R-6GQX1, R-4D6R9, R-816JY, R-ATR1C, R-A4311, R-7GN8N, R-SE84V, R-QV0F7, R-7BV4B — keep
  identity and provenance checks independent of skip evidence.
- R-0ASFV, R-NWSAY, R-Q6EV7, R-J0AV3, R-WACKN, R-KFY26, R-XV9Y4, R-WEHG3 — preserve valid conversations and the Claude
  exception.
- R-K9YVJ, R-7ST9B, R-WZ2W2, R-MMHAC, R-Y1EFX, R-WX9A9, R-MK6MW — preserve named capture clearing and restoration.
- R-2VF7V, R-CMP9H, R-PHAQ3, R-C0AHZ, R-KZ016, R-H47Y8, R-ZWW0Y — publish the surviving launch after replacement or
  failure.
- R-X039V, R-RVEBF, R-ST22X, R-BPV4V, R-N0C8H, R-W1XCE, R-K25S1, R-FZ8NX, R-7J8AC, R-VVQ91 — migrate and record
  atomically without touching fingerprints.
- R-JBGB5, R-1F0W7, R-ZQ2KZ, R-C9BZJ, R-HQJ57, R-H2XE3, R-6EKEX, R-6BT3F, R-5519D — distinguish replay, takeover, later
  hosts and unknown launches.
- R-A2BX8, R-SNEXS, R-Y8JWQ, R-JS9B1, R-5V0X2, R-MQYER, R-R609P, R-FGV3A — retain session and protocol compatibility and
  listing behavior.
- R-KJ5VF, R-0GZCQ, R-2DFP2, R-C5FE4, R-1B2H0, R-TXQH8, R-EY4Z6 — keep refusal surfaces consistent and preserve shell
  and legacy exceptions.
- R-A91E5 — use the existing host harness where a test needs a real terminal.
- Keep the editor on current session data, preserving typed input, guards and accessible help (R-H800G, R-9V7NV,
  R-J5DDH, R-RBT5F, R-3TSBX, R-ZW3YM, R-08Z5Q, R-ZHZ9W, R-MP85E, R-GJ2XP, R-XF9CS, R-2YBBH, R-RXD4A, R-V600X, R-19H3A,
  R-Q07H8, R-R6TZG, R-4J7VJ, R-95RYK, R-NJES0, R-XWXS5, R-07RYQ, R-T2TN6, R-MJ1HM, R-9BKQW, R-1N9V1, R-BHV21, R-8F135,
  R-07KG1, R-CH7N8, R-7XYR0).
- Preserve wire, cache, refresh and backward compatibility guarantees (R-7NVTN, R-KT45S, R-BN9KY, R-Y06B7, R-D81RN,
  R-AF6SM, R-5MTN3, R-89FMC, R-Q543M, R-CDEEH, R-KXF2K, R-9XRNS, R-WS66A, R-0Z7AZ, R-JB7V7, R-0BF8P, R-JXPGW, R-P3M2C,
  R-NRZ7M, R-QK3AE, R-6CE4M, R-KC3RE, R-MBTTZ, R-23SV0, R-K9Q1A, R-33B77, R-SCV1R, R-86HKJ, R-F7V95, R-9X5HR, R-PR742,
  R-BW23J, R-EH422, R-1QVQG).
- Preserve eligibility, conversation proofs, restart consent and session publication (R-3VMY2, R-8NVQA, R-2S4A6,
  R-8DKG3, R-6HGQG, R-BPTZ2, R-4JAN2, R-8XGJP, R-C7SQB, R-XAP08, R-XH7Z4, R-1MZQ5, R-Y7NHS, R-A3KJQ, R-TA0BV, R-YT575,
  R-RJK57, R-ZFRHN, R-X4A5H, R-JCX4P, R-JWRWJ, R-09ZDC, R-JB9SF, R-8G7M0, R-E8RX5, R-M8Q1Y, R-RZ3CE, R-SBF9G, R-NKQG2,
  R-BP4V9, R-D2PVJ, R-NW1CY, R-K9R36, R-A8JR4, R-AVV1M, R-VVCRW, R-KYSGE, R-PQZHY, R-NY4Y2, R-3WZXD).
- Keep lifecycle and replacement rules (R-8637G).
- Leave Claude command handling and transcript checks intact (R-SHFRY, R-F3C0Y, R-CWSC0, R-JVJKA, R-K2W85, R-DDMCR).
- Leave Pi reporter and session-file rules intact (R-8C92G, R-9GJ9F, R-KGEXY, R-ZD671, R-6TQQR, R-G6Q9K, R-G1VV8,
  R-EMBB6, R-DHX8N, R-1JE66).
- Preserve OMP launch provenance, extension and recovery checks (R-NE68J, R-EYYXD, R-D3WQT, R-KZNCQ, R-DTBX4, R-HW0AW,
  R-C75GB, R-V8M7M, R-X27CD, R-4A28N, R-V6CP2, R-6W088, R-32V9K, R-KXBBT, R-4XC14, R-GPBTV, R-8CRM9, R-S6GA7).
- Retain historical data, compatibility and recovery guarantees (R-4EKRW, R-T1RQ1, R-5CS5T, R-CZ0W6, R-W0R12, R-C6P0Z,
  R-0776A, R-1QASV).
- Keep hook output, instruction delivery and persistent integration policy (R-1555T, R-VPWKV, R-Z9T8Q, R-ANJE2, R-035YF,
  R-WZ1M0, R-2353K, R-ZWYMS, R-6K6BY, R-KPPX6, R-RNA6K, R-ESV8A, R-ZZXEG).
- Keep the same actions, feedback exceptions and live UI projections (R-S4T8H, R-2ASCV, R-A6JEC, R-8570K, R-2SM19,
  R-0XJD7, R-WK3VG, R-4J40Y, R-ZE775, R-6XCCZ, R-0M53W, R-57JZH).
- Preserve CLI vocabulary, visibility, authorization and refusal behavior (R-W3QEM, R-C0PHS, R-NP5JC, R-V6QWK, R-TFNEP,
  R-41NWD, R-R1PFW, R-MTH87, R-MQNF3, R-17MFR).
- Preserve launch inputs, command identity and idempotent creation (R-SRHNS, R-RH97X, R-FZ2CQ, R-DMGBE, R-T396D,
  R-Q5K2X, R-QD59H, R-TGTSF, R-6PA0Z, R-N7W3Q, R-TD4PH, R-MD34X, R-7KPFS).
- Keep notification triggers, audience and privacy unchanged (R-H13YT, R-7SHMM, R-2S0ZX, R-W9SPS, R-6DCDH, R-J3J0B).

- Keep reconciled reads, version claims and capture policy (R-T83JT, R-FSB7V, R-SV9JJ, R-GFACF, R-80J9M). Preserve
  diagnostic timers and OMP attribution (R-KR6HV, R-1A9YK, R-V4F5W, R-4AXTV, R-PXZD1, R-FJ9PW).
- Preserve cache replacement, status, settling and hint delivery (R-500CV, R-DGZFS, R-2WM17, R-V4HZN, R-J8027, R-8F034,
  R-36NEP, R-59V36).
- Keep existing restart consent, routing, launch and recovery rules (R-ZHVGQ, R-2AHS7, R-JEEEJ, R-068V0, R-7MK1E,
  R-RS4TZ, R-72T7N, R-3VCPS, R-89YGK, R-K532M). Preserve product precedence and prior decisions (R-STXSN, R-F64VS).

### Must change

In `CONTRACT/session-view.md`, keep the Grok, direct-agent and persistent setup exceptions intact.

- R-1DHJ0. Replace “Unavailable-Restart reasons name the agent and when Restart becomes available (or point to Restart
  with… for direct agents, with the listed unsaved ID when none was saved, even across pending or failed starts, or
  Replace with for incompatible old Grok Build 2.x sessions) and invite feedback (wording in detail).” with “When
  missing capture blocks resume after a known tracking skip, Restart and Restart with… name the agent and the launch's
  cause even after reopening, without timing or a feedback invitation. A missing resume command takes precedence
  (R-46TP5). For other reporting terminal agents give normal timing while running or the ended-session reason, and
  invite feedback, subject to the persistent setup and old Grok exceptions in R-S249S and the Grok saved-records case
  below. Direct agents point to Restart with… and include the listed unsaved ID when none was saved, even across pending
  or failed starts. Incompatible old Grok sessions point to Replace with where available. Give no timing for direct
  agents or incompatible old Grok sessions. Keep the feedback invitation for both as detailed below.” In detail replace
  “Otherwise, for an agent that reports conversations” with “When missing capture blocks resume after a known tracking
  skip, explain conflicting Claude `--settings`, an unavailable Pi or OMP reporter, or host policy disabling tracking
  for that agent. Give the reason also when Restart with… requires a named conversation. Omit timing and feedback for
  these skips. A usable saved conversation takes precedence. A command lacking a resume command says that instead.
  Otherwise, subject to R-S249S's setup explanation, for a terminal agent that reports conversations”. Replace “All of
  them invite” with “These ordinary timing and ended-session explanations invite”. Replace “Farhelm cannot tell a report
  still to come from one that never will.” with “Without evidence of a skip, Farhelm cannot tell a late report from one
  that will never come.”
- R-C34JG. Replace “Supervisor refusals and agent instructions match the UI's timing” with “When missing capture blocks
  resume after a known tracking skip (R-1DHJ0), the supervisor gives the same cause as Restart, including to agents,
  without timing or feedback. General agent instructions keep the normal timing. Otherwise supervisor refusals and agent
  instructions match the UI's timing”. In detail replace “Otherwise, a conversation-reporting agent” with “When missing
  capture blocks resume after a known tracking skip (R-1DHJ0), the supervisor gives the same cause as Restart, including
  to agents, without timing or feedback. General agent instructions keep the normal timing. Otherwise, a
  conversation-reporting agent”.
- In `crates/farhelm-supervisor/src/service/capture/INTERNALS.md`, R-Q9024 currently says “A new spawn records its hook
  decision in `launch_hooked` before the agent's terminal starts; a relaunch clears it, and a pending-create retry
  records a fresh unhooked decision first.” Replace with “Before starting the terminal, record the launch's hook
  decision and any known skip reason together for this generation. Clear both on a relaunch claim or when a pending
  create retry takes over to launch again. A replay keeps the original decision. Restore both when the previous launch
  is restored. Missing evidence says nothing about why tracking was absent.” After “It is the silent-hook warning's
  evidence.” add “A skipped launch keeps its reason across reopen even if host policy changes. A launch without that
  evidence, including an older row, has no inferred reason.”

- In `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, extend R-F9K19. After the current summary ending
  “`no_conversation_reporting`, or `no_resume_command` (detail).” and the detail ending “or an older agent launch from
  before resume commands were stored.” add “SessionInfo carries the current launch's known tracking skip as an optional
  explanation exactly when missing capture blocks resume and the skip explains the refusal. An omitted reason, including
  from older peers and cached rows, gives no explanation and replaces any prior reason on refresh. Never expose an
  earlier launch's reason for a later or possibly later launch (R-6EKEX). The reason changes neither RestartOffer nor
  conversation admission.”
- Add the missing `implements_rules` pins for R-1DHJ0 and R-C34JG in the supervisor's `agent_kind/CONTRACT.md` and
  `store/CONTRACT.md`. In `service/core/host_launch/CONTRACT.md` add both pins too. The launch result supplies refusal
  evidence. Preserve existing edges. Check each affected path separately so combined routing cannot hide omissions.

### Concern checks

Read the full lists in R-3BX7G and R-ZM4W8, including both stores and settings-and-preferences, plus
`CONTRACT/agent-cli-core.md` and the helm session_list cache rules. Test wire compatibility between builds of the same
protocol version. Test older persisted rows separately.

- R-3BX7G yes. R-GHG95, R-BHMV9, R-62WE3, R-Y8JWQ. An ignored diagnostic changes no execution or safety decision, so the
  optional tolerant shape is additive. Check old/new decoding and pinned message examples.
- R-ZM4W8 yes. R-W8FW7, R-BPV4V, R-ST22X, R-K25S1, R-6BT3F and R-W1XCE. Supervisor schema migration, defaulted cached
  info, restore and running-session recovery. No fingerprint change. R-RVEBF and R-X039V on durable launch transitions.
- R-QMPWJ no new older-session input or syntax. Refusal prose changes, parsed output and offline instructions keep their
  contracts (R-A2BX8, R-SNEXS, R-28TJF, R-Q21HW, R-6DFVM). R-6D400 no host wire, replay or checkpoint change. R-RDJKN no
  website fetch. R-C5698 no installation change. No new connection, trust, credential, consent, destructive action,
  provider or shared harness branch. Check pinned fixtures and historical migrations alongside their owners. Keep agent
  terminal behavior, Mac bundle and release layout unchanged.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted rule change needing the
maintainer. Verified local wording and spec corrections do not restart ordinary review, scope reassessment or unaffected
runtime checks.

## Release note

No release note now; ask during the release.
