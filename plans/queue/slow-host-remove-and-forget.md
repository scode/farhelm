# Show how slow Remove and Forget requests end

## Request and settled scope

- **Report how slow Remove and Forget requests end in Hosts.** Tie progress and completion to the same attempt so an old
  answer cannot clear a newer one. Reuse the late failure reporting for sandbox and container deletion where it fits
  (R-3575J).
  - On a late SSH removal failure replace the stuck progress line with the reason on the row or in Notifications. Remove
    the log-only exception in R-TRBNN. Use neutral progress text throughout.
  - After 20 seconds close **Forget this host** just as for Remove. Clear the earlier removal refusal and show the same
    neutral progress line on the row. Keep timely refusals in the question and report late failures as above.

  From plan `host-commands-do-not-wait`.

The maintainer adopted Q2 and Q3 in `product-council/decisions/2026-12-26-host-commands-do-not-wait-review.md`. Limit
this plan to the entry above.

## Proposed implementation and acceptance

Use the host row for late SSH Remove and confirmed **Forget this host** failures. Success removes the row. Sandbox and
container destruction already use Notifications or a known seal with Retry. Preserve those paths. No changes to Update
all, agent actions, consent or what gets removed.

1. In `crates/farhelm-helm/src/hosts.rs` share the bounded waiter and server-owned completion with confirmed Forget in
   `environment/forget_host.rs`. Keep the offer check separate. Preserve busy refusals, identity and list rechecks,
   locks and atomic cleanup. At 20 seconds answer that work continues in neutral words. Distinguish the helm's
   continuing answer from a transport error. Only the waiter knows whether completion was late. Capture the actual safe
   refusal reason, including failures before a lock is obtained. For a late SSH refusal naming dependent resources, tell
   the user to choose Remove again to check whether Forget is available. Only the timely marked refusal starts that
   check. Never say it's running on the late path.
2. Follow tagged Resume's publication pattern in `manager.rs` and `crates/farhelm-proto/src/ui_channel.rs`. Correlate by
   immutable host identity and unique attempt across both actions. Keep a bounded in-memory latest result for the host
   in its existing pushed view, separate from WakeOutcome. Register before work, publish only while still current, clear
   on replacement or removal and bump the feed. Don't let old work repopulate a removed or superseded entry. Keep
   untagged callers compatible. Check every removal through `provisioning/service.rs` (`forget_deleted_host_locked`),
   including import, for the same cleanup. Use the existing same-build UI channel only. No new durable job service,
   polling or supervisor messages.
3. In `crates/gui/farhelm-gui/src/hosts/remove.rs`, `forget.rs`, `status.rs` and the operations store, leave timely
   refusals in the question and preserve skip-confirmation reporting. On a continuing answer close the matching
   question. Retire its underlying Remove refusal too, including a standalone refusal dialog. Leave ordinary Cancel
   alone. Use neutral row notice styling and wording for progress, including skipped confirmation. Reconcile pushed
   state already present before the reply as well as later changes. Replace matching progress with actionable failure,
   even after leaving and reopening Hosts. Never steal focus, reopen a question or overwrite newer work. On reset use
   authoritative host state and avoid stale progress. Process exit can lose transient reporting. Preserve
   `status::announce` for continuing answers and newly arrived failures shown only in Hosts. While Hosts is closed the
   window notice names the host and opens its row on request without repeating the message. Withdraw on replacement,
   clearing, another host command for that entry, opening Hosts, removal or reset. In `notices.rs` and `main_view.rs`
   distinguish continuing work from a failed command. Use neutral words and styling on the progress banner, ordinary
   error treatment for failure. Replace or post afresh after acknowledged progress. An unchanged push cannot repost.
   Preserve accessible announcements. Test both announcements with Hosts closed and the notice lifetime, keeping the
   download banner test. Update stale explanations in `hosts/remove.rs` and `hosts/forget.rs`.
