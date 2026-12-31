# Keep lost status and permission warnings through Rename

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7274. They are the scope of this plan.

- **Lost status.** A late Rename can show Idle and drop the extra Delete or Replace question. Apply the title, preserve
  existing status loss and request a fresh check immediately. Keep asking until it succeeds, even if the agent really is
  idle. From plan `rename-preserves-status-loss`.
- **Permission shield.** A late Rename can turn the shield green. Preserve permission warnings and refresh promptly as
  part of the same fix. Resolve the queued shield finding. A temporary warning can linger during the check. Actual
  permissions stay unchanged. From plan `rename-preserves-status-loss`.

## Proposed implementation and verification

One helm PR. In do_rename_session separate Rename from run changes. Use the existing protected recording path for
desktop and agent replies, including replies within the normal wait. Apply the title and merge the evidence against the
current row under the same lock in both caches. Preserve ordinary seeding and recency maxima. Keep status loss with its
restart and background flags. Accept incoming loss too. A stale reply after Restart with must not roll back a
launch-only warning. Keep launch, screen and direct evidence distinct. Preserve warnings from either side including
pending, missing or stale evidence without fabricating a direct summary. Keep real run resets, identity checks,
qualified replies and late result tracking.

Wake the host actor after the write advances the epoch. Coalesce checks and retry on the existing failed-refresh cadence
while connected until a successful post-write list is applied. Preserve ordinary polls and hint pacing. Serialize
identity-less list acceptance through publication against writes without holding the lock over host I/O. Discard a
superseded list before counting success, answering pending checks or publishing observations.

Exercise both caches through Rename, both orderings of the warning and reply, stale definite Idle and Running with
restart settling, provisional and authoritative loss, and broader access pending or observed. Check shield and
Delete/Replace questions, failed and discarded lists without another hint, successful recovery and real Restart. Use the
existing before_refresh_publication seam and simulated time. Resolve rename-stale-shield.md.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/rename-keeps-session-warnings` after claiming. Follow plans/.agents/outside-files.md. If
it exists read the whole log, check it against VCS and open PRs and resume. Otherwise start fresh. Record consequential
decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-rename-keeps-session-warnings-watchdog.json` in the executing checkout's parent, outside the record.
Follow that skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown. Log
handles, delivery mechanism, status and paths across handoffs. Reconcile existing monitors on resume. Stop the earlier
sampler via its recorded handle or verified status PID before replacing it.

Prove delivery on fresh scratch files at five-second intervals with synthetic alert, sampler death and a stall after two
samples. Stop the trials. Start observe before sample. In Codex use separate skillette-codex-wake-on-exit runs with
--exit-on-event on observe. Acknowledge and rearm on events. In Claude Code use paired 30-minute Monitors and rearm both
together. If unavailable or verification fails, log why and run sample in the background with explicit check at launches
and boundaries. Without Deno pause launches. Sample every 60 seconds at default disk and memory thresholds. Watch
checkout, home, system temp, status directory and scratch. Restart with any additional filesystem used for worktrees or
builds.

Run check immediately, before each workload and at boundaries. Pause launches on shortage or monitor failure. Address
alerts by freeing owned finished work or stopping the responsible worker. Recover dead or stale monitors without
duplicate writers, check again and resume only when healthy. Log unresolved failures and follow the skill's retry
limits. Stop owned monitors at close.

### Scope and review

The requested behavior and the rules below bind the work. The outline is a proposal. Resolve routine choices within
scope and log them. Remove needless machinery. Before a substantial departure, or another round of repeated fixes to one
component, get a fresh independent reassessment at your own model and effort. Supply the request, decisions, outline,
current diff, proposed departure, reason, rejected simpler alternative and private findings path. Use this charter.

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

Keep delegated work within the outline. Have delegates report dependencies and incomplete work before building any
unapproved mechanism. Continue independent work. A scope expansion, weaker guarantee, dropped requirement or decision
only the maintainer can make without an agreed fallback requires blocking under plans/.agents/executing.md step 10.
Never ask in conversation, even for optional work. Put observations and possible follow-ups in the report. Neither a
review nor the log authorizes a change.

