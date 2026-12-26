# Say when a launch or restart might have gone through

## Request and settled scope

From `TODO.md`, “Plan follow-ups”.

> - **Say when a launch or restart might have gone through.** Carry the distinction between a lost reply after dispatch
>   and a definite refusal through to both the launcher and the notification after switching sessions (R-Q8HQG).
>   - If **Restart with…** loses the reply, say the agent may already have restarted and to check the session once the
>     host is back. Check plain Restart too. The 20-second wait in `late-action-bell-notifications` doesn't cover a
>     connection that drops sooner.
>   - If a new sandbox or container launch loses the reply and cleanup fails, report both uncertainties. The session may
>     have started. Say what cleanup failed and direct the user to check Hosts before deleting or launching again. Don't
>     assume the environment is still running (R-S8H3A, R-JT4JY).
>
>   From plan `launch-answers-tell-the-truth`.

Wait for `late-action-bell-notifications.md` to land. It owns late outcomes, notification delivery and the reply
boundary this work extends. Re-read its landed rules and helpers. The maintainer adopted Q2 and Q4 of
`product-council/decisions/2026-12-25-launch-answers-tell-the-truth-review.md`, and confirmed that a waiting agent on an
approved sandbox or container launch whose session-create reply is lost and cleanup fails receives `Timeout` with the
complete reason and check-before-retrying remedy under R-MBTTZ and R-66SF7. Leave Q8's tentative successful-cleanup and
slow Replace changes out.

## Implementation and acceptance

1. Trace plain Restart and Restart with from the helm's sessions.rs through the supervisor client and the GUI's launcher
   and session list. Reuse the landed distinction between not sent, authoritative refusal, still waiting at 20 seconds
   and a sent request with no usable answer. Preserve it before error formatting, including a disconnect before 20
   seconds. Preserve the typed post-dispatch failure at the Restart call. Keep the agent relay's classification and the
   REST error status. Carry a distinct helm-only signal for a Restart sent without a usable answer through the UI
   channel, adding a marker if the landed prerequisite has none for this case. Reserve `HostReplyBound` for the helm's
   own deadline. A supervisor's explicit refusal, including its own timeout, never gets the lost-answer signal. Update
   the marker declaration, mapping, contract and tests together. In sessions.rs distinguish the mutating send from any
   preliminary lookup. As in mark_unanswered_create, catch an interrupted send as well as an unusable answer. Keep
   status 500 (Internal) and add RestartUnconfirmed to HelmMarker, its header and ALL in farhelm-proto, with http_error
   in the helm and the GUI consumer updated together. Never infer dispatch from message text, retry, or claim that an
   agent definitely stopped. Keep server-owned completion and the distinct partial successes of Replace.
2. Remove `review_feedback_queue/launch-lost-host-answer-says-not-launched.md` and its index entry in the Restart fix.
   At the launcher action and in the notice after switching away, say the agent may already have restarted and to check
   the session once the host is back. Check and correct the same loss in plain Restart where needed. Keep the intended
   session and host, actionable reason and any definite warning. Preserve definite errors, focus, accessible alert
   placement, live progress and late settlement. Reuse the existing notice paths without a second notification for the
   same outcome.
3. In `crates/farhelm-helm/src/sessions/sandbox.rs` follow the initial create through provisioning/tensorlake_add.rs and
   both providers' cleanup into environment/mod.rs and the retained run. Preserve the typed loss from
   create_session_request before formatting. A failed preview is not a lost create. When a dispatched create has no
   usable reply and cleanup fails, send one complete message saying the session may have started, identifying what
   cleanup failed and why, and directing the user to check Hosts before deleting or launching again. Set outcome_unknown
   on the retained run, update the field comment in farhelm-proto/src/provisioning.rs and preserve the full reason in
   the failed step, waiter, run and switched-away notice. Use the provider formatter launch_left_behind and direct
   inspection first even if the cleanup message already names a button. Never assert the environment still exists.
   Preserve that whole message both beside Launch and after switching away. Preserve R-6Y7V6. For a waiting agent the
   task currently drops the transport cause in refused(message) and the agent gets Internal. As confirmed by the
   maintainer, preserve the typed cause through the waiter to transport_outcome for this combined failure. Return
   Timeout with the complete reason and check-before-retrying remedy, under the existing frame and CLI limits. Preserve
   every other classification and the GUI’s 202. Do not persist a new agent bell notice for failed cleanup. Carry the
   message via Returned::notice and WaitingLaunch even for unnamed forms. Preserve newest-form identity and count when
   reopening. Preserve the distinct panic and missing-run paths. Keep confirmed cleanup, confirmed create, pre-dispatch
   and definite refusal behavior. Leave deletion authority, ordering, proofs and discovery untouched.