4. Make the rule edits below with the implementation. Run focused bounded-removal, Forget and GUI tests. Drive deadlines
   deterministically. Cover timely success and refusal, genuine 20-second continuation followed by success or failure,
   revived host or changed containers, both refusal layer paths, skip preference, failure before the progress reply,
   reordered attempts, removal and re-add, disconnect and no duplicate bell. Retain sealed and unsealed environment
   coverage and the SSH bell exclusion test with positive row assertions.

## Running the goal

First verify the nearest Git worktree or jj workspace containing the session (a .git file counts) has a remote for
`scode/farhelm` on GitHub. On mismatch stop before resume, write nothing, and report that the goal needs a Farhelm
checkout. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claim resolve record
`plan/slow-host-remove-and-forget` with `cargo xtask records path plan/slow-host-remove-and-forget` per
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
skill with `realpath`. Use `farhelm-plan-slow-host-remove-and-forget-watchdog.json` in the parent directory of the
executing checkout, outside the record. Reconcile prior monitors from the log and heartbeat. Stop an earlier live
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
`plan/slow-host-remove-and-forget/<nn>-<short-name>` from step 6's `main@origin` or this plan's own resumed stack only.
Stay on that base through delivery. Restructure corrections into their owning PRs including earlier runs. Verify the
claim and push records before each bookmark per step 9. Never mark ready or merge. Only queue commands move state. Never
edit `plans/`, `website/src/content/docs/` or `scripts/docs-shots/`. Remove the named TODO in the last code PR. Remove
or narrow any covered `review_feedback_queue/` item in the fixing PR.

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

- R-0GZCQ, R-CZJE4, R-S6GA7, R-CWTPV and R-09A25 require truthful bounded replies, isolation and server ownership.
- R-S6JK2, R-MSEN9, R-6MRBP, R-74XK6 and R-KNJ10 protect exact consent, locking, teardown and host identity.
- R-3575J, R-MGMZY and R-FEHMM keep whole-machine deletion reporting, seal behavior and provider wording.
- R-GYPW2, R-VMEW7, R-HJR7J, R-V4P1S and R-7G71N preserve fallible confirmation, focus and operation admission.
- R-4NHYT, R-6XCCZ and R-E2H8W preserve typed outcomes and collection-before-reply ordering. R-RPQZ1 remains specific to
  Resume.

- R-KJ5VF, R-2N1JJ, R-DCCV6 — truthful reporting, consistent controls and host isolation.
- R-R73TB, R-JXQ38 — typed continuation and refusal distinctions.
- R-48XTJ, R-BN9KY, R-07RYQ, R-7KPFS, R-BHA03, R-N9C6S — exhaustive provider behavior and safe error display.
- R-N7GHQ, R-R9RPJ, R-1QVQG, R-AHFM9, R-NX4XQ, R-T7TZV, R-F7JYD — bounded replies and independent progress.
- R-CYFE7, R-K0WA9, R-2ZREY, R-DT3YT, R-TS3VJ, R-2TZ5M — exact consent and rechecks.
- R-0Z07M, R-19PR4, R-GSDNM, R-FVDZW — existing environment outcomes and notice separation.
- R-NYP2Z, R-Y3802, R-YNKQ8, R-4PAGG — skip preference and safe opening focus.
- R-0762X, R-RY5HT, R-V608W, R-XTSRJ, R-TS3PM — sign-in holds, admission and independent work.
- R-53Q3V, R-45WFZ, R-PT006, R-YC8V2 — fallible question lifecycle.
- R-8E0C9, R-DK175, R-2805S, R-51X61, R-9B0KF, R-EN4P4 — close only the owning flow and respect subsequent input.
- R-1AZV3, R-TK8NV, R-JB20V, R-6V03Q, R-JPHQX — announce hidden messages without opening Hosts or changing unrelated
  attention.
