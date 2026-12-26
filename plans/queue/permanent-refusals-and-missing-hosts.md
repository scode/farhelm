# Explain when waiting won't bring a session back

## Goal and settled behavior

Implement this Plan follow-up from `TODO.md`.

- **Distinguish permanent session refusals and missing hosts from temporary disconnects.** Carry the cause to the app
  explicitly so the reconnect card can give the right remedy (R-48MNQ, R-08DR0).
  - For terminal and chat refusals that waiting won't cure, drop the spinner and automatic reconnect promise. Explain
    why and when to update Farhelm on the host or delete the session, in the user's terms. Keep manual retry and
    automatic recovery if the problem is fixed.
  - When the provider confirms a sandbox or container is gone, lead with deleting the missing host on both the card and
    the Hosts row, without a spinner or reconnect promise. Keep confirmation. Stay with unreachable and retrying for an
    outage, uncertain account access or creation still in progress.

  From plans `hosts-reconnect-with-reasons`, `host-settings-keep-edits`.

The maintainer adopted the confident recommendations in
`product-council/decisions/2026-12-26-hosts-reconnect-with-reasons-review.md` (2) and
`product-council/decisions/2026-12-26-host-settings-keep-edits-review.md` (3). A working machine can refuse one session.
Tell the user what can help that session, without suggesting they delete their machine. An older host cannot report
permanence, so describe attempts without guaranteeing success. A machine the provider confirms is gone needs a different
remedy. Reconnecting cannot recover work stored only there.

Wait for `terminal-lost-input-warnings.md` to land. It changes the same detach and recovery path and R-48MNQ. Preserve
its distinction between losing an established stream and failing to reattach, including the separate input warning, and
the chat warning policy beneath it.

## Proposed stack and acceptance checks

Use the two existing sources of truth. The running session knows why it refused a viewer. The helm's connection actor
knows what the provider last reported. Keep retry scheduling and confirmation independent of this presentation. No new
recovery loop, durable state, provider call or permission.

### 01-session-refusals

- Extend the supervisor's attach refusal in `crates/farhelm-supervisor/src/service/handlers.rs` and the direct-agent
  attach path through `service/direct_stream.rs` and `direct_agent/runtime.rs` under the same source root. Capture the
  cause and words from the same observation before displacing any viewer. Use `host_attach_refusal` with unavailable
  liveness and its typed cause, keeping the readoption decision separate, and the stopped reason on `Link::Unavailable`
  at `unserved_link`. Keep passing adoption failures, busy, transport, catch-up and unresolved cases ordinary. Preserve
  the distinct gone, closed, taken-over, stall and absent-session paths.
- Keep automatic rechecking separate from whether waiting can help. When checking a terminal, shell tab or direct agent
  folder, preserve confirmed ownership, mode and shape refusals before the error becomes text. In
  `crates/farhelm-supervisor/src/` carry the distinction from `hosts/registry.rs` and `hosts/dir.rs` through reload and
  readoption in `service/core/host_handover.rs`, `service/core/host_tabs.rs` and `hosts/terminal.rs` (preserve it
  through NotScanned), and in chat through `Ended::Refused` and `Link::Unavailable` even without a stopped reason. An
  unsafe folder needs intervention even while checks continue. Mark it lasting. Say which folder and why, without Update
  or Delete advice. Keep inconclusive I/O ordinary. Preserve all guards, automatic checks and shell-tab manual retry.
  Test all three surfaces through refusal and repair.
- Use the actual typed reason. Say which terminal or chat Farhelm cannot use and why, in plain language. Reserve “host”
  for the machine. Drop internal process, socket, queue and supervisor jargon, including on the shared shell-tab refusal
  band. Recommend updating Farhelm on that host for evidence of a newer format or version. Distinguish damage, unknown
  versions and unverified ownership. Factor out just the Update and Delete advice from `stopped_direct_refusal` and
  `Stopped::delete_ends_host`. A newer checkpoint allows Update and potentially Delete, a newer tag only Update,
  unusable state with verified ownership potentially Delete, a foreign process neither. Account for the failed-run
  guard. For a main terminal, qualify advice by existing Delete eligibility including tab coverage, pinned process or
  valid identity. When safety or availability cannot be established, explain the limit. Never promise a restart fixes
  it, advise deleting through an unknown owner, or treat advice as permission. Leave actual Stop, Restart and Delete
  checks intact. Do not run process verification or sweep tabs on each attach.
- Carry a default-false optional lasting-refusal bit on the tolerant `ControlMsg::Error` for initial Unavailable
  replies, through the helm's typed supervisor error in `crates/farhelm-helm/src/client.rs` and `refused_attach_notice`
  in `crates/farhelm-helm/src/terminal.rs`, beside the reason on the existing `other` detached notice. Omit false. Do
  not parse prose, add a detach code or change `tab_unavailable`. In `crates/farhelm-helm-client/src/terminal.rs` keep
  it paired with the refusal in recovery events through waits, attempts and probes. Replace both on the next result,
  clear on success or a result without a reason. Preserve stale-stream rejection, fake streams and the independent loss
  warning.
- In `crates/gui/farhelm-gui/src/terminal/chrome.rs` and `crates/gui/farhelm-gui/src/direct_agent/view.rs` use the
  shared card. Check spinner ownership in `crates/gui/farhelm-gui/src/terminal/attached.rs` too. For a lasting refusal
  show **Session unavailable**, lead with the reason and applicable remedy, drop the spinner and its animation
  subscription, and remove all promises from the heading, explanation and probe line. Keep a quiet accurate retry phase
  and the neutral **Reconnect now** control. Unmarked refusals may describe an actual automatic retry, never guaranteed
  success. Retain the existing automatic ladder, manual retry, focus and catch-up until live. Keep ordinary shell-tab
  Unavailable on its explicit manual Reconnect path.
