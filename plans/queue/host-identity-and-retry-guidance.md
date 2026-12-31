# Explain duplicate host IDs and pin the existing Retry schedule

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7330, #7340, #7351, #7427, #7431, #7435. They are the
scope of this plan.

- **Container host checks.** Two identity errors point to “Hosts”, which can mean Settings → Hosts. Name the main
  window’s Hosts panel for Retry and Adopt. You still leave Settings to get there. From plan `settings-and-ntfy-ux`.
- **Connected Retry.** Correct the written rule and test a failed first attempt with a simulated clock. The app stays
  the same. Retry on a connected host can make up to six extra attempts over a little more than a minute before
  returning to 45-second checks. That small extra load buys faster recovery. An already unreachable host gets one
  immediate try before slow checks. From plan `host-connection-and-ssh-diagnostics`.
- **Duplicate entries.** Today Farhelm can call two entries the same machine and recommend removing the working one. In
  Hosts, session cards, setup and Update, explain the matching Farhelm ID. Verify who still holds it before naming an
  entry. If unconfirmed, suggest only Retry. For two SSH entries offer correcting the address or removing whichever
  entry you don’t want. Keep local and disposable host protections. From plan `host-connection-and-ssh-diagnostics`.

## Proposed implementation and verification

1. In manager.rs correct the comments and test the existing connected Retry with the paused clock. Make the fixture
   unreachable after connecting. With instantaneous failures expect attempts at 0, 1, 3, 7, 15, 30 and 60 seconds, then
   105 and 150. Retain unreachable, interrupted, frozen and retired cases. Leave policy and labels alone.
2. In Hosts, its progress card and the unavailable session card, use the current readable host list. Compare the raw
   Duplicate identity against other entries’ recorded IDs, excluding self. The former holder can adopt another ID and a
   third entry can take its place. Retained rows after refresh failure cannot confirm a holder. Reuse the identity
   phase, remedy and connection text including aliases, escaping and Open Hosts. In provisioning/service.rs use
   listed_twice’s existing registry read at refusal for setup and Update, including attach. Describe retained matches as
   historical and direct users to Hosts for current advice. Qualify any historical advice on the match still holding.
   Keep GUI and helm formatting separate. In podman_probe.rs point both ordinary identity errors to the main window’s
   Hosts panel and the host menu for Adopt when expected or Retry when unverified. Preserve the separate machine/account
   check.