- R-R6TZG, R-AMCX3, R-48FS7, R-V5WP6, R-PNXHJ, R-ZXHK1 — accessible notices and themed presentation.
- R-E830M, R-97RYH, R-PT9X1, R-J5DDH, R-SWM7Z, R-2N7QS, R-YDC47, R-KD04V — ordered state delivery and reset.
- R-PFA82, R-XC6EG, R-TA0MY, R-B403W, R-H800G, R-NY4Y2, R-1ASHS, R-6HJWY, R-1ZM6T, R-SWKP0 — session-owned GUI state and
  work.
- R-07KG1, R-C3KTG, R-43VDK, R-1CA9Z, R-F8C4B — existing same-build channel and GUI owners.
- R-N05K3, R-HSMRA, R-T7BJX, R-RQX27 — deterministic production-path GUI tests.
- R-97TAW, R-448M9, R-PPPBX — Accepted work survives client cancellation within the server lifetime.
- R-SDPP7 — Keep outcome storage bounded.
- R-0GR9Q, R-H9ZJQ, R-C2J4H — Preserve exhaustive provider dispatch and wording.
- R-YFS7C, R-K9Q1A — Only the helm determines continuation. Preserve typed distinctions across layers.
- R-MBRDM, R-JC44E, R-FECK4, R-ZAP99 — Preserve the bounded reply and background completion.
- R-3FF5Q, R-Q2CWP — Invalidate on every pushed mutation through the existing data-free feed.
- R-FMHRZ, R-NCM7A, R-MXNY1, R-R1GH5 — Bind results to the logical registry entry and prevent reuse after removal.
- R-10W5P, R-7D4YH, R-VW8VG, R-DRTZS — Preserve transactional removal, lock ordering, committed-ID teardown and import
  reconciliation.
- R-NJ35R, R-5P8XB, R-JM5AR, R-Q9DND, R-RKE1Q, R-790N1, R-RF83A — Preserve removal effects and operation lifetime across
  UI navigation and sign-in.
- R-GNCXH, R-C5RDQ, R-6D95X, R-42X20 — Preserve credential and tunnel cleanup boundaries.
- R-SKZ9H, R-E8182, R-TYBE0, R-9WKD8 — Keep operation results separate from actor state, holds and seals.
- R-6EA17, R-9JJ4R, R-068V0 — Preserve environment notices, Retry and failure ordering.
- R-HMJBJ, R-TDZ5G, R-V61JM, R-ZSN74, R-6ZWQB, R-8ZHNE, R-9953G — Preserve sandbox consent and destruction evidence.
- R-AJ1SR, R-7MKHY, R-9DAVH — Preserve the detailed distinction between ordinary and sealed deletion failures.
- R-F96FM, R-Q0BDK — Preserve machine-check evidence and diagnostic restrictions.
- R-H63QD, R-MQN38, R-7K26T, R-SQRNA — Keep Resume outcomes independent.
- R-5MTN3, R-59V36, R-17MA0, R-YYTPX, R-G39MG — Use the shared UI types, router and existing lanes.
- R-SHJD9, R-ZE775, R-DZ3NE, R-9V3WW, R-EH422, R-YAEY1, R-898GY, R-HV1DK — Preserve authoritative whole-entry
  projections, ordering and unavailable-read semantics.
- R-VZZNA, R-ZC715, R-F3NE7, R-KVPYX, R-KC3RE, R-N4JZD, R-1CX33, R-4H358, R-ZXC3S, R-M5KBT — Preserve agent approval,
  shared removal checks and caller-specific replies.