4. Inject early post-send disconnects and unusable answers for both Restart actions, before-send failures, explicit
   refusals and late completion. Assert both destinations, identity, no duplicate or retry and correct clearing. Cross
   identical visible errors with different dispatch states, and distinguish the supervisor's own timeout from the reply
   bound. Keep R-JEEEJ test references accurate if the cleanup test splits. In the environment failure fixtures cross
   both providers with lost versus refused create and failed versus successful cleanup. Include failure after resource
   removal. Verify in-memory run message, retained cleanup details, UI rendering, notice and unchanged deletion targets.
   Test the agent result through AgentOutcome, including the oversized reply fallback. Check serialization and update
   unconditional prefix comments in sandbox.rs, finish_session_launch, both ProvisioningView fields, launcher/launch.rs
   and tests. Cite R-0NTQR. Run focused helm session, provisioning, provider, launcher and session-list tests.

## Execution

First verify that the nearest Git worktree (including a .git file) or jj workspace containing the session directory has
a remote for `scode/farhelm`. On mismatch stop, write nothing, including the log, and report that execution needs a
Farhelm checkout. Never try an enclosing checkout. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the record
`plan/uncertain-launch-and-restart-notices` with `cargo xtask records path plan/uncertain-launch-and-restart-notices`
and immediately invoke `agent-resumeable` with the resolved absolute path to its `log.md`. Start fresh only if absent.
Otherwise read it all, reconcile with GitHub, local state and current Decisions and resume per steps 5–7. Follow
`plans/.agents/outside-files.md`, “Files outside the repository”, “The maintainer's settings” and “When records are
pushed”.

### Resource watchdog

Right after the resume protocol, before delegating anything, resolve the installed `scode-build-goal` skill's
`scripts/watchdog` with `realpath`. Start your own Deno watchdog each session. Keep
`farhelm-plan-uncertain-launch-and-restart-notices-watchdog.json` in the executing checkout's parent directory, outside
the record. Reconcile a fresh earlier heartbeat first. Stop the previous owned monitors by recorded handles or their
sampler by the recorded pid before replacing it. Log handles, directories, delivery method, status and watched paths,
and include running state in handoffs. Ignore callbacks you didn't arm. Stop owned monitors at close.

Use `observe --status <file>` first, then `sample --status <file>` every 60 seconds with a separate `--path` for
checkout, home, system temporary directory, status directory and session scratch. Restart with any new worktree or build
on another filesystem included. Keep default alerts (disk below 5 GiB or a quarter on volumes smaller than 20 GiB, or
below both 10% and 20 GiB, memory including cgroup below both 10% and 4 GiB). Expect repeats after another quarter lost
and a recovery notice.

In Claude Code use paired 30-minute Monitors. Treat every line as a notification, rearm both on expiry or restart,
observer first, then check. An unexpected exit is a failure. In connected interactive Codex use separate
`skillette-codex-wake-on-exit` runs via `skillette`, observer with `--exit-on-event`. Acknowledge exit 10 at turn end,
rearm the observer and check. On STALE stop the hung sampler through its handle, inspect its stdout log for missed
alerts and replace it. Sampler exit is a failure. Stop via TaskStop or wake-on-exit stop as appropriate.

Prove delivery each session before real monitoring on separate scratch statuses with `--interval 5`. Verify ALERT from
`--synthetic-alert`, exit from killing the throwaway sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the probes. For noninteractive Codex, unavailable
callbacks or failed verification log why and sample in the background. Never poll on a timer or rely on exits for live
alerts.

Run `check --status <file>` after arming, on events, before every workload launch including the first on resume and at
returns, PR boundaries and handoffs. Pause launches on shortage, stale or unreadable monitoring, errors, death or
missing Deno. Free only owned gated worktrees and caches, wait for or stop the responsible owned worker, restore
monitoring and require a passing check even after recovery. Log an unrelieved shortage or repeated pre-sample death or
read failure as a blocker. Retry the latter only at a natural boundary.