Test confirmed, changed, removed and unverified holders across the named views and refusals, including protected kinds
and both Podman messages. Keep identity, adoption, clone recovery, Uninstall and separate session-operation refusals
outside this work. Resolve duplicate-advice-omits-removing-this-entry.md and trailing-duplicate-host-removal-advice.md
for covered cases. Narrow cloned-machine-called-same-machine.md to the remaining problem. Keep the separate Retry label
and launch refusal reports.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/host-identity-and-retry-guidance` after claiming. Follow plans/.agents/outside-files.md.
If it exists read the whole log, check it against VCS and open PRs and resume. Otherwise start fresh. Record
consequential decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-host-identity-and-retry-guidance-watchdog.json` in the executing checkout's parent, outside the record.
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
`plan/host-identity-and-retry-guidance/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections.
Keep claim and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for commit wording,
changelog fragments and validation. Keep website docs and screenshot specs out of scope. Remove every covered TODO in
the last PR.

Before finishing each PR, require one fresh-context **Opus at high effort** reviewer. Supply the actual repo root,
commit range or bookmark, acceptance criteria, private findings file and the following charter. Review the PR for
correctness, bugs, unhandled cases, broken invariants, adherence to the goal, design fit, simpler alternatives and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only the findings file.
Change no VCS state. Resolve findings before moving on.

The goal is complete when the open stack meets the criteria and latest Decisions and every PR has passed its gate.
Follow step 11 for the final whole-stack reviews and delivery report, then close under step 12.

Leave the effort brief, Status, direction, decisions, its review section and new TODOs to plan review. Stay within the
selected guidance and usability work. Leave changes to running work, permissions and user data for separate review. In
the delivery report reassess what this resolves elsewhere, whether a shared control would help and how much to take on
next, including stopping.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Run the whole-stack review once under plans/.agents/executing.md step 11. Apply “Repeating a review” in
.agents/spec-compliance-review.md. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected checks. Block on any unlisted change that needs maintainer approval unless a later Decision
covers it.

### Must honor

- R-FMHRZ keep the local entry fixed.
- R-NCM7A distinguish entry lifetime from installation identity.
- R-PBV73 use the current display name.
- R-FP9RZ use coherent host names across surfaces.
- R-VW8VG preserve registry-first ordering.
- R-H7FQC edits still initiate an active window.
- R-2K0SM retired actors still revive.
- R-B3258 only explicit adoption changes identity.
- R-3XSY1 check the identity shown at adoption.
- R-6E0GJ fail closed without a previously recorded ID's confirmation.
- R-DRFP1 never advise adoption for an unverified identity.
- R-VDBMV keep the client and state coherent.
- R-MBSGY keep management reply bounds.
- R-542A7 retain the six waits and 45-second cadence.
- R-DG7E9 distinguish active windows from single probes.
- R-Y54PP never retry a frozen duplicate on a timer.
- R-D77PC keep the attempt budget.
- R-6Y9YG treat expiry as ordinary failure.
- R-PGBW2 preserve active versus background stage reporting.
- R-JPS6M retain first contact and import rules.
- R-W3F3H never merge identities silently.
- R-PHTF0 preserve transactional exclusive identity ownership.
- R-S5F87 retain the dialed configuration guard.
- R-FPR86 preserve one-use plans and revalidation.
- R-89MR5 preserve refusal-triggered connection refresh and exceptions.
- R-SWJ9D preserve Attach sign-in handling.
- R-NDRWS keep duplicate destination and alias checks.
- R-PHV9M retain discovery coordinates.
- R-36WYV never trust a skewed hello for identity.
- R-DMXPN keep skewed-host Update behavior.
- R-J8T4P never reset a clone's ID.
- R-E7B3B keep the probed entry UUID.
- R-3YN10 refuse stale discovery.
- R-0GR9Q use exhaustive host capabilities.
- R-H9ZJQ keep provider comparisons out of shared code.
- R-C2J4H keep provider UI wording centralized.
- R-QDM1V distinguish ordinary SSH from disposable hosts.
- R-T7Y68 keep one diagnostic path for sandbox rows.
- R-25TBR preserve adoption's invalidation.
- R-B0FVE check Podman only on local and ordinary SSH hosts.
- R-6ZS6K keep new work blocked on identity refusal.
- R-A7PQ3 keep connection settings checks.
- R-7X33P preserve verified place ownership.
- R-96VWX preserve unused claim release.
- R-Q0BDK keep place diagnostics masked.
- R-PDTPC keep sandbox-specific remedies.
- R-1435D refuse copied supervisor state.
- R-NA0CR no sandbox retargeting or ordinary removal.
- R-DMMTA never connect through refused copied state.
- R-GZX6D compare raw IDs and escape diagnostic copies.
- R-MX1T3 preserve sign-in freezes.
- R-RMEXQ retire withdrawn connections.
- R-N2MWH preserve unreachable probe reporting.
- R-85V5V never queue operations for duplicates.
- R-SCV1R preserve stale detail.
- R-F2WFM never configure forwarding for duplicates.
- R-YAEY1 a failed read cannot prove removal.
- R-EH422 use whole current entries.
- R-HV1DK keep pushed reads passive.
- R-3FF5Q preserve feed invalidation.
- R-N7GHQ avoid slow work to identify an owner.
- R-VDHBP, R-NEN0F, R-NQMYN, R-MXNY1, R-T9NMW — Keep adoption and destination-change semantics.
- R-SD8RV, R-G048R, R-3YMM2, R-G5AX6, R-9V9W1 — Preserve aliases and exact diagnostic labels. Never match by display
  name.
- R-ZXKT0, R-G12EN, R-NJ35R, R-JM5AR, R-S6JK2 — Keep retargeting and removal limits and effects.
- R-HJNNB, R-K0SBY, R-FNM4N, R-FAQTN — Preserve retries, waits and diagnostics.
- R-Q4HRN, R-7M61P, R-NBDPZ, R-CM77P, R-S21X7, R-JPHQX, R-1AZV3, R-7RRYK — Keep panel, progress and refusal behavior
  including last-read rows.
- R-08DR0, R-9V7NV, R-5Z5D9, R-9BKQW, R-818J3, R-R6TZG, R-RVVD7 — Keep the applicable card actions, focus, accessible
  messages and import guard.
- R-CWJ7Q, R-EC0HD, R-31EF2 — Keep the two identity checks distinct and retain existing container access.
- R-07RYQ, R-ZTSHZ, R-7KPFS, R-BHA03, R-9KBGZ, R-V21EK, R-N9C6S — Preserve escaping, isolation and comparison spelling.
- R-C3KTG, R-07KG1, R-PQZHY, R-H800G, R-NY4Y2, R-E2H8W — Read the pushed registry without caching another owner.
- R-1CA9Z, R-T2TN6, R-8MRC4, R-G645K, R-RQX27 — Keep shared GUI ownership and deterministic testability.
- R-72Z0W identifies the main Hosts surface.
- R-G8CKR places SSH destination in Host settings.
- R-2CT9W keeps local discovery separate.
- R-8E43S keeps local missing-supervisor recovery.
- R-QPEP8 preserves separate takeover handling.
- R-R1GH5 keeps results with the originating entry.
- R-9AFPY protects sign-in answers.
- R-YQD2C keeps import blocked by unresolved local conflicts.
- R-PD32Z preserves check projection.
- R-W9HNJ preserves collection availability.
- R-3K9DF keeps raw values for comparison.
- R-PJQMQ preserves the missing local supervisor's sole remedy.
- R-NBDPZ, R-QSNZS — show remedies and keep the displayed failure copyable through retries.
- R-CM77P, R-1JGF5, R-S21X7 — share current detail and keep the preview exception.
- R-Q4HRN, R-TK8NV — leave navigation to the user.
- R-1AZV3, R-7RRYK, R-JPHQX, R-XJVWX, R-ZCG2R — retain failure notices, expansion and identity problem indicators.
- R-ADE27, R-6WP69 — keep failure explanations and the ordinary Update surface across warning changes.
- R-39HEM, R-ZXJSR — retain automatic update skips and retry limits.
- R-RZVT2, R-KA1G1, R-JB59X, R-P5MAK, R-G0382 — preserve selected-entry Remove and Uninstall guards.
- R-FPR86, R-945YG, R-PHV9M — preserve confirmation and target rechecks.
- R-NDRWS, R-KT1WH — keep exact Add conflicts distinct.
- R-36WYV, R-DMXPN, R-0AYHN — no trust from skew.
- R-PQZHY, R-H800G, R-VBSGD, R-4NHYT — use the pushed store and typed markers.
- R-7KPFS, R-BHA03, R-3K9DF, R-9KBGZ, R-V21EK, R-N9C6S, R-95RYK, R-GZX6D — compare raw IDs, escape and isolate displayed
  evidence.
- R-EKE6Y, R-PD32Z, R-25TBR, R-DW79S — preserve probe behavior, adoption invalidation and launch timeout diagnostics.
- R-S6JK2, R-H69T6, R-45WQF preserve resource and removal guards.
- R-DNXMR, R-8A4M7, R-CNTV1 preserve per-host probe status and warning behavior.
- R-PD32Z, R-EKE6Y, R-25TBR, R-Y8CT1, R-88QNM keep probe privacy, invalidation and build distinction.
- R-STXSN, R-SMCM7, R-F64VS, R-4DGJ9 — preserve confirmed startup behavior and reconcile the recorded decisions.
- R-48XTJ — keep each provider decision in its exhaustive home.
- R-KT45S, R-569FE, R-BN9KY, R-CZJE4, R-S4PS3 — treat reported IDs and names as untrusted evidence. Preserve escaping,
  redaction and host isolation.
- R-S2AWK, R-D81RN, R-DA25B — use the helm registry for ownership, preserving disposable host lifetimes.
- R-AXJCJ, R-0GZCQ, R-KJ5VF — give usable in-app advice and keep identical actions consistent.
- R-2N1JJ, R-X0VQ2 — preserve existing retry behavior and diagnostics.
- R-CC2S1, R-7H7DZ — preserve local import refusal and version mismatch recovery.
- R-TVFTQ, R-5JEKM — keep discovery first and reuse an answering supervisor.
- R-67TBP, R-39HEM, R-6WP69, R-ZXJSR — preserve individual Update outcomes, exclusions and automatic retry limits.
- R-ZCG2R, R-FVDZW — retain the actual failed step or run reason in Hosts.
- R-X4H7J, R-RZVT2 — preserve uninstall refusal and separate Remove offer.
- R-3SF5E, R-J9RA4, R-TNCXY, R-0FP2B, R-EA7E2 — preserve greeting, installation identity and supervisor ownership
  decisions.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

In crates/farhelm-helm/src/manager/CONTRACT.md apply R-AGKEP with the timing test and the remaining changes with the
guidance.

- R-AGKEP summary, current “An explicit retry makes one attempt and returns to the re-probe cadence; on a connected host
  it is a real reconnect. During a user's retry of an unreachable host, the host stays unreachable. The hosts list
  reports the running attempt and any failure. An interrupted attempt clears the report (R-N2MWH).”

  Proposed “Retry on a connected host drops the connection and starts a fresh active window (R-542A7). On an unreachable
  host it makes one immediate attempt, then returns to 45-second checks if still unreachable. During that probe the host
  stays unreachable unless the phase changes. The hosts list reports the user's running probe and any failure.
  Interruption clears the report (R-N2MWH). Other states follow R-DG7E9.”

  Detail current “A retry is the same restart as an edit without the fresh active window.” Proposed “Dropping a live
  connection earns the usual active window (R-DG7E9). If the immediate attempt fails, up to six more attempts follow
  before background checks resume. The waits add up to a minute, plus the time the attempts take. Retry alone gives an
  already unreachable host no fresh window.” Keep the rest. Authority is the adopted Connected Retry decision, R-542A7,
  R-DG7E9 and R-N2MWH. In R-DG7E9 in manager/INTERNALS.md replace “losing a live connection” in both occurrences with
  “losing a live connection (including Retry on a connected host)”. This is already covered and requires no new
  exception.
- R-SKZ9H summary current “A row's connection is always in exactly one state, and the refusal states stay distinct from
  unreachable (list in detail).” Proposed “A row's connection is always in exactly one state. Refusals stay distinct
  from unreachable (list in detail). A duplicate records the collision at detection. Name another entry only when its
  current claim is confirmed (R-JWFRY).”

  Detail current “**duplicate**: this entry's identity is already another entry's; frozen like identity-mismatch,
  connecting nothing until a Retry, an edit of the entry or a helm restart asks again, while the entry stays visible
  naming the other one;” Proposed “**duplicate**: another entry held the reported Farhelm ID when checked. The entry
  stays visible and frozen, connecting nothing until Retry, a connection edit or a helm restart asks again. The recorded
  collision alone cannot establish who still holds the ID. Follow R-JWFRY for naming and remedies;” Authority is the
  adopted Duplicate entries decision and R-PHTF0.
- R-K156Q detail current “An entry that recorded one install and now reaches another entry's machine is therefore a
  duplicate.” Proposed “An entry that recorded one install and now receives an ID another entry holds is therefore a
  duplicate, even if the installs are on different machines.” Summary and remaining detail unchanged. Same authority and
  unchanged ordering. No history retirement. The manager history confirms R-542A7's cadence, and R-DRFP1's kind
  restrictions remain intact.

In CONTRACT/hosts-connection.md apply these changes to the named guidance surfaces.

R-JWFRY current summary

> An entry reaching a machine another entry holds connects nothing, names that entry and asks the user to fix one, where
> there is a safe way to (detail); Farhelm never connects two entries to one machine or resolves this on its own. Once
> the other entry is gone, Hosts and setup or Update refusals ask only for Retry for every host kind.

Proposed summary

> Farhelm refuses a second connection for a Farhelm installation ID another entry holds and never resolves the conflict
> on its own. Hosts, the unavailable session card and setup and Update refusals explain the matching ID without claiming
> the machines are the same. Name only a confirmed current holder. Otherwise suggest only Retry for every host kind. For
> two SSH entries suggest correcting the address or removing whichever entry the user doesn’t want. Keep the local and
> disposable host limits in the detail.

Current detail under “Two entries never share a machine”

> The entry says which entry holds the machine, by name, and asks the user to remove that entry or change this one's
> destination and then press Retry. When the other entry cannot simply be forgotten (the computer Farhelm runs on, which
> has no Remove, or a sandbox or container, whose removal deletes it), it asks the user to remove this entry or change
> its destination instead. An entry without a destination to change names only what it has: a sandbox or container
> offers deleting itself, and the computer Farhelm runs on offers only removing the other entry, where that merely
> forgets it. Where not even that is possible, the entry names the other one and gives no advice. Once the other entry
> has been removed, the entry says so and asks only for Retry, whatever the kind of host, and so does the refusal of a
> setup or Update.

Proposed heading “Two entries cannot connect under one Farhelm ID” and detail

> A refusal can outlive the other entry’s claim. It may have been removed or adopted a different ID. Check which other
> entry currently has the reported ID on record before naming it or suggesting a fix. If that cannot be confirmed, give
> only Retry advice, including in the progress card. A missing match alone doesn’t establish that an entry was removed.
>
> For two ordinary SSH entries, suggest correcting the wrong address or removing whichever entry the user doesn’t want.
> If only the refused entry is an SSH entry, suggest changing its address or removing it. For a refused local or
> disposable entry, suggest removing the other entry only if it is an ordinary SSH entry. A refused sandbox or container
> may also offer its own Delete. Never suggest deleting the other sandbox or container or removing the local entry.
> Where no fix applies, name the confirmed holder without advice. Retry applies to the refused entry if kept. Container
> host restrictions still apply (R-S6JK2).

Keep enforcement targets current if tests change names.

R-0JSSM current detail sentence

> What counts as already present is the destination exactly as typed, plus R-JWFRY's identity check, which refuses a
> second entry reaching a machine another entry holds.

Proposed

> Farhelm checks the exact destination before contact. R-JWFRY separately covers a reported Farhelm ID another entry
> holds.

In CONTRACT/hosts-supported-setup.md keep the R-X4HJ6 summary and amend the detail.

Current “For a duplicate, Hosts names the entry that already holds this computer so the user can remove an extra SSH
entry and choose Retry on the built-in entry.”

Proposed “For a duplicate, the window stays open so the user can follow the instructions in Hosts (R-JWFRY).”

Keep the case of a confirmed SSH holder in R-JWFRY, including removing the extra SSH entry and choosing Retry on the
built-in entry. The adopted December 30 decision and the December 26 startup confirmation together determine this.
Record the December 30 confirmation against the changed guidance and retry rules per R-SMCM7.

### Concern checklist

- R-3BX7G no wire or hello change. No snapshot fixture or default changes.
- R-6D400 no cross-build adoption, replay, checkpoint or terminal host change.
- R-RDJKN no site fetch or feedback change.
- R-ZM4W8 no stored state or restart semantics change.
- R-QMPWJ no running session paths or accepted inputs change.
- R-C5698 no installer, updater, Mac bundle or publication change.
- CLI and terminal — no taught commands, flags, parseable outputs or terminal behavior change.
- Connections, credentials, trust and destructive actions — no new ones. A test pins existing retries. Advice grants no
  authority.
- Provider or harness branches — none needed beyond existing exhaustive helpers.
- Short UI operations — no new operation or overlap. Reuse current pending/refusal handling. Settings still closes
  before the user goes to Hosts. Setup and Update are existing long-running remote work with per-host progress and busy
  gates.

## Release note

No release note needed.