- Test each mapping including transient and lasting errors with identical words, older peers in both directions,
  unchanged error codes, shell versus main, and failed attach without takeover. With controlled time cover both surfaces
  through refusal, repeated probes, changed reason or missing flag, manual retry and automatic recovery after repair.
  Check text and spinner ownership, input warning coexistence, no replay, displacement and host-card priority.
- Apply the session spec edits below in this PR. Replace the outdated spinner and automatic success examples in the
  module comments of `terminal/attached.rs` with R-48MNQ and R-X2Z4P references, retaining local timing and focus
  explanations. Close or narrow `review_feedback_queue/reconnect-card-hides-host-refusal-reason.md` and
  `review_feedback_queue/shell-tab-band-misdescribes-lost-terminal.md` here. Keep unrelated launch-error residue if
  still present.

### 02-missing-hosts

- Project the connection actor's current environment status (`crates/farhelm-helm/src/manager.rs`,
  `record_environment_status`) through `host_views` in `crates/farhelm-helm/src/hosts.rs`. Add an optional default-false
  confirmed-missing flag beside `running_state` on `EnvironmentHostView` in `crates/farhelm-proto/src/environment.rs`.
  Keep the existing state and retry cadence. The flag distinguishes absence even during the initial Connecting ladder. A
  generic not-running state cannot. Verify that `record_environment_status` already publishes changed answers without a
  phase change. Reuse that publication.
- Use settled evidence only. Tensorlake termination by ID or a matching lookup with a key known to see the saved sandbox
  and a definitive absence counts. Respect create reconciliation, outstanding requests and reach checks in
  `tensorlake/hosts.rs`. For Podman use positive evidence of absence of the recorded container from
  `environment/podman.rs`. Reuse the provider boundaries. Never infer absence from connection failure, error prose, a
  different identity, uncertain account reach, stale replies, unknown status, incomplete setup or a pending create. A
  saved sandbox confirmed gone on this ladder gets deletion advice even if setup never recorded the install locations.
  Preserve the no-dial gate. Require the existing Podman place and account proof including legacy handling. Clear
  obsolete evidence on a superseding result, including uncertainty, or change of binding. Keep the ordinary connecting
  then unreachable and retrying presentation where absence is uncertain. Preserve sign-in, identity and ownership
  refusals, setup work, suspension, stopping, deletion and failed deletion with their existing remedies and precedence.
- Share the presentation in `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` and
  `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`. From the first confirmed answer on the ordinary connection
  ladder, name the missing sandbox or container and lead with how to delete that host in Hosts, even with details
  collapsed. Drop spinner, animation subscription, reconnect promises and any assertion the session still runs. Keep
  last-known evidence, dimmed retained surfaces and diagnostics. Use the same cause in the rail where present
  (`crates/gui/farhelm-gui/src/session_list/host_rail/status.rs`, pass through the host view) and any applicable
  attention row, including an existing problem row while Connecting. Preserve other warnings, priority and dismissal
  behavior. Carry it through `crates/gui/farhelm-gui/src/session_list/status.rs` for the stale row, compact accessible
  label and hover (R-MYHGM), since the card also uses this cause. In `crates/gui/farhelm-gui/src/session_pane.rs` stop
  spinning for absence without disabling other work's animation. Keep existing attention membership, Details navigation
  and menu actions. Use existing exhaustive environment wording and the actual guarded deletion route for standalone and
  session-owned hosts. No shortcut, automatic removal or change to the confirmation or scope of deletion.
- Use the same current evidence for disabled Stop and Stop and suspend explanations in the header and row menu
  (`crates/gui/farhelm-gui/src/session_list/availability.rs`). Name the missing sandbox or container. Include standalone
  hosts even though the session-owned helper excludes them. Preserve unresolved lookup and lifecycle precedence,
  eligibility, dispatch guards, plain bulk Stop and confirmation. Extend `offline_stop_parity` in
  `session_list/environment_tests.rs` under the GUI source root, including evidence withdrawn within one phase. Restore
  the normal offline explanation then.
- Settle the obsolete slow session Delete notice and remaining-session count when the current environment is confirmed
  gone, even with a retained session. Check `deleting_or_gone` and its consumers in
  `crates/gui/farhelm-gui/src/session_list/environment.rs`, `environment_delete.rs` and `delete_notice.rs` there. Cover
  the push arriving before and after the reply. Preserve unrelated cleanup notices and existing retention for
  inconclusive status, disconnection, suspension and pending creation.
- Cover standalone and session-owned Tensorlake and session-owned Podman, first evidence during active retries, probes,
  withdrawn evidence, wrong key, outstanding create, failed status check, stopped container, healthy recovery and stale
  result after replacement. Check both surfaces with details off, unchanged retry timing, attention navigation and
  Delete confirmation including cancellation. Keep the seven-attempt test. Update `session_pane/unavailable.rs` and
  `session_pane/unavailable_tests.rs` comments quoting the helm's remedy to cite R-08DR0 and R-WHJ9X while retaining the
  purpose of the assertion. Apply the host spec edits below and close or narrow
  `review_feedback_queue/deleted-environment-reads-as-retrying.md`. The separate reconnecting host's whole-environment
  Delete question is outside this change.
- Do not encode old incompatible versions in tests. Exercise omitted and additive field shapes within one compatible
  protocol. In the last code PR remove the exact TODO above. In each PR check the affected GUI scenes and goldens,
  focused protocol serialization and owner tests, and one end-to-end path from each source to the displayed state. Use
  existing fixtures without live accounts. Follow `review_feedback_queue/AGENTS.md` for every covered item.

## Running the goal