### Scope and review

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your work to weaker models or lower effort. Consider same-model, same-effort help
for speed without sacrificing quality, isolating concurrent writers in separate worktrees or jj workspaces. Own
integration and all PRs. Use native agents or `scode-harness-shellout` when the required model isn't native. Exempt the
demanded PR reviewer and all checks in `plans/AGENTS.md`, “Sub-agents this file requires”, including resume check,
Blocked and report cold reads, spec review and user-facing text review.

Before a substantial departure or another round of repeated repairs to one component, reassess with a fresh reviewer at
your model and effort. Reuse an adequate checkpoint. Give the request, decisions, outline, constraints, diff, proposed
departure, need, rejected simpler option and a private output path. Use this charter.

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

Keep delegates within the outline. At handoff have them identify unapproved dependencies, checks and unfinished work,
leaving those mechanisms unbuilt. Under `plans/AGENTS.md`, “Unattended means no questions”, ask nothing in conversation,
even optional questions or offers. Decide routine forks, remove needless machinery and log consequential choices and
alternatives immediately as DECISION. Reviews and logs grant no authority. For uncovered scope expansion, weakened
guarantees or omissions continue independent work then block under step 10. Apply later scope reductions to code and
gates. Put observations and possible follow-ups in the report.

### Delivery

Use `jjstack` for small linear draft PRs on step 6's `main@origin` base or this plan's own resumed stack only. Use
`plan/uncertain-launch-and-restart-notices/<nn>-<short-name>`. Keep that base through delivery. Restructure corrections
into their owning PRs, including earlier runs. Check claim and push records per step 9 before every bookmark push. Never
mark ready or merge. Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Leave
`plans/` to the queue script. Never edit `website/src/content/docs/` or `scripts/docs-shots/`. Remove the quoted TODO in
the last code PR. Remove or narrow covered feedback in the fixing PR per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** agent with no author conversation. Give the execution
root, range or bookmark, acceptance criteria, private findings file and applicable test checklist verbatim. Review
correctness, bugs, missed cases, invariants, design fit, simpler alternatives and language idioms. Write findings by
descending severity with file, quoted code, problem and smallest fix. Change nothing else or any VCS state. Resolve
findings before moving on.

Done means every draft PR exists, passes its gate and together they meet acceptance and the latest `## Decisions`, which
override this text. Report delivery and close follow separately under steps 11–12.

## Spec compliance

Run the whole-stack review under `plans/.agents/executing.md`, “Executing one plan”, step 11, then its applicable
wording review. Follow `.agents/spec-compliance-review.md`, “Repeating a review”. Block at step 10 on any unlisted
change needing maintainer approval. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected runtime checks.

### Must honor

- R-JEEEJ, R-S6GA7, R-CWTPV and R-R73TB preserve bounded replies, owned work and typed distinctions.
- R-1ZYR9, R-068V0, R-T383X and R-FYHV7 protect notice delivery and lifetime under the landed prerequisite.
- R-WBB7X, R-DEXZZ and R-6S5D7 keep Replace and Restart effects and confirmation unchanged.
- R-S8H3A, R-JT4JY, R-F4YP1, R-RQ73C, R-S1AE1 and R-KWVGX retain existing cleanup, including possible loss of a started
  agent and discovery of leftovers.
- R-7K6YC, R-HDMPT and R-F49YG keep run retention, panic, disappearance and success distinct.
- R-97TAW, R-PPPBX, R-Y967T, R-EDWSR — accepted work and cleanup survive disconnect.
- R-MBRDM, R-JC44E, R-2SENP — distinguish a bounded wait from a settled transport failure and from accepted background
  work.
- R-CMWST, R-YFS7C, R-WFG7C, R-K9Q1A, R-9972H — keep typed, helm-owned signals and distinct REST and agent error
  mappings.
- R-85V5V, R-Y7NHS, R-T8BX6, R-01V2W — distinguish definite pre-dispatch failures from unusable post-dispatch answers.
- R-86HKJ, R-TD4PH, R-NNPK9 — preserve successful recording, Replace results and existing-environment restart.
- R-0GZCQ, R-KJ5VF, R-BN9KY, R-SD8RV — actionable, consistent, correctly attributed and sanitized explanations.
- R-48XTJ, R-0GR9Q, R-H9ZJQ, R-C2J4H — preserve exhaustive provider decision homes.
- R-HMJBJ, R-QHKRK — retain cleanup authority, locks, proof and possible loss of a started agent.
- R-7EY82, R-EE48X, R-D3VYB, R-BPR6W — retain discovery without inferring machine survival from a host row.
- R-QXVS1, R-5TXJT, R-VMK55, R-5J4XP, R-HMWNP, R-HGDWZ — preserve confirmed creation, existing refusal remedies and
  absence of automatic recovery.