- R-NBDPZ, R-DCX45, R-7M61P — Preserve ongoing work, navigation, row facts, selection and unavailable-read behavior.
- R-9Z36J, R-VBSGD, R-1WSEW — Preserve warning and attention classifications.
- R-WWEPC — Keep removal prompt, checks separate and unrelated work responsive.
- R-6JWHW, R-91NWJ — Preserve machine deletion notices, seals, Retry and consent.
- R-D243J — Preserve shared UI types and existing routing.
- R-J76YW, R-PQZHY — Rebuild from the current store without carrying stale callbacks or command recovery across resets.
- R-SFGWP, R-NFHE1 — Preserve operation ownership, admission, independent results, focus and typed outcomes.
- R-35JH4 — Respect layer ownership and existing window-notice presentation.
- R-2RRB3 — Render safe host text and use neutral theme tokens for progress.
- R-H69T6, R-KWVGX, R-A4AXM, R-APDPJ — retain cleanup claims and destruction evidence, with confirmed Forget as the
  existing exception.
- R-ADKGZ, R-HH78C, R-0RC7R — preserve container deletion scope, bounded replies and visibility.
- R-T383X, R-5T0NE — preserve late environment notices and their replacement and read semantics.
- R-E0MQN, R-ZAA63, R-C8CWB, R-QS05Z, R-9D4GG, R-9W3V3 — retain Delete and Retry semantics, including known seals and
  row-backed leftovers.
- R-24ZQS, R-NK265 — retain existing UI channel, ordering and route construction.
- R-D7QG0, R-XBDN6, R-EQYJ5 — distinguish neutral progress from identity colors and existing attention states.

- R-KT45S — Preserve safe diagnostics and existing trust boundaries.
- R-D81RN, R-GQR9N, R-7RVP9 — Keep reporting on the existing embedded-helm connection.
- R-F64VS, R-4DGJ9 — Record the confirmed decisions accurately and reconcile their detailed contracts.
- R-X1JQC, R-5CAC5 — Preserve session survival and registry integrity.
- R-RZVT2 — Preserve confirmation preferences and Remove as recovery.
- R-MQG5A, R-BBQ36 — Preserve host notice removal, separation and persistence semantics.
- R-CP3RF — Preserve session and whole-environment deletion reporting.
- R-4D4AN — Preserve independent trash notice removal conditions.
- R-DZJJT — Keep consent bound to the original entry.
- R-XFTKT, R-P734W — Preserve existing removal effects and operation lifetime.
- R-S8F1D — Preserve credential and tunnel cleanup boundaries.
- R-P0GA9, R-H806G, R-7S8S4 — Preserve agent authorization, shared removal checks, target restrictions and
  caller-specific replies.
- R-HXPNJ, R-KZ5JW — Preserve destructive consent and mandatory confirmations.
- R-8BYNK — Preserve reset, authoritative rebuilding and accepted work.
- R-2JEE1 — Preserve shown targets and frozen consent.
- R-X70QV, R-BTVHC — Preserve the fallible answer lifecycle and safe focus.
- R-3G09N, R-SH3DN — Preserve overlay ownership and independent approval focus.
- R-85PA5 — Preserve banner ownership, safe text and bell separation.
- R-57V6P, R-895Y0 — Keep late results from moving focus after intervening input.
- R-Q4HRN — Opening Hosts preserves the query, sort, selection and details choice.
- R-9ZQ3Y — Preserve sign-in priority and existing restrictions during host work.
- R-45V35, R-E05H7, R-GN61V — Keep answers reachable and the full destination available in host dialogs.
- R-C77XD — Keep the existing scope of the slow-host and filesystem allowances.
- R-8X47Y, R-KEJ14 — Keep the separate offer check keyless and drop its waiter on reset.
- R-DBKX9, R-KB711 — Preserve ordinary dismissal handling separately from completion-driven closure.
- R-V21EK, R-3K9DF — Isolate and escape host text in visible and accessible output.
- R-S3PJN — Do not introduce per-row timers for the helm’s reply deadline.
- R-P529B — Preserve the existing environment-session and whole-environment Delete behavior after a continuing reply.
- R-45WQF, R-TV9YX, R-DNXMR, R-8A4M7, R-1PB86 — Preserve unrelated container visibility, leftover and lingering
  behavior.
- R-YQD2C — Preserve durable removal and import, committed-ID teardown and runtime cleanup.