First verify the nearest Git worktree or jj workspace containing the session (a .git file counts) has a remote for
`scode/farhelm` on GitHub. On mismatch stop before resume, write nothing, and report that the goal needs a Farhelm
checkout. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claim resolve record
`plan/permanent-refusals-and-missing-hosts` with `cargo xtask records path plan/permanent-refusals-and-missing-hosts`
per `plans/.agents/outside-files.md`, "Files outside the repository". Invoke `agent-resumeable` on the resolved absolute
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
skill with `realpath`. Use `farhelm-plan-permanent-refusals-and-missing-hosts-watchdog.json` in the parent directory of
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

Use `jjstack` for a linear stack of small draft PRs. Keep the tests and spec edits with the behavior in each PR. Use
`plan/permanent-refusals-and-missing-hosts/<nn>-<short-name>` from step 6's `main@origin` or this plan's own resumed
stack only. Stay on that base through delivery. Restructure corrections into their owning PRs including earlier runs.
Verify the claim and push records before each bookmark per step 9. Never mark ready or merge. Only queue commands move
state. Never edit `plans/`, `website/src/content/docs/` or `scripts/docs-shots/`. Remove the named TODO in the last code
PR. Remove or narrow any covered `review_feedback_queue/` item in the fixing PR.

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

- R-0GZCQ and R-6GBV1 require understandable, actionable failure text that hides internal components.
- R-AF6SM, R-KMQPJ, R-GHG95, R-BHMV9, R-62WE3 and R-Y8JWQ govern handshake and compatibility. Prove toleration and
  harmless omission by old readers and writers before keeping the protocol version. Apply the version policy if a change
  breaks compatibility.
- R-PSX9S, R-2VD3M, R-M6373, R-NVPBC and R-MSPRF keep detach and upgrade outcomes distinct.
- R-GTBE3, R-FCWQN, R-F6GJV, R-QX3VH, R-X2Z4P, R-13JEK and R-48NJ4 preserve separate streams, retry timing and
  visibility, recovery and unreadable-stream limits.
- R-QT6HH, R-BGYHC, R-CQ5K5, R-HCKBW, R-ZE9PQ and R-A70GF preserve stalls, displacement, atomic ownership, prompt
  evidence and no automatic resend.
- R-HADPJ, R-HVSQB, R-NNGTQ, R-FYA95 and R-JTD92 preserve refusals and deletion safeguards for unreadable or
  unattributed sessions.
- R-WHJ9X, R-58N4A, R-ZW3YM, R-S4T8H and R-CZFGC preserve host and recovery card priority, inert surfaces, return and
  background behavior.
- R-BPR6W, R-MB905, R-7KD19, R-K6QAM, R-98BXK, R-689P5 and R-W601X distinguish authoritative status from uncertainty and
  protect pending creation.
- R-QPEP8, R-Y54PP, R-542A7, R-DG7E9 and R-SKZ9H preserve host state, refusal priority and the existing reconnect
  ladder.
- R-MYHGM, R-PQK43, R-9Z36J, R-EQYJ5 and R-QSNZS preserve attention membership, work in progress and Details.
- R-48XTJ preserves provider boundaries. Keep all existing destructive consent and identity guards.

- Route by full session and viewer identity. Keep relays opaque and attach advice separate from other errors. R-4DZA6,
  R-G31KT, R-85V5V, R-SCV1R, R-9J13N, R-15NM7, R-B37QE, R-8K281, R-CMWST, R-YFS7C.
- Use the current invalidation feed, diagnostics and host ladder. R-3FF5Q, R-Q2CWP, R-GZX6D, R-H3RQE, R-9AFPY, R-CMWQX,
  R-RACCN, R-VDBMV, R-AGKEP, R-DRFP1, R-HJNNB.
- Respect frozen states, evidence precedence, lifecycle holds and cached rows. R-MX1T3, R-K0SBY, R-PGBW2, R-FNM4N,
  R-AXV8P, R-NEN0F, R-JWFRY, R-8E8QE, R-72Z0W, R-SD8RV, R-5P8XB, R-NJ35R, R-JM5AR, R-E8182, R-TYBE0, R-9WKD8.
- Use existing provider policy, billing classification and supported ownership forms. R-JXS9S, R-JKZVP, R-BJG4Y,
  R-3RFY3, R-JXX48, R-43KJ4, R-YVY2M, R-0GR9Q, R-H9ZJQ, R-C2J4H, R-6A9D5, R-T7Y68, R-PKRT6.
- Keep place and account proof, known key, identity and create reconciliation. R-Z0E1E, R-STGYN, R-1JPG5, R-5AQEC,
  R-M94MJ, R-PZCF1, R-F96FM, R-A9HEB, R-BXTG1, R-06KMW, R-10Y8Q, R-2GEDF, R-SQ526, R-RHMWC.
- Retain provider budgets, ownership priority, existing cleanup, confirmation and agent limits. R-YZ5FS, R-W1SVV,
  R-5BZGG, R-Z8CBT, R-EGQGR, R-JGN2F, R-Y79SG, R-HMJBJ, R-6JWHW, R-ZSN74, R-V61JM, R-8ZHNE, R-9953G, R-XTYXT, R-48K13,
  R-4S0RT, R-N6RSX, R-7S8S4, R-9EWET, R-R1PFW.
- Support compatible mixed builds and refuse skew at hello. Test additive fields within one version only. R-0776A,
  R-7H7DZ, R-HECB1, R-JS9B1, R-5V0X2.
- Keep sessions running across service restarts. Preserve interrupted recovery, update and credential restrictions.
  R-5519D, R-4EKRW, R-5CS5T, R-2DFP2, R-G8EEG, R-WPGZ2.