- R-3FF5Q, R-SHJD9, R-ZE775, R-6XCCZ — preserve progress publication and ordering.
- R-VZZNA, R-1QASV, R-V6QWK, R-66SF7, R-MBTTZ, R-VS22Y, R-KC3RE, R-6DFVM — preserve shared operation behavior and
  agent-specific classification and disclosure.
- R-003Z9, R-J2P84, R-6Y7V6, R-4K56R, R-GX2TV — retain agent launch ownership, waiter lifetime and notice eligibility.
- R-N7VQZ, R-87FAP, R-E517W — retain single-session and bulk action boundaries, progress and row-local results.
- R-4NHYT — Preserve typed distinctions across layers and branch on status and markers.
- R-07RYQ, R-XYM7C, R-TD045 — Preserve escaping, redaction and useful operational evidence.
- R-2N1JJ, R-CZJE4 — Keep other hosts and ordinary controls responsive.
- R-07KG1 — Keep GUI access to helm state on the existing API.
- R-ADKGZ, R-778KG, R-0QNVS — Retain the shared sandbox contract, progress and client-independent launch.
- R-ZKWC6 — Preserve initial-launch cleanup, discovery, confirmed-absence proofs and existing containers on restart or
  replacement.
- R-NJQ00, R-RZT7J — Preserve per-session exclusion, switching and source-row results.
- R-V600X, R-19H3A, R-SBZ3E, R-4ANQM — Keep launch validation and restart consent unchanged.
- R-4WWSV, R-GX1XF — Preserve Replace’s progress, refusal and keyless dispatch.
- R-S5F31, R-G2CDR — Keep busy exclusion, waiting drafts, notice grouping and correct reopening.
- R-80E9X, R-AVZ5E, R-E733N, R-T99SW, R-DA72H — Preserve destination, settlement, progress, navigation and success-only
  defaults.
- R-169ME, R-QXVGM, R-84YN8, R-73S9R — Keep the warning beside the action, bounded and keyboard-accessible.
- R-12PKE, R-RH01T, R-ZAP3G, R-397JH, R-QH0VN — Preserve shared launch paths, source guards and definite-unacceptance
  semantics.
- R-8E0C9, R-V4P1S, R-JEQ5E, R-DJG9G, R-57V6P, R-895Y0, R-51X61 — Preserve moved-on handling and focus ownership.
- R-R6TZG, R-AMCX3 — Expose complete warning text and announce newly posted banners.
- R-7KPFS, R-BHA03, R-N9C6S, R-V5WP6 — Carry host text and compose notice sentences through the established escaping
  path.
- R-48FS7, R-M97AP — Use existing notice ownership and presentation.
- R-E2H8W, R-E830M, R-97RYH, R-2N7QS, R-YDC47, R-8BYNK, R-B403W, R-J76YW — Preserve window reset semantics and avoid GUI
  recovery, retry keys or deadlines.
- R-1ASHS, R-6HJWY, R-JXQ38 — Keep operation ownership independent of views and environment outcomes in pushed progress.
- R-08Z5Q, R-1WSEW, R-A8JR4, R-BQP53 — Keep plain Restart’s shared availability and recovery-card behavior.
- R-5Z5D9, R-58N4A, R-TK8NV — No queued restart or automatic Hosts navigation.
- R-K9R36, R-EEEAM — Keep agent CLI contracts stable.
- R-1CA9Z, R-F8C4B, R-T2TN6, R-N05K3, R-T7BJX, R-9CBSD, R-RQX27, R-HSMRA, R-VE9DD — Use the GUI’s established owners and
  automated test harnesses.