- R-STXSN — Product rules govern observable behavior.
- R-APDH7, R-5SWCC — Keep network ownership and the existing channel watchdog in the helm client.
- R-BBMQG, R-FN8KY — Preserve existing whole-environment notice content and resolution.
- R-TD045, R-H3RQE — Preserve safe diagnostics and helm-authored continuation semantics.
- R-RMEXQ, R-Y967T — Keep accepted work server-owned across disconnects.
- R-72Z0W — Preserve host management effects and independent operation lifetime.
- R-XTYXT — Allow retry after timely refusal.
- R-GPVEN, R-4TE2D, R-XMMNT — Preserve shared removal guards and agent-specific approval and mutation lifetimes.
- R-H5QRN, R-DFYFM, R-Y6BQB — Preserve agent authorization, wording and target restrictions.
- R-6QE7B — Keep shared wire types, existing lanes and canonical paths.
- R-WK3VG — Preserve durable revocation, transactional import and new entry identities.
- R-PDTPC — Preserve whole-environment deletion, seal-dependent reporting and distinct Tensorlake consent.
- R-G9KB0, R-YT23K — Preserve destructive consent and confirmation preferences.
- R-DRQ71, R-0G28N, R-4S1GB, R-N8YZF, R-RAYAX, R-4V48E — Preserve frozen confirmation content, shown targets and
  route-specific guards.
- R-1AA63, R-DJG9G, R-9K1CK, R-K8WN2, R-1Q5TH — Preserve focus, modal ownership and intervening input.
- R-J71VR, R-V4D20 — Route focus through its owner and respect subsequent user actions.
- R-51HMW — Preserve session-owned state, generic application and authoritative redraws.
- R-4K6V3, R-8MRC4 — Keep existing GUI owners and avoid private timers or detached feature tasks.
- R-2CZJV — Preserve the existing attention-row priority when a host also has a removal result.
- R-3YMM2 — Continue using the displayed host label where the existing notice path names an environment.
- R-QSNZS — Preserve the established attention-row navigation and focus behavior independently of the new notice path.

### Must change

The maintainer explicitly adopted Q2 including removal of the reserved gap and Q3 including the Forget outcome. These
edits implement those decisions. Keep unrelated clauses and add focused enforcement references. Record Q2 and Q3 under
the corresponding IDs in the prompt, environment and manager histories under `spec-lore/` per R-SMCM7.

- R-TRBNN in `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`. Current summary “the helm's answer that the removal
  carries on is no refusal and closes it (accepted gap in detail).” Current detail “Accepted gap: when an SSH host's
  removal fails after that answer, the reason reaches only the helm's log, and the row goes on saying that the removal
  is in progress, because such a host has no state of being deleted that its row could show.” Replace the continuation
  clauses by revising the summary to “Remove and confirmed **Forget this host** keep their questions open for timely
  refusals. A sandbox refusal offering to forget the entry replaces the question unless the user moved on (R-ZSN74). A
  continuing answer closes its question and clears the associated earlier Remove refusal. SSH Remove and confirmed
  Forget show neutral progress until the host goes, the matching late failure shows its reason, or a newer attempt
  supersedes the message. Machine deletion follows R-A7P8K.” Replace the detail from “When the helm answers at its reply
  bound” through the gap with “When the helm answers at its reply bound that work continues, close the matching
  question. For confirmed **Forget this host**, retire the associated Remove question or refusal dialog too. Cancel
  leaves that earlier refusal alone. For an SSH removal, including one sent without asking, and for confirmed Forget,
  show neutral progress on the host row. Replace it with the matching late failure reason or remove it when the host
  goes. An older result cannot clear or replace a newer attempt's message. R-1AZV3 governs the notice while Hosts is
  closed. For a host whose removal deletes its machine, the hosts list shows deletion and R-A7P8K governs late failure.”