- Preserve running session compatibility, host formats, replay and private state. R-A2BX8, R-SNEXS, R-66XZH, R-906SP,
  R-57NB0, R-F9ZKP, R-X6EM7, R-D5JYH.
- Keep stream health, seat and stall handling, replay and shell-neutral wording. R-X38E6, R-H9Y9G, R-7BF1B, R-6F2BJ,
  R-A2QJ0, R-4KZ61, R-PG5C8, R-7VNHE, R-6PA0Z.
- Retain last-known status, Delete scope, existing confirmation, viewer outcomes and notices. R-AW509, R-XV0HA, R-4WW0S,
  R-K3WPG, R-PAD9D, R-69EG5, R-FKDYP, R-GSDNM.
- Keep management waits off attach and preserve Update eligibility. R-N7GHQ, R-R9RPJ, R-1QVQG, R-AHFM9, R-09A25,
  R-V0PFN, R-39HEM.
- Retain hello, lease scope, validation before takeover, catch-up and input warnings. R-3SF5E, R-R9QBW, R-QRXHP,
  R-VRJGZ, R-Z875H, R-M37BD, R-CR6XP.
- Preserve typed readoption, directory safety, uncertain input and process identity. R-ESHTV, R-NFG8B, R-9Q4QD, R-9K9QQ,
  R-PXT0D, R-NJAEC, R-4ZJMK.
- Keep unavailable placeholders, tab coverage, takeover and status precedence. R-6EKEX, R-06A3M, R-WQRM7, R-KW9AD,
  R-N72GW, R-N0Z5E, R-KS6WW.
- Preserve checkpoint readability, viewer replacement and authoritative lifecycle facts. R-AE47K, R-05KGH, R-1PMHJ,
  R-BQ832, R-NMG3V, R-CF6Z6, R-Q4M6Z.
- Retain terminal and direct-agent Delete guards, failed-run checks and unknown status. R-FECXS, R-M9NRD, R-EEMBV,
  R-DMQQK, R-JGQCF, R-1P2ZG, R-6BWN3, R-2VW0Z, R-PR742.
- Keep setup and Update restrictions, skew and pushed host state. R-K13E4, R-C4QBW, R-WP8W5, R-36WYV, R-SHJD9.
- Keep host collection order, keys and timing. A failed read cannot prove absence. R-ZE775, R-DZ3NE, R-9V3WW, R-EH422,
  R-YAEY1, R-6XCCZ, R-HV1DK.
- Keep the lease-bearing stream, protocol faults and replay deadlines separate from the UI channel. R-QFYPG, R-APDH7,
  R-NBRS5, R-6TMK4, R-5JX22.
- Respect trust boundaries, typed errors, accessible remedies, module boundaries and test isolation. R-R73TB, R-KT45S,
  R-BN9KY, R-PHRDP, R-KJ5VF, R-C3KTG, R-07KG1, R-8F135, R-TPVZ8, R-1CA9Z, R-T2TN6, R-4K6V3, R-8MRC4, R-S6WTM, R-F8C4B,
  R-N05K3, R-T7BJX, R-HSMRA, R-PWNQC.
- Keep restored tabs, focus and retained surfaces consistent with card precedence. R-5H8MK, R-7HFD2, R-Z88Y9, R-P79B4,
  R-2ASCV, R-5Z5D9, R-S63QS, R-PWN9D, R-3VXG8, R-SXBM3, R-RSRBF, R-PKGSY, R-75PZX.
- Keep host names, menus, warning priority, access and diagnostics. R-TNNA4, R-CF9KE, R-X5SGW, R-7M61P, R-K8ZS0,
  R-DCX45, R-NBDPZ, R-3YMM2, R-6KH77, R-9ZQ3Y, R-2CZJV, R-AYWDD, R-XJVWX, R-FAQTN, R-M37S7, R-QC2AG, R-XYM7C.
- Retain ownership checks, provider-specific lifecycle, deletion scope and confirmation. R-07RYQ, R-TVR0D, R-67S0N,
  R-7KPFS, R-BHA03, R-N9C6S, R-95RYK, R-ADKGZ, R-KWVGX, R-8HYVR, R-S51VJ, R-313KE, R-HKQQ0, R-HH78C, R-19PR4, R-0RC7R,
  R-3B3G0, R-0H0EZ, R-27AG8, R-XNR62, R-MSEN9, R-9BG71, R-CR7XB, R-KZ5JW, R-HXPNJ.
- Keep prompt recovery, stream isolation and existing transcript and focus behavior. R-GB343, R-P2FZ3, R-0STE1, R-3WY57,
  R-0HQSX, R-VVYHG, R-N40W8, R-YC4WY, R-QHC43, R-40VYY, R-K1HWE, R-51AQN, R-HTCR3, R-PT9X1, R-KD04V, R-D7EJM, R-R6TZG,
  R-AMCX3, R-RVVD7, R-4PAGG, R-W4PPP, R-WZMRH, R-A84PB, R-MGAHC, R-QN2WF.
- Release unnecessary animation handles and reuse the existing host evidence and diagnostics. R-VBSGD, R-1WSEW, R-08Z5Q,
  R-5939G, R-P529B, R-YHQG8, R-XNP4W, R-S3PJN, R-PQZHY, R-H800G, R-NY4Y2, R-3WZXD, R-QMF7T, R-ER0B2, R-JHRV0, R-Q9DND.
- Keep identity, ownership, setup, lifecycle and suspension precedence. R-1DB87, R-8E43S, R-HHDYN, R-198J4, R-Q7DTF,
  R-NA0CR, R-6ZWQB, R-MQH4Q, R-HBM0E, R-6HA0W, R-8AHAF.