- R-SMCM7 — Record the maintainer’s confirmed decisions in history.
- R-F64VS — Preserve confirmed decisions outside the adopted override.
- R-4DGJ9 — Reconcile every affected detailed contract and citation.
- R-Y06B7, R-D81RN — Only the supervisor knows authoritative session state.
- R-6PA0Z — Use session-neutral wording where shells can launch.
- R-VQ08N, R-DEQC2, R-2DHS2 — Preserve creation and reset semantics without automatic replay.
- R-WN0VK, R-158VX — Distinguish refusal before creation from a created session’s later failure.
- R-75ND8, R-3XDE5, R-8NVQA, R-1B2H0, R-2S4A6 — Preserve Restart eligibility, identity and launch intent.
- R-2TAFE — Never assume another Restart is harmless.
- R-ZHVGQ, R-2AHS7 — Preserve validation, confirmation and definitive refusals.
- R-KZ016, R-816JY, R-C0AHZ, R-8G7M0, R-NKQG2 — Preserve known failure consequences and recovery evidence.
- R-N3XXK — Retain shared progress until the reply.
- R-5ET5A — Preserve Replace’s separate create and removal outcomes.
- R-MSM0D — Apply the same reporting distinction to both providers and keep existing environments out of initial-launch
  cleanup.
- R-V1P6N, R-AJH9F, R-N7GHQ, R-1QVQG — Keep busy refusals definite and add no waiting to management-independent paths.
- R-1ZM6T — Keep result ownership independent of views and respect switching and resets.
- R-W070H — Preserve the distinct unwaited agent notice for successful environment removal.
- R-8K281 — Preserve agent error semantics, bounded evidence and REST distinctions.
- R-448M9 — preserve ownership after disconnect.
- R-XVXMX, R-38S1R — retain bounded replies, acceptance and progress publication.
- R-T9M0P, R-56C4C, R-HPPNW — preserve agent and REST semantics.
- R-XTYXT, R-ZSN74, R-PEHDG, R-9FJHP, R-5AQEC, R-PZCF1 — preserve cleanup scope, ordering, proof and possible loss of a
  started session.
- R-PKRT6, R-48K13 — preserve visibility without inferring machine survival.
- R-JKVTF, R-37D2V, R-4GSEC — distinguish preview, admission, confirmed creation, panic and disappearance. Add no
  recovery.
- R-Q0BDK, R-CMWQX, R-NKVFJ, R-JGYNP — retain provider decision homes, bounded diagnostics and warnings.
- R-MYHGM, R-2K9Y4 — preserve existing environments, target identity and action-local results.
- R-RQXKQ — Preserve pre-dispatch refusals.
- R-8J5JV, R-VE4WN — Preserve consent, definitive refusals and recovery evidence.
- R-V9SA6 — Preserve shell-neutral language, creation and retry behavior.
- R-G39MG — Preserve typed replies and ordered progress.
- R-KEW1Q, R-PWMJ4 — Preserve waiter lifetime and notice eligibility.
- R-5MTN3, R-59V36, R-43VDK — shared same-build channel and closed helm-only marker set.
- R-TS3PM — typed settlement, independent work and reset lifetime.
- R-C5FE4 — existing Restart semantics and consent.
- R-0762X — waiting forms, progress and no replay.
- R-K1GXQ, R-QHP63 — distinguish preview, actual dispatch and subsequent failure, using shell-neutral language.
- R-PNXHJ — accessible bounded alerts and complete announcements without focus theft.
- R-85PA5 — escaped host evidence and established notice ownership.
- R-KT45S — preserve authority, actionable errors, trust and typed translation.
- R-J23JK, R-YKTKW — preserve attribution and single-session, bulk and existing-environment behavior.
- R-VC2HW, R-YQABS, R-VG710, R-XMMNT — preserve agent approval, wait, fence and notice eligibility.
- R-9J13N, R-B6P9Y, R-CP674, R-CHFBM, R-E8PAW — preserve routing, recording and Replace outcomes.
- R-898GY — preserve typed markers and authoritative pushed progress.
- R-069ZK, R-GHG95, R-BHMV9, R-62WE3 — preserve frame and supervisor compatibility boundaries.
- R-8X4TX — preserve creation, preview and retry distinctions.
- R-2DFP2 — preserve Restart eligibility, identity, consent and recovery controls.
- R-0P9G7 — preserve known failure consequences and recovery evidence.
- R-AW509, R-XV0HA, R-KAMR0, R-X1JQC — preserve status and session lifetime.
- R-AHFM9 — keep independent work responsive.
- R-QK3AE — preserve diagnostic boundaries, approval and CLI contracts.
- R-7SH56 — preserve provider cleanup, visibility and no automatic restart.
- R-RY5HT, R-H800G, R-RXT95 — preserve typed settlement, operation lifetime and source identity.
- R-PFA82, R-XC6EG — preserve reset behavior and no GUI recovery.
- R-9JKB8 — preserve accessible messages and announcements.
- R-AXJCJ, R-33S1Z, R-KAVJ2, R-FZD2N and R-EQYJ5 preserve source authority and existing lifecycle controls.
- R-7GGBZ, R-45WQF, R-JB4S7 and R-4DZPF preserve notices, environment lifetime and unkeyed launch.
- R-AWNXH, R-4TE2D, R-MZC01, R-A2BX8, R-ZD671 and R-ZZXEG preserve relay budgets, fences and existing commands.
- R-STXSN, R-SMCM7, R-F64VS and R-4DGJ9 keep product rules authoritative and confirmed decisions consistent.
- `CONTRACT/global.md` — R-765KA, R-Y06B7, R-D81RN, R-AXJCJ, R-KJ5VF, R-0GZCQ, R-BN9KY, R-2N1JJ, R-CZJE4.
- Tensorlake hosts, host connections and credentials — R-48K13, R-ZSN74, R-D3VYB, R-BPR6W, R-SD8RV, R-H3RQE, R-JGYNP.
- Agent relay — R-8K281, R-56C4C, R-JMKA8, R-VG710, R-AWNXH, R-4TE2D, R-MZC01, R-XMMNT, R-J2N01, R-66SF7, R-MBTTZ,
  R-VS22Y, R-HPPNW, R-9972H, R-KC3RE, R-6DFVM.