Use jjstack for a linear stack of small reviewable draft PRs. Follow plans/.agents/executing.md steps 5–12, starting on
main@origin or resuming this plan's own rebased stack. Stay on that base. Use
`plan/rename-keeps-session-warnings/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections. Keep
claim and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for commit wording,
changelog fragments and validation. Keep website docs and screenshot specs out of scope. Remove every covered TODO in
the last PR.

Before finishing each PR, require one fresh-context **Opus at high effort** reviewer. Supply the actual repo root,
commit range or bookmark, acceptance criteria, private findings file and the following charter. Review the PR for
correctness, bugs, unhandled cases, broken invariants, adherence to the goal, design fit, simpler alternatives and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only the findings file.
Change no VCS state. Resolve findings before moving on.

The goal is complete when the open stack meets the criteria and latest Decisions and every PR has passed its gate.
Follow step 11 for the final whole-stack reviews and delivery report, then close under step 12.

## Spec compliance

Run the whole-stack review once under plans/.agents/executing.md step 11. Apply “Repeating a review” in
.agents/spec-compliance-review.md. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected checks. Block on any unlisted change that needs maintainer approval unless a later Decision
covers it.

### Must honor

- R-T9M0P, R-VZZNA — use the shared handler.
- R-97TAW, R-448M9, R-JC44E — leave bounded, server-owned work in place.
- R-3FF5Q, R-Q2CWP — retain shared feed invalidation without adding payload.
- R-JEEEJ — keep the fresh check out of Rename's 20-second answer.
- R-TD4PH — keep recording best effort. A failed check cannot fail Rename.
- R-B6P9Y, R-9J13N — keep the original claim and entry membership.
- R-CP674 — reject a list overtaken by a cache write through publication.
- R-QT4W7 — keep Replace's live source and run checks.
- R-05VEM — a discarded list cannot establish session absence for tunnel cleanup.
- R-9X5HR, R-KN8H1, R-61YQM — retain live-only service until disconnect for identity-less hosts.
- R-7P4ZT, R-2K9Y4, R-Z3GK6, R-5JN3H — retain paired membership, transaction binding and registry-first reads.
- R-YC0FY, R-1CGAR, R-327YV, R-44NN4 — require valid ingress and coherent cap, counts and rows.
- R-500CV, R-F7V95 — keep one request per attempt, atomic replacement and changed-only durable writes.
- R-X2PC1, R-E3168 — keep old rows. A published failure cannot count as a successful observation.
- R-TA3J8 — include the work-start key in recency maxima.
- R-W8FW7, R-2VW0Z — retain cached decoding, failed-run constraints and terminal availability.
- R-CN3XF — retain the app's late success number after recording.
- R-X79PX, R-8776G — protect blocked marks and group membership against stale absence.
- R-VDBMV, R-K7PC6, R-H1KS5 — keep state/client coherent and end a superseded connection.
- R-G5W07 — must also preserve raw idle checks before status substitution.
- R-F15QJ — leave the 30-second timeout and connection loss path intact.
- R-7P9NS, R-9HWHF — retain the 30-second backstop and changed-only poll events.
- R-ZHA8A, R-6D8FH — keep the immediate wake independent of the hint's 200 ms gap.
- R-PA1T9, R-7TRZ7 — preserve hint retry, feed events and discarded health. A discarded failure still publishes failure.
- R-8F034 — include authoritative Unknown over a definite status. This direction stays unconditional.
- R-SCEC9 — preserve confirmed and incomplete observations independently.
- R-399SH — keep displayed run and tab guards.
- R-0QZ1T, R-5T2HF — keep both timestamps and their distinct zero fallbacks.
- R-BHMV9, R-MA1F7 — require no protocol change or reinterpretation of terminal_missing.
- R-CHFBM, R-E8PAW — keep qualified references and peer ID bounds at ingress.
- R-V4HZN, R-KC3RE — use the same merge after ordinary authorization, without a new push.
- R-1QASV, R-R1PFW — same evidence, shared handler and discovery from the recorded view.
- R-99JCN, R-EZRYD, R-CRBR1 and R-K9R36 — leave title comparison, listing scope and working checks intact.
- R-6XCCZ — keep the changed collection ahead of the answer.
- R-1QVQG, R-AHFM9, R-NX4XQ, R-T7TZV — leave only brief local serialization.
- R-4EN7D — include checking raw idle evidence.
- R-5SAXR — keep startup silent.
- R-EQPCR, R-5M4P1, R-JGNN8 — preserve accepted waiting spells and withdrawals.
- R-K8PV2 — leave uninstall's independent live check alone.
- R-XRY0V, R-W077Z, R-FYHV7, R-SPGRC, R-0AM7N, R-DEXZZ, R-NJQ00, R-08Z5Q, R-29D8Z — preserve Save correlation, editor,
  lifecycle exclusion and existing waiting semantics.
- R-H5ZXN, R-9V7NV, R-5Z5D9, R-97RYH, R-YDC47 — publish accepted work, keep title ordering, retry reads only.
- R-A2A3P, R-2FVZK, R-CYAAA, R-AW509, R-NDD3T, R-ZXCRA, R-3N5WK, R-XV0HA, R-Q8MNT — distinguish authoritative loss,
  provisional unknown, blocked display and reachability.
- R-CR7XB, R-BTHWQ, R-4B1FS, R-HEN3Y, R-T6SEX, R-3VXG8, R-GG433 — keep individual and grouped Delete and Replace
  questions and exclusions for unreliable status.
- R-MSEN9, R-9BG71, R-T55JR, R-2SRFP, R-C8Q6V, R-G7ACS, R-HXPNJ, R-5939G — preserve shown effects, run guards, rechecks
  and all skip exceptions.
- R-QJB3P, R-X3YRS, R-P951M, R-XJB4D, R-B7Q33, R-PE5YE, R-SGT28, R-9K96Q, R-RRFDG, R-XK5ZE — require current evidence
  for direct green, keep reasons distinct and display only, retain run resets and terminal rules.
- R-XF9CS, R-RXD4A, R-Y0FQK, R-WCVME — retain actual launch facts and recheck changed launches.
- R-94YRK, R-6S5D7, R-4MQ7F, R-4ANQM, R-12H9H, R-D30DP, R-FSQB0 — keep raw status and background flags coherent for
  existing consumers.
- R-AM9XZ, R-0AT2H, R-N0VYH — require fresh, complete activity checks.
- R-MYHGM, R-B2FTA, R-H5R6G, R-39S32, R-EQ5F2, R-9MZAJ — retain merged list, outage, cap and filtering behavior.
- R-8TS0Q, R-EW78F, R-PFCSP, R-4WQD3, R-8V78A, R-ZYMSN, R-KAMR0, R-F8MVJ — preserve activity, seen and blocked
  semantics.
- R-15NM7, R-CD77R, R-DHK74, R-B37QE, R-R1GH5 — keep each update on its own host entry.
- R-3WZXD, R-PQZHY, R-51HMW, R-07KG1, R-8F135 — maintain pushed row projection and layering.
- R-RVEBF, R-S6GA7, R-Y06B7, R-D81RN, R-2N1JJ, R-CZJE4 — keep consistent cached representations, server ownership,
  supervisor authority and host isolation.
- R-B7Q33 R-XJB4D R-X3YRS R-P951M R-9K96Q R-SGT28 R-XK5ZE R-30RW7 R-FFRWB R-3CZP5 preserve warning provenance, legacy
  evidence, stale and missing evidence, and genuine resets. No authority from display evidence.
- R-PHAQ3 R-E8RX5 R-QK6P5 R-YXP5M R-EFS5P R-2YBBH preserve the replacement launch.
- R-399SH R-2PHC8 R-6DWQA R-2GRVD R-GR8HA R-WCVME retain the displayed guards and failed-run identity.
- R-8F034 R-SCEC9 R-54KKX R-4WW32 keep status flags coherent and accept incoming authoritative loss.
- R-4WQD3 R-3RDST R-AY3K9 R-2Y4WV R-5T2HF R-0QZ1T R-N84P5 keep recency maxima and fallbacks.
- R-W077Z R-XRY0V R-SPGRC R-FYHV7 R-DEXZZ R-0AM7N R-08Z5Q R-W9HNJ R-CN3XF R-6XCCZ preserve editor identity, result
  ordering, waiting and refusal behavior.
- R-1QASV R-DYWG3 R-JEEEJ R-TD4PH R-SCV1R R-S6GA7 R-97TAW R-Y967T keep shared result handling, bounded replies and
  best-effort recording.
- R-D81RN R-2N1JJ R-VDBMV R-9X5HR R-YC0FY R-44NN4 R-4B1P8 R-K13E4 R-2VW0Z preserve host isolation, identity, stale and
  transient cache boundaries.
- R-KAMR0 R-X79PX R-MQYER R-0XJD7 R-17MFR apply listing effects only on accepted replies, preserving caps, failures and
  hints.
- R-QS05Z Preserve actionable seals.
- R-8TEC5 A foreign seal remains a refresh failure.
- R-S6GA7, R-CWTPV keep accepted writes server-owned.
- R-KT45S, R-BN9KY, R-2N1JJ, R-CZJE4 scope the work and failures to one host.
- R-48XTJ, R-Y8JWQ, R-7NVTN preserve shared dispatch, wire design and lock scope.
- R-765KA, R-0GZCQ, R-KJ5VF, R-JEEEJ, R-TD4PH, R-85V5V, R-SCV1R keep result, wait and failure semantics.
- R-YA7TT keep live permission consent independently bound.
- R-VJZ1J, R-A8HRH, R-09ZDC preserve unrelated incoming metadata.
- R-BDDCN, R-CF6Z6, R-GPJJR, R-N0Z5E, R-6EKEX distinguish status loss, provisional gaps and Error.
- R-8XQ6X, R-2Y4WV, R-AY3K9, R-0MHPH keep recency monotonic across Rename.
- R-R609P, R-MQYER, R-ZD6E6, R-B18YY, R-FGV3A leave supervisor hints and samples alone.
- R-0XJD7, R-F0JX5, R-17MFR preserve ordinary list limits and failures.
- R-E8RX5, R-2S4A6, R-ZHVGQ, R-2AHS7 preserve real run changes and Restart consent.
- R-9H18Q, R-PAD9D, R-12H9H keep raw status and open-tab guards.
- R-W9SPS, R-0AM7N preserve late results and notices.
- R-5CS5T, R-6BT3F, R-CZ0W6 keep parity and restored-state precautions.
- R-0776A, R-JS9B1, R-5V0X2, R-W79B6 preserve compatibility and data.
- R-1QASV, R-R1PFW, R-MQNF3, R-8REE2 keep the shared agent route and listing.
- R-PQZHY, R-NY4Y2, R-1ASHS, R-YYTPX, R-R013M keep the push, lifetime and API contracts.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

Paths under crates/farhelm-helm/src unless otherwise indicated. In session_list/CONTRACT.md and manager/CONTRACT.md add
the missing implements_rules pin for R-QJB3P. In manager also add R-CR7XB. Both promises already apply to the cached
evidence.

- sessions/CONTRACT.md R-86HKJ summary “restart and rename store the fresh `SessionInfo`” → “Restart stores the fresh
  `SessionInfo`, Rename records the title while keeping status loss (R-PR742) and can only add permission warnings”. In
  detail replace “A permission change's reply can be older than a listing, so it never makes the recorded evidence
  safer. The next listing can.” with “Rename and live permission replies can predate a listing. In both caches they can
  add permission warnings but never make the shield safer. Keep launch risk, screen observations and direct permission
  evidence distinct. Missing or conflicting evidence cannot establish Guarded. A fresh listing or a new run can resolve
  the warning.”
- session_list/CONTRACT.md R-PR742 summary “and replaces the rest of the row” → “and otherwise updates the row subject
  to R-86HKJ and R-TA3J8. Even a definite Rename reply keeps a cached authoritative `unknown` and its flags”. Detail
  “and replaces the rest of the row as usual” → “and otherwise updates the row subject to R-86HKJ and R-TA3J8”. Replace
  “When recording a single-session mutation reply whose status is provisional `unknown` (such as a late rename sampled
  before a concurrent listing recorded permanent status loss), the helm also retains a cached authoritative `unknown`
  mark so the delayed reply cannot clear it.” with “A mutation reporting provisional `unknown` keeps any cached
  authoritative `unknown` mark. Rename also keeps that status, mark and flags against a definite answer. The title can
  be current even when the supervisor sampled the status before it learned of the loss.” In the last paragraph change
  “like any definite status would” to “just as a definite listing would”.
- session_list/INTERNALS.md R-DGZFS summary “An authoritative `unknown` replaces them (R-PR742).” → “An authoritative
  `unknown` replaces them. Even a definite Rename reply keeps cached authoritative `unknown` with its flags (R-PR742).”
  Detail “Only a definite status or an authoritative `unknown` replaces them all.” → “A definite status or an
  authoritative `unknown` replaces them all, except that a definite Rename reply keeps cached authoritative `unknown`
  with its flags.” Keep the existing listing and direct Error text. Append to the session_list history under Decisions,
  using the actual decision date or undated, “(R-PR742, R-DGZFS, R-2WM17) The provisional case left a second race.
  Rename can carry a definite status and an earlier permission reading too. Keep both warnings and request a fresh
  listing even if the agent really is idle. Source is the adopted recommendations in #7274.”
- session_list/INTERNALS.md R-2WM17 summary “A write that keeps a definite status over `unknown` wakes that host's
  refresh, after the write's epoch bump.” → “After its epoch bump a mutation write keeping a definite status over
  provisional `unknown` wakes that host's refresh. Recording Rename wakes it immediately for the post-write check in
  R-611TM, even with a definite reply.” Detail replace “The definite answer then arrives in one `ListSessions` round
  trip rather than one cadence interval. The wake is sent after the write's own epoch bump, so the drain it provokes is
  a post-write one and commits rather than declining as a pre-write snapshot would.” with “The first attempt need not
  wait for the poll. A list already in flight cannot settle the write, and another mutation can overtake even the next
  attempt.” Keep existing Restart rationale.
- manager/INTERNALS.md R-611TM summary “A refresh that fails while a hint is pending retries after 3 seconds” → “While
  connected, coalesce Rename checks per host until a successful listing begun after the latest such write is applied. A
  failed or discarded attempt leaves that check due again after 3 seconds unless another refresh runs sooner. A refresh
  that fails while a hint is pending retries after 3 seconds”. End that sentence before “a waiting session's” and
  capitalize it. Add in detail “The immediate wake (R-2WM17) needs no supervisor hint. A later write can invalidate the
  list without generating another hint. Retain the check independently of the hint schedule (R-7TRZ7).” Append manager
  history “(R-611TM) #7274 extends the failed-refresh cadence to outstanding Rename checks. The ordinary backstop and
  hint pacing stay as decided in 2026.” This narrow retry does not reinstate continuous three-second polling.
- crates/farhelm-proto/CONTRACT.md R-36NEP detail “When the helm keeps a cached status over a provisional `Unknown`, it
  keeps this flag with it (R-PR742).” → “Whenever the helm keeps a cached status, it keeps this flag with it (R-PR742).”
  Summary already restricts the flag to Running. No changed wire promise.

In crates/farhelm-supervisor/src/service/status/CONTRACT.md update R-CB51Q as follows. Current summary and detail

> `screen_yolo` is an additive wire bool omitted when false; helm cache merges take the incoming value as given,
> including a restart's false, except that a live permission change's reply only adds the warning (R-86HKJ).

> The shared `entry_info` builder publishes the latch as an additive bool that is omitted when false. Helm cache merges
> take the incoming value as given, with no sticky merge on the helm side, including the false a supervisor restart
> produces. The reply to a live permission change is the exception. It can only add the warning until the next listing
> (R-86HKJ).

Proposed summary

> `screen_yolo` is an additive wire bool omitted when false. Both helm caches take the incoming value, including a
> restart's false, except that Rename and live permission replies can only add the warning (R-86HKJ).

Proposed detail

> The shared `entry_info` builder publishes the latch as an additive bool omitted when false. A Rename or live
> permission reply can predate a warning the helm already recorded. In either cache those replies can set the latch but
> cannot clear it. A fresh listing or a new run can replace it as usual (R-30RW7, R-86HKJ).

Keep the heading and enforcement.

### Concern checklist

- R-3BX7G no. Same messages, field meanings, handshake, protocol and fixtures.
- R-6D400 no. No host stream, tag, checkpoint or adoption change.
- R-RDJKN no. No release site or feedback change.
- R-ZM4W8 no format, default, meaning or lifetime change. Different evidence wins an existing cache race. Read
  durability-and-upgrades, both store contracts' relevant material and R-W8FW7, R-61YQM, R-Z3GK6. Durable rows still
  survive helm restart. Identity-less rows still vanish at disconnect. Retry state stays connection-local.
- R-QMPWJ no. No change to a running session's paths, resume support or CLI inputs.
- R-C5698 no. No installer, updater, uninstaller, bundle or release change.
- No new terminal content, agent command or output shape. Same list can now correctly report Unknown during the race.
- No new outbound connection, credential flow, trust decision, destructive action or changed consent. No
  harness/provider branch.
- Short UI operation remains modal per R-W077Z, R-XRY0V. The editor waits for its own Save. The independent agent and
  host list can race it. Refresh follows the successful write on the host actor, with no new UI overlap or extra UI
  wait.

## Release note

No release note needed.

## Decisions

### 2026-12-31: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-31 (claim 909b89).
>
> ### When Rename and Restart with disagree about permissions
>
> Today a delayed **Rename** reply can turn the session's shield green, suggesting permission checks are on when the
> agent may bypass them. The draft fixes that but has a problem in the other direction.
>
> You switch a session from YOLO to Guarded with **Restart with**. An older **Rename** reply arrives afterward. The
> draft keeps the warning by putting the old YOLO settings back in the session list. If you open **Clone** before the
> next successful check, the launcher can suggest the old command and YOLO again. The open form keeps those settings
> even after the list corrects itself. Rename changes no running permissions. You can close and reopen Clone after the
> list updates, or correct the settings before launching.
>
> The helm sees exactly the same pair of settings if you switch from Guarded to YOLO and Rename reports the new launch
> first. Neither reply tells the helm which launch came later. Always keeping the settings already on file would leave a
> terminal session's shield green in that case, possibly through several failed checks. Recording a screen observation
> would falsely say the agent had shown YOLO on screen.
>
> Should the app warn separately while the two launches disagree? I recommend yes. Keep the recorded command and
> settings for Clone, Replace with and Restart with. Show the warning shield on the session row with hover and screen
> reader text like “Permission settings disagree. Check the launch settings before continuing.” This adds no prompt and
> leaves existing launch confirmations in place. A Guarded session could show a warning through repeated failed checks.
> In the reverse case the launcher could still suggest Guarded for a YOLO session. Check the fields before submitting,
> or reopen the form after a fresh list or Restart reply settles the conflict. This needs a separate flag in both caches
> and the data sent to the app, plus a change to the terminal shield. The plan currently excludes those changes.
>
> The narrower alternative keeps the recorded settings and accepts that green can linger when only Rename reports a YOLO
> launch. It still preserves screen and direct agent warnings in either order. That weakens the approved rule “Missing
> or conflicting evidence cannot establish Guarded” (R-86HKJ). I would keep that rule and add “If Rename and the
> recorded launch disagree about bypassing permission checks, warn separately without replacing the recorded launch.”
> Leaving the draft as it stands risks reusing an old command.

The maintainer's answer:

The landing monitor is answering on the maintainer's behalf. The
[product council](https://github.com/scode/farhelm/blob/d40900af1f5e158f20f89ffd2d5719c49689b320/product-council/decisions/2026-12-30-rename-and-terminal-permissions.md)
was confident. Identify the launch in terminal replies too. Use the newest known launch for both the shield and the
settings offered by Clone, Replace with and Restart with. An older Rename still supplies the title. Keep warnings
observed during the same launch. Preserve the separate lost-status protections and prompt refresh with retries.

This expands the plan beyond the helm. Extend the ordering that landed for direct agents in #7484 to terminal sessions,
including the supervisor and protocol changes needed to supply the launch number. Update the affected rules, tests and
versions. Keep terminal observations distinct from direct evidence. Where conflicting older records cannot be ordered,
warn and withhold disputed defaults until a fresh check resolves them. Do not change an open form's choices underneath
the user.

The cost is a host update and possibly a delay reusing older settings when a host is unavailable. How often users hit
this race is unknown. Choosing the riskier command could offer YOLO again after a switch to Guarded. Keeping the
recorded command and warning separately could still suggest stale settings. Check the original assumptions against
current main, which already addresses the direct-agent race and serializes publication in both caches.

Include the original block, this choice and the tradeoff in the report as an FYI or possible follow-up.