- Preserve resource identity, key reach, compatible types and escaped messages. R-8HBF7, R-C01GH, R-VD530, R-F9GHF,
  R-9JJ4R, R-TDZ5G, R-9W3V3, R-BVBT7, R-DMA03, R-PDTPC, R-SRMYE, R-K156Q, R-6E0GJ, R-5MTN3, R-1RGP7, R-NJES0.
- Retain setup, admission, ownership and all deletion guards. R-45WQF, R-E8CPJ, R-A0W0N, R-708AY, R-S1AE1, R-7EY82,
  R-5TXJT, R-A4AXM, R-S6JK2, R-21Z2X, R-CNY1E, R-NE49M, R-CGF1W, R-T5Y4Q, R-KDK57, R-HE8FA.
- Clear only obsolete Delete notices. Preserve failed cleanup and state coherence. R-1CJK0, R-V1F7P, R-NZZMZ, R-DVKFK,
  R-GF2WF, R-0Z07M, R-AJ1SR, R-7MKHY, R-BNK7N, R-4TF9J, R-VX6TW, R-NCM7A.
- Keep escaped reasons, direct-agent lifecycle, adoption, failed-run and tab guards. R-V21EK, R-XBJDM, R-399SH, R-RRTQ6,
  R-6A50T, R-7GRHV, R-BDDCN, R-8F034.
- Preserve recovery, consent, Update availability, attention and reset. R-6BT3F, R-CZ0W6, R-W0R12, R-DZJJT, R-QPZ8A,
  R-HZP4G, R-936S3, R-PFA82.
- Keep displacement, retained tabs, focus, shortcuts and confirmation guards. R-XSEK7, R-1S5V7, R-H8XBP, R-W8CDF,
  R-X6VMT, R-F9MX6, R-GWJA3, R-KGT1P, R-DKAHM, R-M0DN7, R-J5DDH, R-TQH4R, R-G9KB0, R-YT23K, R-XRNS6.
- Keep running-session compatibility, takeover, attribution, backpressure, error provenance, keyboard and animation
  behavior. R-6TQQR, R-N3SAM, R-VTYRT, R-2BWZ4, R-3PDFZ, R-HJEGZ, R-9Z1BY, R-DDPSF, R-2JEE1, R-CYFE7, R-2TZ5M, R-TRBNN,
  R-6JJR1, R-J71VR, R-8GH0R, R-4QMTF, R-8AQQD.

- R-STXSN — Preserve product authority and reconcile lasting decisions with detailed contracts.
- R-MA1F7 — Keep the new evidence independent of load-bearing missing-terminal and status semantics.
- R-59V36, R-24ZQS — Preserve the pushed host collection and separate terminal transport.
- R-D243J, R-NK265, R-6QE7B — Retain canonical command construction and target validation.
- R-C8037, R-E8PAW — Bind results and remedies to the correct host entry.
- R-D8EV6, R-HXE7S, R-0FJN8 — Leave stream selection, payloads and stalls unchanged.
- R-MG4R6, R-W3HK1, R-QEZRK — Keep initial attach refusal separate from live direct-agent input and replay.
- R-AXJCJ — Give actionable advice through existing Farhelm controls and preserve shared action state.
- R-569FE, R-CZJE4 — Treat remote text as untrusted and preserve host isolation.
- R-Y6P3D — Preserve attention membership, Details navigation and dismissal scope.
- R-J1X1F — Treat wording changes as attention changes while preserving progress-tick exceptions.
- R-A3JGM, R-15A3P, R-W45YC, R-B6TC1, R-TSR6T, R-CCWQD — Keep existing version labels and actual Update availability.

- R-S2AWK, R-Y06B7, R-D81RN, R-VVQ91, R-DA25B — Keep the machine, the session’s owning supervisor and the provider
  resource distinct.
- R-RZCKS, R-CD77R, R-6P0SX, R-KNJ10 — Keep full identities, stale detail and refusals of operations on disconnected
  hosts.
- R-2K0SM, R-8G6T1, R-D77PC, R-6Y9YG — Publish changed evidence on the existing feed, retaining the current binding,
  diagnosis, deadlines and cadence.
- R-R1GH5, R-GNCXH — Keep names, phase visibility, accessible stale causes, warnings, diagnostics and existing
  membership.
- R-GBQN7 — Keep one provider status source, exhaustive decisions, billing, lifecycle and separate unanswered-status
  policy.
- R-PPSYS, R-W163T, R-Q0BDK — Require conclusive evidence under the existing place and account checks, preserving legacy
  semantics and diagnostic protections.
- R-VH3G7, R-KGFF1, R-7JSGJ, R-D7QJJ, R-GD1VE, R-HMYCS, R-DMMTA — Preserve saved-ID and key reach, create
  reconciliation, row-before-resource ordering and the no-dial gate.
- R-YYZ4M — Keep status budgets, admitted fallback dialing, setup restrictions, ownership priority and suspension
  controls.
- R-6EA17, R-MGMZY, R-3575J, R-A7P8K, R-44QNG, R-FEHMM, R-7X291, R-QPNYR, R-1R701 — Retain confirmation, destruction
  evidence, late results, protected snapshots and the separate consent to forget.
- R-QNERE, R-39JPZ — Preserve ordinary host management and the existing launch, suspension and recovery limits.
- R-T9JPD, R-ADJTZ, R-9DAVH, R-6T8VQ — Retire obsolete notices and counts only on sufficient evidence. Preserve session
  versus whole-environment consent and failed cleanup.
- R-Y6BQB, R-H806G, R-S3KVR, R-92SCR, R-F3K7T, R-7D4YH, R-C5RDQ, R-PSNSB — Keep agent authority, stored state and tunnel
  lifetimes unchanged.