- Agent CLI environments, approvals and core — R-KEW1Q, R-4DZPF, R-VC2HW, R-003Z9, R-J2P84, R-6Y7V6, R-23SV0, R-6CH56,
  R-CRBR1, R-B9YFG.
- Session identity and list — R-YKTKW, R-6P0SX, R-MYHGM, R-N7VQZ, R-7VQSH, R-87FAP, R-E517W.
- R-069ZK, R-GHG95, R-BHMV9, R-62WE3, R-5ED51 — preserve frame and supervisor compatibility.
- R-AW509, R-XV0HA, R-KAMR0, R-X1JQC, R-2DFP2, R-W0R12 — preserve status, recovery controls and session lifetime.
- R-S5F31, R-0762X, R-XTSRJ, R-1ZYR9, R-G2CDR — keep busy exclusion, draft restoration and grouped notices.
- R-K1GXQ, R-QHP63, R-T6ZVQ, R-9MZ90 — distinguish preview, dispatch and subsequent failure without replay.
- R-08Z5Q, R-A8JR4, R-BQP53, R-5Z5D9, R-58N4A, R-08DR0 — retain Restart availability and recovery behavior.
- R-1WSEW, R-EQYJ5, R-TK8NV, R-2CZJV, R-JPHQX — preserve attention rows and user-directed Hosts navigation.
- R-2YBBH — preserve Restart with’s held destination and accessible session title.
- R-EZ7S8, R-6F1W6, R-TFC91 — preserve quick-launch, folder and failed-preparation refusal presentation.
- R-9XTR3, R-HE14H, R-6BR2C, R-SKATX, R-ESEV3 — distinguish existing environments, suspended or retired sessions and
  failed preparation from dispatched Restart.
- R-17MA0 — retain command ordering.

### Must change

In the PR changing each behavior, edit the following clauses in summary and detail together, retaining unrelated
qualifications. Check history, record lasting decisions in the owning HISTORY, update enforcement references and run
`python3 -B scripts/spec-for check`. These edits follow directly from the adopted behavior. The wording is proposed.