- R-A7P8K in `crates/farhelm-helm/src/environment/CONTRACT.md`. Current “or stay listed with the reason only in the
  helm's log if it fails late. The check that offers it changes nothing, so the user chooses Remove again.” Replace with
  “or stay listed on late failure, with the reason on the row if the attempt is still current. The separate offer check
  changes nothing. If it times out, choose Remove again to repeat it.” Retain the separate offer check and existing
  reply bound. Replace the summary's “Late outcomes show in the next list read, the container check, the hosts list or
  the notices bell (in detail).” with “A late failure of the current confirmed Forget shows its reason on the matching
  host row. If the separate offer check times out, choose Remove again to repeat it. A late refusal to turn lingering on
  reaches only the helm's log. Other outcomes show in the next list read, container check, hosts list or notices bell as
  described below.” In the machine deletion detail replace “The reason is then in the notices bell, or in the seal
  record for a container whose seal the helm already knew (R-3575J).” with “The reason is then in the notices bell, or
  in the seal record with **Retry** for a sandbox or container whose seal the helm already knew when that Delete began
  (R-3575J).” This restates the existing scope of R-3575J.
- R-4S0RT in `CONTRACT/environments-sandbox-sessions.md`. Current summary clause “On failure Hosts shows the reason with
  Retry, and the sidebar attention area shows the reason and opens Hosts (**Details**) for retry.” Current detail “If
  deletion fails, Hosts shows the reason and waits for **Retry**, while the sidebar attention area shows the reason and
  offers **Details** to open Hosts for retry.” Its final sentence excepts late failures that leave the sandbox in its
  ordinary state. Replace the failure clause in both places and consolidate the final exception with it. “When a failed
  deletion leaves a seal record with a failure, Hosts shows the reason with **Retry**, and the sidebar attention area
  shows the reason and offers **Details** to open Hosts for retry. A whole-sandbox Delete without a known seal at the
  start returns the sandbox and its rows to their ordinary state on failure. A timely failure gives the reason in the
  reply (R-XTYXT), a late one in the notices bell (R-AJ1SR).” Preserve compact rows, hover help, Delete failed labels
  while awaiting Retry and unavailable actions during deletion. Routine wording alignment with R-9JJ4R, no sandbox
  behavior change.
- R-M97AP in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`. Current “A top banner is the red alert, except that a
  background download that was saved, and opened if that was asked for, uses the neutral style.” Detail includes “every
  other top banner”. Replace both style clauses with “A top banner uses the neutral style for a saved background
  download that also opened if requested, and for an SSH Remove or confirmed Forget that the helm says is still running.
  Every other top banner uses the red alert style.” Retain the existing notice restriction. Routine consequence of
  neutral progress throughout.
- `crates/farhelm-helm/src/manager/CONTRACT.md`, new rule (no current rule or ID). Add “For SSH Remove and confirmed
  Forget, the helm publishes a late failure for the matching host and attempt through the hosts list. Only the latest
  attempt across both actions for that registry entry can publish its result. This state lasts at most for the helm
  process and is discarded with the host.” This internal boundary follows the selected row design. Mint the ID at
  execution.

### Concerns

R-ZM4W8 and R-QMPWJ no. No new durable state, defaults, fixture formats, restart guarantees or running session
requirements. The internal GUI request and host view change together. Inspect manager, environment, GUI API, UI channel,
operations store and Hosts consumers and update constructors and any pinned fixtures together. Keep fields optional for
old callers. No older supervisor sees them. Existing destructive authority and credential boundaries stay unchanged.

R-3BX7G and R-6D400 are no. Supervisor and long-lived host wire formats and handovers stay unchanged. R-RDJKN and
R-C5698 are no. No site, installer, updater, or Mac bundle changes. No new agent CLI or terminal behavior, connections,
credentials, trust decisions, destructive actions or shared harness or provider branches. No new file claims or docs
mappings expected. Verify against the actual diff.

## Release note

No release note now; ask during the release.