- R-6V03Q — Keep host identity, connection phase, billing evidence, diagnostics and local remedies.
- R-X9NQB — Preserve membership, warnings, priority, focus, dismissal and actual Update eligibility.
- R-M9ES0, R-RXT95 — Use shared evidence and shared action availability. Keep failed-run guards and Delete notice scope.
- R-VJVZW, R-MJRF6, R-BNSTJ, R-6BR2C — Preserve positive absence evidence, legacy handling, launch and deletion
  outcomes, suspension, recovery and retirement.
- R-FYHV7, R-3QQC4 — Keep existing action scopes, guards, confirmation and result lifetimes.
- R-AN2WP — Keep providers out of supervisors, existing API access limits, escaped host text and current transports.
- R-01W00, R-4J7VJ, R-DQXPF, R-SWD0C — Retain readable causes, quiet retries, keyboard access and safe confirmation
  focus.
- R-4J40Y — Preserve keyed pushes, ordering, failed-read behavior, attachments and reset ownership.
- R-6A4K7 — Keep the wire boundary, shared GUI owners, deterministic scheduling and observable redraws.
- R-TNCXY — compatible mixed builds, greeting-only skew and unchanged ownership.
- R-RGH57, R-X1JQC — survival, authoritative uncertainty and intentional recovery.
- R-S1K6J, R-25MYT, R-X59H1 — ownership, stalls, displacement and existing recovery regimes.
- R-PG6P2, R-4B8XT, R-MHG07 — connection isolation, pre-takeover validation and established-stream outcomes.
- R-HQRVS, R-AYC5X, R-GC6C3, R-KQHJK — directory and process safety, typed evidence, input loss and stream selection.
- R-YDVED — placeholder and tab behavior, automatic rechecking and safe takeover.
- R-KMFRF, R-BYFGV — chat attachment consistency, checkpoint compatibility and cause-specific lifecycle advice.
- R-2ABHP, R-0HSCX — deletion eligibility, tab coverage and teardown safeguards.
- R-WXT75, R-KFY6N — responsiveness and actual Update eligibility.
- R-NDD3T, R-2FVZK, R-A2A3P, R-3RDST, R-Q8MNT — host-state separation, last-known evidence and accessible status.
- R-GDF5Z, R-CP3RF, R-BBMQG, R-5ZTSZ, R-NGMQG — consent, cleanup evidence and failed-Delete outcomes.
- R-3XDE5, R-C5FE4 — preserve recovery eligibility and mounted or parked surfaces.
- R-43P5B — animation ownership and independent informational clocks.
- R-C8CWB, R-H82M3 — Keep confirmation, cleanup proof, session membership authority and agent restrictions independent
  of presentation.
- R-5T0NE, R-068V0 — Retire only obsolete display state. Preserve actual cleanup and failure notices.
- R-B3HPR — Keep the rail and attention list consistent while preserving their membership, priority and shared controls.
- R-E2H8W, R-97RYH — Preserve ordered reports, independent stream recovery, reset and seat semantics.
- R-NX2GG — Preserve shown targets, early-input guards and consent.
- R-4YDQ4, R-9X5HR, R-44NN4 — Keep stale sessions and their accessible cause without inventing a rail entry or altering
  membership and counts.
- R-FPE95, R-12H9H — Preserve virtualized accessibility, effective waiting and raw lifecycle guards.

- R-S6GA7, R-CWTPV, R-PKF9T, R-6DMQT, R-7NVTN — existing operation ownership, connection authority and permitted
  cleanup.
- R-GQR9N — preserve machine, session, process and provider distinctions.
- R-EF0DR — actionable remedies and identical action state.
- R-S4PS3, R-2N1JJ, R-7RVP9, R-X654M — preserve trust, isolation, operational evidence and connections.
- R-RTG00 — existing feed, target validation, action bodies and manual shell-tab retry.
- R-6338B — private socket directories and permanent host behavior.
- R-4QTDA — permanent snapshot readers and safe refusal.
- R-14YW2 — Keep ambiguous creates and unfinished installation separate from established loss.
- R-H1KS5 — Publish changed observations on the existing feed against the current actor and entry.
- R-83Z5B, R-V1338 — Keep cached sessions, accessible causes, marks and host membership.
- R-5Y41Z, R-JNWNQ, R-RY01J, R-KS7NC, R-87FAP, R-7VQSH, R-YRP81, R-WC0FH, R-H0WDZ, R-B2QVC — Preserve Stop eligibility,
  descriptions, guards and bulk scope.
- R-E0MQN — Retire obsolete session notices and counts without suppressing actual failures.
- R-25VX6, R-8KXJG, R-ZAA63, R-7GYHB — Preserve consent, seal authority, membership and destruction evidence.
- R-PEHDG — Preserve protected snapshots, holds, cleanup and separate forgetting consent.
- R-43VDK — retain store authority and notification, reset ownership and same-build desktop behavior.
- R-S1W5K, R-V5YFE, R-5W1TM — Preserve placeholder semantics, retry eligibility, backoff, generation and tab guards.
- R-FVDZW — Preserve deletion consent, pending work, cleanup failures and independent notices.
- R-HE14H, R-QNYE5 — Preserve creation and setup gates, lifecycle precedence, membership and unrelated notice lifetimes.
- R-ATSYP, R-3VV6W — Preserve chat focus and stream recovery.
- R-BQP53 — retained surfaces, prompt recovery, fault handling and local remedies.
- R-13RXQ, R-S9E1X — Preserve phase visibility alongside absence, identity, billing, diagnostics, warnings and the app’s
  local remedy.
- R-6SPBZ, R-236HN, R-8VXDR, R-7PNC1, R-TK8NV, R-DKCFE — Keep existing membership, ordering, active work, priority,
  cues, navigation and menu invalidation.