- **R-Q8HQG**
  - Current wording “The notice after the user moves on names the session when known, distinguishes a question or
    missing choices from a refusal or dropped launch, identifies a replacement that started, and leaves uncertain
    outcomes open, including a lost Restart reply.”
  - Current detail “A failed environment launch shows the helm's words whole, which already start with "Not launched."
    (R-0NTQR). A Restart with whose answer was lost for another reason than the host's timeout keeps "Restart error.".”
  - Proposed wording “The notice after the user moves on names the session when known, distinguishes a question or
    missing choices from a refusal or dropped launch, identifies a replacement that started, and leaves uncertain
    outcomes open. When Restart with loses its answer or gets an unusable answer after dispatch before the helm’s
    deadline, both the alert and that notice say the agent may already have restarted and to check the session once the
    host returns. If a new sandbox or container gets no usable session-create answer after dispatch and cleanup fails,
    both show the complete message under R-0NTQR without a failure prefix of their own.”
  - Proposed detail “A failed environment launch shows the helm’s complete message (R-0NTQR). When a dispatched session
    create has no usable answer and cleanup fails, the alert and the notice after the user moves on both say the session
    may have started, identify what cleanup failed and why, and direct the user to check Hosts before deleting the
    environment or launching again. Neither says the environment still exists. A Restart with whose sent request ended
    without a usable answer before the deadline omits “Restart error.” Its alert and waiting notice say the agent may
    already have restarted and to check the session once the host returns. A definite refusal, including a timeout the
    supervisor itself reported, keeps “Restart error.” The helm’s own reply deadline keeps its separate waiting message
    and late reporting.”
- **R-DS5H8**
  - Current wording “A new sandbox launch failing before confirmed session creation (incl. a lost reply) tries to delete
    only that new sandbox and its snapshots, showing "Not launched."”
  - Proposed wording “An ordinary new sandbox launch that fails before confirmed session creation tries to delete only
    its new sandbox and its snapshots. Show “Not launched.” with the reason unless the dispatched session create has no
    usable answer and cleanup fails. In that case say the session may have started, name what cleanup failed and why,
    and tell the user to check Hosts before deleting or launching again. Do not assume the sandbox still exists.”
- **R-0NTQR**
  - Current wording “A failed environment launch run's message is the whole text to show: it leads with "Not launched."
    unless the run is `outcome_unknown`, and clients add no lead of their own.”
  - Proposed wording “Clients show the failed environment launch run's complete message without adding a lead. It starts
    with “Not launched.” unless `outcome_unknown` is set. Set that marker for a panicked launch (R-7K6YC) and when a
    dispatched session create gets no usable answer and cleanup fails. In the latter case say the session may have
    started, name what cleanup failed and why, and direct the user to check Hosts before deleting or launching again,
    without assuming the environment survives.” Add detail “This applies to both sandboxes and containers. The launcher
    and its notice after switching away use the marker to distinguish an uncertain outcome from a definite failure and
    preserve the complete explanation. A lost create answer followed by successful cleanup keeps “Not launched.” A
    definite refusal remains definite even if cleanup fails.”
- **R-74FT7**
  - Current wording “The run ends completed, or failed with the "Not launched." reason.”
  - Proposed wording “The run ends completed or failed with the full reason under R-0NTQR.”
- **R-YFS7C**
  - No current Restart loss bullet.
  - Proposed wording “The helm alone marks a sent Restart whose answer was lost or unusable from the dispatch result.
    Neither a supervisor message nor the helm’s reply deadline can supply that signal.”
- **R-N3XXK**
  - No early-loss clause beside the shared Restart progress guarantee.
  - Proposed wording “When a sent Restart ends with a lost or unusable answer before the helm’s reply deadline, its
    result on the source session says the agent may already have restarted and to check the session when the host
    returns. This result survives switching sessions (R-FYHV7). Restart with also shows it in the launcher or its
    waiting notice (R-Q8HQG). A request never sent and a definite refusal keep their own explanations. An action still
    outstanding at the deadline follows the separate late-action rules.”
- **R-JEEEJ**
  - No early-loss Restart marker clause.
  - Proposed wording “A sent Restart whose reply is lost or unusable before the bound ends with Internal and
    RestartUnconfirmed. The helm sets HostReplyBound only for its own deadline. An explicit supervisor timeout is a
    definite failure.”
- **R-4WPC7**
  - Current wording “A failed environment launch's run stays listed in host progress under its removed host's id”
  - Current detail “A failed launch's cleanup removes its host, so host progress keeps listing the run, which holds the
    reason, under the removed host's id. An agent's launch also answers the agent, or reaches the notices bell if nobody
    was waiting any more (R-6Y7V6).”
  - Proposed wording “When cleanup removes the host, the failed environment launch’s run stays listed in host progress
    under that host’s id” Keep the existing bounds and add to the summary “When cleanup fails, the retained host’s own
    run carries the failure and its reason.” Replace the opening two detail sentences with “When cleanup removes the
    host, host progress keeps the failed run and its reason under the removed host’s id. When cleanup fails, the host’s
    own run carries the failure. For an agent launch, R-6Y7V6 determines whether a notice is posted.”