- R-45V35, R-E05H7 — Preserve real Update eligibility and ordinary confirmation layout.
- R-MQ0PF, R-SH1ET — Preserve stale membership, accessible cause, status authority and filtered selection.
- R-8SQ2T — Preserve status precedence, checkpoint compatibility, viewer ownership, prompt accounting and parked
  conversations.
- R-1ASHS, R-51X61, R-4NHYT — Preserve stream-local models, fault limits, operation lifetime, focus and stale-result
  rejection.

- R-CQRM0, R-X5DJ0, R-HQCDG — preserve version-age and Update policy.
- R-TM18F — preserve target identity and the existing Stop and Delete guards.
- R-039HR — retain actionable, consistent remedies and safe path handling.
- R-66SF7, R-VS22Y, R-8XAMB — Preserve outcome uncertainty, variant diagnostics and existing unaudited paths.
- R-VQKYV — Preserve full identities.
- R-14BD4 — Retain suspended rows.
- R-PBV73, R-FP9RZ, R-TD045 — Keep aliases, host naming and diagnostic secrecy intact.
- R-9V9W1 — Keep the existing host label.
- R-GEPV5, R-F6ZZ7, R-GMSJ7 — Retain seal and unreachable bulk Delete safeguards.
- R-2805S — Close a session or host menu whose item text changes, including a changed disabled explanation. Reject a
  press against the changed menu. Preserve the marked-menu exceptions and attention-list invalidation.
- R-ZQ9X6 — Keep focus and anchored menus associated with their original session.
- R-2J825 — A focus race never authorizes an unintended command.
- R-ZQQ17 — Disconnected surfaces still visibly refuse file-upload paste.
- R-EDBS2 — Keep attachment failures visible and preserve their announcement and notice behavior under a dimmed surface.
- R-DYVZK — Preserve existing interruption reporting and the evidence required to establish actual removal.
- R-Q9K79 — Keep matching identity, known-key evidence, create reconciliation, installation admission and billing
  independent.
- R-8HXRD — Preserve suspension and stopped-state behavior, progress and existing action eligibility.
- R-D683N, R-SKATX — Keep Stop distinctions and retired-session restrictions.
- R-0BN45 — Preserve attachment, recovery and card priority, inert retained surfaces, last-known evidence, retry timing,
  single-session availability and consent.
- R-Q4HRN — Preserve phase and identity, existing host controls, diagnostics, warnings, billing, accessible status and
  confirmation layout.
- R-H9CKS — Preserve eligibility, membership, ordering, attention cues, Details navigation, dismissal and menu
  invalidation.
- R-ZE16Y, R-4KYSS — Keep ownership precedence over sign-in and reject lifecycle actions without ownership.

### Must change

The maintainer approved the behavior through the two council recommendations above. These local edits follow from that
decision. None has separately approved wording. Change only the quoted clauses, retaining intervening changes by the
prerequisite, and align summary and detail together.

1. PR 1, `CONTRACT/session-view.md`, R-48MNQ. Current “Session unavailable — reconnecting” and “When the last attempt
   was refused with a reason, whether the host or the helm gave it, the card also shows that reason while the retries go
   on.” New “A refused terminal or chat attach shows the latest reason if supplied. When the host explicitly reports
   that waiting cannot help, show Session unavailable without a spinner or promise of reconnection, explain the cause
   and give only applicable advice, including when to update Farhelm on that host or delete the session. Describe other
   retries without guaranteeing success. Only where the existing policy retries, keep the retry phase visible, Reconnect
   now and automatic recovery after repair. The next result replaces or clears the refusal. Lasting refusals include an
   unsafe folder that Farhelm will keep checking but cannot repair. Shell tabs retain their manual-only exception
   (R-2VD3M).” Keep the ordinary dropped-stream heading and exceptions.
2. PR 1, `crates/farhelm-proto/CONTRACT.md`, no current rule for permanence. Add “The supervisor explicitly marks
   initial terminal or chat Unavailable attach refusals when waiting alone cannot help. The optional indication and
   reason describe the same refusal. Omission or false provides no evidence of permanence. Preserve the error kind and
   all permissions.” In `crates/farhelm-proto/src/gui_api/CONTRACT.md`, also no current rule, add “The helm forwards the
   lasting indication on every such initial Unavailable refusal, only from the corresponding supervisor reply, with that
   reason, on the existing other notice. Absence or false is unclassified. It changes presentation only, never retry
   policy (including R-2VD3M).”
3. PR 1, `crates/farhelm-helm-client/CONTRACT.md`, R-GRV1B. Current “the reason if the last attempt was refused with
   one.” New “the reason and any explicit indication that waiting cannot help if the last attempt was refused with a
   reason. Keep both through the next wait and attempt, replacing or clearing them together on its result. An unmarked
   refusal clears any earlier indication.”
4. PR 1, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, R-F20D9. Current “The reconnect card holds its spinner
   instead, never both at once.” New “The reconnect card holds its spinner instead, never both at once. For a lasting
   refusal (R-48MNQ) it holds neither and draws no spinner even under reduced motion.”
5. PR 1, `crates/farhelm-supervisor/src/grid/CONTRACT.md`, R-YP71A. Current “with a message saying whether re-adoption
   can make it attachable or only a supervisor restart.” Replace the whole summary with “Refuse an attach to an
   unreadable terminal before takeover as Unavailable. Explain in user terms whether waiting can help. Mark lasting
   refusals explicitly, describe what can help for that cause and never advise a supervisor restart.” Keep the detail
   that automatic readoption does not retry nonpassing causes until the supervisor restarts, without implying restart
   cures them.
6. PR 2, `CONTRACT/session-view.md`, R-08DR0. Current “A session on an unreachable host shows one calm accent card
   naming the cause, with the helm's remedy and smaller diagnostics beneath it.” Replace “the helm's remedy” with “the
   applicable remedy” to preserve local wording under R-PJQMQ. Add “When the provider confirms the sandbox or container
   is gone on the ordinary connection ladder, the session card and Hosts row (even folded) lead with deleting the
   missing host, without a spinner or reconnect promise, even during connection attempts. Make no claim the session
   still runs. Clear stale advice when the evidence changes. Keep confirmation and current ownership, sign-in, setup and
   lifecycle precedence. Uncertain access, outages and pending creation do not establish absence. Keep ordinary retries
   and their presentation on the ordinary ladder, retaining any applicable setup or access remedy.”
7. PR 2, `CONTRACT/hosts-ui.md`, R-JPHQX. Current “Unreachable (worded **Unreachable, retrying**)”. New “Unreachable
   (worded **Unreachable, retrying** except that confirmed absence names the missing sandbox or container and points to
   deleting the host in Hosts, R-08DR0). While Connecting, include the same cause and advice on an otherwise applicable
   problem row, retaining the other warning, Details and progress precedence. Connecting alone still gets no row
   (R-9Z36J).”
8. PR 2, `crates/farhelm-proto/src/gui_api/CONTRACT.md`, no current rule. Add “The environment host view indicates
   confirmed absence only for current, conclusive provider evidence about that environment. A superseding result that no
   longer establishes absence or a change of binding clears the indication even within the same phase. Missing or false
   establishes nothing. This grants no deletion authority.”

9. PR 1, `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`, R-HVSQB. Clarify the summary and
   detail together, preserving R-WQRM7 and the existing retry policy. Current “A handle whose reason will not pass on
   its own is not retried, and a failed try's new reason can stop the retries.” New “Do not retry adoption for a reason
   that rules out another attempt in this supervisor, including another protocol version, snapshot format or tag, an
   unreadable launch record or a replacement process. A failed try’s new reason can stop retries. Keep rechecking a
   known socket whose directory could not be scanned, even when fixing the directory needs intervention (R-WQRM7).”
   Current detail “Such reasons are another protocol version, snapshot format or tag, or a launch record that cannot be
   read. A failed try leaves a placeholder with its new reason.” New detail “Reasons that stop retries include another
   protocol version, snapshot format or tag, an unreadable launch record and a different process answering for an
   adopted terminal (R-NJAEC). A failed try leaves a placeholder with its new reason. A refused socket directory alone
   does not stop retries of a known socket (R-WQRM7).” This changes no retry decision.

In PR 1 also fix routing in `CONTRACT/index.md`. No current narrow trigger opens the nonpassing readoption rules for a
change to refusal classification alone. Add a terminal attach refusal trigger on
`crates/farhelm-supervisor/src/service/handlers.rs` and `crates/farhelm-supervisor/src/hosts/terminal.rs` opening
`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`. Ask whether the distinction between a terminal
that Farhelm will keep checking and one that needs a new adoption attempt remains true, independently of advice. Verify
R-HVSQB, R-NN9S9 and R-DK22X route from each on its own. This mechanical repair requires no new decision.

Record the two adopted council decisions against the affected rules in `spec-lore/HISTORY.md`, retaining existing
decisions. In each PR check history first, record lasting decisions and references per R-SMCM7, R-F64VS and R-4DGJ9, and
keep summaries conservative per R-765KA. Verify each routing edge separately. Retain the prerequisite's narrow R-48MNQ
pins, adding any missing ones in `crates/farhelm-supervisor/src/service/CONTRACT.md`,
`crates/farhelm-supervisor/src/grid/CONTRACT.md`, `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`
and `crates/farhelm-helm/src/client/CONTRACT.md` in PR 1. Include `crates/farhelm-supervisor/src/hosts/CONTRACT.md` and
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` in this `implements_rules` check. Ensure the pin is
present in both. Verify `hosts/registry.rs`, `hosts/dir.rs` and `service/core/host_tabs.rs` each route R-48MNQ
independently. In PR 2 pin R-08DR0 in `crates/farhelm-helm/src/manager/CONTRACT.md`,
`crates/farhelm-helm/src/environment/CONTRACT.md` and `crates/farhelm-helm/src/tensorlake/CONTRACT.md`. Check equivalent
missing pins on affected consumers where they implement that specific promise. Verify shared participants, owners
including mixed-directory tests, dependencies, product implementers, callers and website mappings. Update enforcement
references with tests. Keep comments local and cite external obligations.

### Concerns

- R-3BX7G and peer-visible messages — yes. Check `crates/farhelm-proto/CONTRACT.md`, its grid, direct-agent, launch and
  GUI API contracts, `crates/SHARED/agent-relay.md`, `crates/SHARED/agent-credentials.md`,
  `CONTRACT/durability-and-upgrades.md`, the helm sessions contract and GUI direct-agent CONTRACT and INTERNALS. Update
  affected public types, callers and pinned fixtures together. No grid payload changes.
- R-QMPWJ — no newly rejected old data or moved path. An older running session can trigger the same refusal. Cross-check
  `SHARED/running-sessions.md`, the terminal-host, agent-host and supervisor direct_agent contracts and durability part.
  No change to adoption, checkpoint interpretation, restart survival or requirements on live processes.
- R-6D400 — no terminal-host or agent-host frame change. R-ZM4W8 — no persisted format or default changes. R-C5698 and
  R-RDJKN — no installation, updater, bundle, site or web change.
- No CLI, terminal contents, new connection, credential, trust, permission or destructive action changes. No new shared
  provider or harness branches. The checks above use existing wire routing and explicit narrow pins for presentation.

## Release note

No release note now; ask during the release.