- **R-1R701**
  - Current wording “a failure keeps the resource and reason.”
  - Proposed wording “a failure keeps the host record and reason.”
- **R-B403W**
  - No early plain Restart result in the prerequisite’s list of exceptions. Its launcher messages stay with the waiting
    draft (R-Q8HQG). The current opening also says “or outcome-unknown reports for commands, and no tests for them.”
  - Proposed wording “A Restart whose answer is lost or unusable before the helm’s reply bound shows the helm’s
    unconfirmed result on the source row and in the header or recovery card (R-N3XXK). It starts no waiting line, retry,
    read or reconciliation and ends with the ordinary operation result or a reset.” If the absolute still stands after
    the prerequisite, replace the opening sentence with “Beyond R-8BYNK, the GUI adds no lost-reply reconciliation,
    request fences or retry keys. It reports uncertain command outcomes only in the cases below.”
- **R-GX2TV**
  - Current wording “When the asking connection ends, nobody is left to answer. The wait ends there too, so that a later
    failure of the launch counts as one nobody heard and reaches the notices bell (R-6Y7V6).”
  - Proposed wording “When the asking connection ends, nobody is left to answer. The wait ends there too. Only a failure
    eligible under R-6Y7V6 reaches the notices bell.”

### Concern checks

Existing cleanup only. Opened `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/environments-containers.md` and the
environment CONTRACT. No new network, credentials, trust or destructive action. GUI-facing result wording changes under
R-Q8HQG and R-0NTQR. The proposed agent correction uses an existing error kind under R-MBTTZ and R-66SF7. No new CLI
grammar or protocol variant. Yes for the agent’s human-readable refusal under agent-cli-environments. Preserve caps and
escaping. Yes for the same-build UI channel. Checked the UI channel, helm and agent-relay contracts. The added header is
informational and carries no new authority. The existing outcome_unknown field also covers failed cleanup after an
unanswered create. No supervisor message or persisted representation changes. Apply R-Q8HQG to the landed prerequisite’s
revised paragraph replacing its assertion that an early lost answer keeps the failure lead. Keep the new reply-bound
policy for waiting, late settlement and Notifications. Add R-Q8HQG to implements_rules in the helm client, environment
and Tensorlake manifests. Pin R-V9SA6 and R-EH4TX in the client for unkeyed create and upload outcome classification.
The tab-close citation alone does not make it responsible for process cleanup. Check GUI API and UI channel ownership of
the new marker. Extend R-N3XXK with the early loss text, retaining progress and the prerequisite’s separate slow-Restart
rule. Preserve every other uncertain outcome in R-Q8HQG. In R-Q8HQG add “Restart with was sent and its answer was lost
or unusable before the helm’s reply deadline” to the prefix exceptions. Record Q2 and Q4 in spec-lore/HISTORY.md.
R-4WPC7 and R-1R701 align wording with existing retention rules. Keep the latter’s detail and key ownership history. In
the same PRs pin R-N3XXK via implements_rules for the helm root, proto gui_api, GUI layers and store unless already
covered by their whole sessions-restart part. Add the helm Tensorlake module as an agent-relay participant because it
owns the launch task. Keep R-B403W’s exception pointer and record the early case beside its history. R-GX2TV corrects
the bell qualification only. Also pin R-VQ08N and R-2TAFE in the GUI store unless already covered by whole parts. Its
operation ownership prevents a second launch or Restart superseding the first.

R-3BX7G and R-6D400 no. No supervisor wire, terminal or agent host protocol, stored launch, snapshot or negotiation
changes. R-RDJKN no. Release and feedback endpoints stay unchanged. R-ZM4W8 and R-QMPWJ no. No changed persisted format,
default, restart survival or old session dependency. R-C5698 no. Installer, updater, uninstall and Mac layout stay
unchanged. No taught CLI change. No new per-harness or provider branch in shared code.

Check ownership and implementation edges for each changed file, including narrow rule pins, dependencies, participants
and website mappings. Trace affected consumers against the changed clauses. Keep other public contracts stable. Cite
external guarantees by ID in comments and explain local reasoning. Inspect touched warnings and open questions and add
truthful missing routing in the owning PR.

## Release note

No release note needed.
