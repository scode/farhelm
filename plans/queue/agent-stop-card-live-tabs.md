# Show live status and open terminal tabs on agent Stop approval cards

## Start and resume

First verify that the nearest Git worktree or jj workspace containing the session's working directory is Farhelm (root
commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`). A Git file counts like a directory. On mismatch stop before writing
anything, including a log. Never try an enclosing checkout. Tell the user to start in Farhelm. Project paths are
relative to the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the absolute path of `log.md` in the record located after claim by
`cargo xtask records path plan/agent-stop-card-live-tabs` per `plans/.agents/outside-files.md`, "Files outside the
repository". If absent start fresh. Otherwise read it, reconcile actual VCS state and open PRs, and resume from there.
Start the resource watchdog below immediately after resume and before delegation.

## Goal and settled scope

An agent can ask to stop another session while its main program is working or a person is using a terminal tab. Give the
person answering that request enough information to see what they could interrupt. The maintainer settled item 54 on
2026-12-27 following Q1 of `product-council/decisions/2026-12-25-accept-six-edge-cases-review.md`. The exact decision is
under “Must change”.

Keep approval session-wide even when another run starts while the card waits. The status informs the decision. Only a
displayed zero adds a tab precondition. Leave the separate agent Restart dialog, user Stop, Delete, grant policy and CLI
syntax alone. No prerequisite, including `confirm-stop-work`.

## One draft PR

1. The sidebar feed can omit an unselected target. In `crates/farhelm-helm/src/approvals.rs`, enrich only the served
   copies of pending Stop cards on each approvals collection read, including every fleet invalidation. Use the existing
   helm listing with the same single-session filter used for an open session outside the query. Match the exact target
   entry UUID and session ID again on the resulting row. A sidebar filter or list cap must not hide an available target.
   Use a matching row even on a truncated host list. A missing or unreadable row means unavailable. Don't hold the
   approvals lock over reads, refresh from the supervisor per card or change the stored action, connection, expiry or
   approval ID. Carry only optional display facts on `ApprovalAction::Stop` in the shared GUI API. Derive the displayed
   classification with the row's effective Waiting logic, count open terminal tabs as user Stop does, and include
   freshness. Older payloads without facts mean unavailable. Include in-memory rows for identity-less hosts. Keep launch
   data and error strings out of this addition.

   In `crates/gui/farhelm-gui/src/approvals/` observe these pushed updates through the region's existing store
   observation. Keep the approval's identity, copy actions, program category and Stop heading naming both consequences.
   Show status and open terminal tab count together beside the target, in accessible text even in a small window. Use
   the session list's status words, including effective Waiting for Blocked and the exit code or explicit unknown and
   applicable stop annotation for Exited. Show no read or unread mark. Never fabricate a row. Error need not mean ended.
   Distinguish stale last-known information from unavailable data, including unclassified status, missing target and
   lost connectivity. Never invent zero or confuse another host's row with the target. Keep known fields useful
   independently. State plainly that even a replacement main program and all open terminal tabs will be stopped, and
   explain the zero-tab refusal when applicable.
2. Refresh while waiting without polling. Include the expanded Stop card's displayed status, count and freshness in
   existing answer arming. Restart the full 700 ms pause for **all** answers on each change, even at identical geometry.
   Only the newest pause can arm. Preserve existing list, movement, scrolling, double-click, focus and first-press
   rules. Reuse `prompt::ActionFrame` for the presented facts and answer availability. Bind input to the presented card.
   Ignore stale callbacks or unpresented controls, including keyboard and assistive presses. Use what the answering
   window showed when answered, never an initial snapshot, another window or an unseen refresh. A visible stale zero
   also counts. A positive count shown after rearming covers all tabs, including later arrivals. An explicitly
   unavailable count makes no zero claim.
3. In `crates/farhelm-proto/src/approvals.rs` carry that zero claim on the existing strict answer POST. Use an optional
   Stop-only guard sent for a displayed zero on Allow and either eligible Always allow choice. Omission preserves
   answers without a zero claim, including older cards that showed no count. An older helm must reject an unrecognized
   guard. Never retry unguarded. In `crates/farhelm-helm/src/approvals.rs` reject incompatible combinations (including
   Deny or another action) before taking a live card or granting permission. Preserve expiry, origin checks, grant
   eligibility and the single winning answer. Carry its guard through the verdict and approval wait to the Stop branch
   of `crates/farhelm-helm/src/agent_requests.rs`. Cardless permission bypasses make no display claim.
4. Use `do_stop_session` with the existing `SessionStopRequest.refuse_if_tabs_open` set from that answer. Retain the
   original target connection check, `refuse_if_agent_running: false` and `failed_run: None`. The supervisor already
   verifies no tabs under the session claim before teardown. Refuse without stopping anything if a guarded tab is open
   or absence cannot be verified. A tab opened and verifiably closed before that check alone cannot veto Stop. Keep
   existing launch safeguards. Return the concrete refusal to the agent and preserve truthful cleanup notices and
   unknown outcomes. No new supervisor protocol or preliminary tab check. In `crates/farhelm/src/agent_instructions.rs`,
   explain beside self-stop that after a displayed zero, inability to verify no tabs are open refuses Stop before
   teardown. Advise checking the session before trying again. A refusal after approval need not undo an Always allow
   grant.
5. In the same PR apply every “Must change” edit below, including history and enforcement references. In the GUI and
   helm approvals CONTRACT manifests pin the status promises each implements (R-NDD3T, R-AW509, R-A2A3P, R-ZXCRA,
   R-3N5WK, R-RSKP3 and R-ZKTPS). Also pin R-6PA0Z in GUI approvals for shell-neutral Stop wording. Declare the GUI
   prompt dependency and the helm session_list dependency for `aggregate::session_list`. Pin R-PHXYW and R-W9SPS in
   `crates/farhelm-helm/src/agent_requests/CONTRACT.md` for agent Stop results. Check the answer contract's participants
   and routing. Replace stale no-guard comments and test assumptions. In `crates/farhelm-proto/src/lib.rs` correct the
   StopSession tab and ended-agent field comments with references to R-399SH and R-1K60C. In
   `crates/gui/farhelm-gui/src/session_list/status.rs` scope the `live_with` comment to marks drawn from rows. Correct
   the stale no-conditions comment on `do_stop_session` in `crates/farhelm-helm/src/sessions.rs` by citing R-1K60C.
   Follow `review_feedback_queue/AGENTS.md` to close `review_feedback_queue/agent-stop-card-omits-running-work.md` and
   its index entry. Remove the covered TODO. Follow `AGENTS.md`, “Conventional Commits” and “Changelog fragments”, and
   `plans/.agents/executing.md`, "Executing one plan", step 8. Leave docs pages, docs screenshots and plan files alone.
   Check the `terminal-covered-link` GUI goldens in both themes. For intended changes to
   `crates/gui/farhelm-gui/tests/goldens.txt` follow the GPUI app goldens procedure in `.agents/validation.md` and
   `plans/AGENTS.md`, “Trivial fixes go in the work, not the report”.
6. Extend existing approval card, model, region and answer tests and proto and helm tests in the files above. Exercise
   the existing UI channel in `crates/farhelm-helm/src/ui_channel_tests.rs` with an unselected target outside the filter
   or list cap that changes without changing the sidebar. Test both a present and an omitted target on a truncated host
   list, and a blocked Unknown with zero tabs whose Blocked mark clears. Check a stable approval ID and a fresh pause.
   Update Stop constructors including `crates/gui/farhelm-gui/src/sounds/owner/tests.rs` without changing sound
   behavior. Cover a direct Error followed by a new run, distinct requester and target, status-only and count-only
   changes, unchanged refreshes, stale and missing data, repeated pauses, input before presentation and a race between
   displayed zero and dispatch. Cover guard serialization and rejection, all affirmative paths, denial, bypass,
   competing answers, a replacement run, a changed connection, nonzero consent and refusal without partial success.
   Verify existing supervisor coverage for open, unverifiable and closed tabs. Use deterministic state transitions.
   Follow `AGENTS.md`, “Tests and validation”, and `.agents/test-authoring.md`. Run the affected checks and focused
   tests, including spec routing and changelog validation. Make a separate documentation pass over every touched file
   using `scode-voice`. Cite external rules rather than restating them in comments.

## Execution and review

Use `jjstack` per `plans/.agents/executing.md`, "Executing one plan". Keep a small linear stack rooted at `main@origin`
or this plan's own open PRs on resume. Never build on another plan's PR. Use
`plan/agent-stop-card-live-tabs/<nn>-<short-name>`. Restructure corrections into their owning PR, even across runs.
Leave PRs open as drafts. Never mark ready or merge. Only the state script moves plans.

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Delegate no implementation unit to a weaker model or lower effort. Use your own model and effort
when parallel work saves time without losing quality. Isolate conflicting work in separate worktrees or jj workspaces
and integrate it yourself. Exempt the required resume check, Blocked question and report cold reads, spec-compliance
review and final wording review under the plans instructions, and the PR gate below. Use `scode-harness-shellout` when a
demanded model is unavailable natively.

Before finishing each PR launch **one fresh-context Opus high** reviewer with no conversation history or review skill.
Supply the resolved checkout root, range or bookmark, goal, private findings path and verbatim
`.agents/test-authoring.md` for tests. Review general correctness, bugs, edge cases, invariants, acceptance criteria,
design fit, simpler alternatives and language idioms. Write findings most severe first with file, quoted code, problem
and smallest fix. Change nothing else and touch no VCS state. Address findings before proceeding.

Before a substantial departure or another round of repeated repairs, reassess necessity with a fresh reader at your
model and effort. Reuse a suitable checkpoint. Supply request, decisions, outline, diff, proposed departure, reason and
rejected simpler option, and a private findings path. Give this charter.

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

Bound delegates to the outline. Have them report unforeseen dependencies, incomplete work and checks before building
anything beyond it. Decide routine forks including close in-scope reuse choices after reassessment. Log consequential
choices as DECISION with alternatives as they arise. Drop unnecessary machinery. Never ask the maintainer anything in
conversation, even an optional question or offer. If a required decision lacks an agreed fallback, including for wider
scope, weaker guarantees or omissions, record the tradeoff and block per `plans/.agents/executing.md`, “Executing one
plan”. Continue independent authorized work. Neither review nor logging grants permission. Remove superseded obligations
and checks when scope is reduced.

Finish when every draft PR exists, passes its gate and together they meet the goal and the latest Decisions entry if
any. Follow step 11 for stack review and wording. Close with the delivery report, including caveats and follow-ups.
Reporting is separate from achieving the goal.

## Resource watchdog

Resolve `scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Use Deno and `--status <file>`
for each command. Place `farhelm-plan-agent-stop-card-live-tabs-watchdog.json` in the executing checkout's parent,
outside the record. Run `sample` every 60 seconds with separate `--path` arguments for checkout root, home, system
temporary directory, status directory and session scratch. Restart with added worktree or build paths on other
filesystems. Missing paths use the nearest existing parent. Keep defaults. Disk alerts below 5 GiB (a quarter on disks
smaller than 20 GiB) or below both 10% and 20 GiB. Memory including cgroup limits alerts below both 10% and 4 GiB.
Expect one alert, repeats on each further quarter lost and one recovery.

Reconcile prior runs from the log. Stop a surviving sampler before replacement using recorded handles or its verified
status PID. Ignore other sessions' callbacks. Each session first prove delivery with fresh throwaway scratch files and
`--interval 5` through the real mechanism. Verify `--synthetic-alert` delivers ALERT, killing a sampler by its recorded
PID reports exit, and an observer armed first sees STALE within two intervals of a missed sample with `--stall-after 2`.
Stop the trials.

- Claude Code uses separate 30-minute Monitors, `observe` first then `sample`. Treat every line as a notification. On
  routine expiry or restart stop the peer and rearm both in order, then `check`. Unexpected exit is failure.
- Connected interactive Codex uses `skillette-codex-wake-on-exit` for separate `observe --exit-on-event` then `sample`
  runs. Check immediately. Callbacks arrive at turn ends. Observer exit 10 reports the first new event or newly stale
  heartbeat. Acknowledge and rearm it. On STALE also stop the hung sampler with `wake-on-exit stop`, inspect its
  `stdout.log` for alerts and restart it. Check again. Sampler exit is failure.
- Without verified delivery, including noninteractive Codex, log why and run a plain background sampler with boundary
  checks. Never poll, lengthen intervals or assume exit notifications deliver intermediate alerts. Missing Deno pauses
  launches.

Run `check` before every workload launch including after resume, at returns, PR boundaries and handoff. ALERT, WORSE or
shortage pauses launches. Free owned gated worktrees and caches, wait for or stop the responsible owned delegate, log an
unresolved shortage as a blocker. STALE, ERROR, unexpected exit or unreadable heartbeat or source also pauses launches.
Restore monitoring with one writer. Log repeated failure before a sample or persistent unreadability as a blocker and
defer retries to the next boundary. RECOVERED or FRESH needs only a check. Resume only on passing checks. Log handles,
run directories, paths and delivery mode. Carry monitor state in handoffs and stop owned monitors on completion via
TaskStop, wake-on-exit stop or the owned fallback handle.

## Spec compliance

Run the whole-stack review once before delivery under `plans/.agents/executing.md`, "Executing one plan", step 11 and
`.agents/spec-compliance-review.md`, "Repeating a review". An unlisted rule change needing maintainer approval blocks
without that approval. Verified local text and spec corrections do not restart ordinary review, reassessment or
unaffected runtime checks.

### Must honor

- R-C5WEG, R-6PA0Z, R-W22M9, R-CPAAY keep program categories and the bounded lookup with neutral fallback.
- R-TFNEP, R-0M53W, R-ZZXEG, R-57JZH, R-MQNF3, R-FBN7Q keep the manual accurate, including self Stop and refusals.
- R-W3QEM, R-DWECQ, R-NP5JC, R-1SZ6C, R-JTDPH, R-CD77R, R-15NM7, R-B37QE, R-6P0SX keep explicit full targets independent
  of selection.
- R-A2BX8, R-ZD671, R-48TET, R-DZJJT preserve older session references and entry binding.
- R-6CE4M, R-DCZBK, R-YART0, R-SKZ9H, R-VDBMV resolve before asking and keep the described target connection.
- R-NDD3T, R-AW509, R-2FVZK, R-A2A3P, R-XV0HA, R-ZXCRA, R-3N5WK, R-B8AVG, R-KAMR0, R-CF6Z6 preserve classification,
  including Waiting and Error.
- R-HSP22, R-4MQ7F, R-PR742, R-66338, R-F0H4X keep detection, cache and Blocked semantics.
- R-9X5HR, R-DS2K6, R-16ZZB, R-7P4ZT, R-2K9Y4, R-HEVXV, R-4J40Y, R-CTQCG, R-3WZXD keep paired rows, filters, cap and
  selection.
- R-SHJD9, R-ZE775, R-9V3WW, R-EH422, R-YAEY1, R-HV1DK, R-3FF5Q, R-Q2CWP keep reads local, keyed and feed-driven.
- R-G39MG, R-6XCCZ, R-898GY, R-97TAW, R-448M9, R-APDH7, R-1QVQG, R-AHFM9 preserve channel ownership and bounded waits.
- R-5MTN3, R-C8037, R-8F034, R-36NEP, R-BHMV9 keep shared types, identity and supervisor compatibility.
- R-59V36, R-17MA0, R-D243J, R-NK265, R-TA0MY, R-H800G, R-B403W use the current store and existing command ordering
  without replay.
- R-PMH0P, R-8H1WV, R-TV19V, R-NXJE0, R-J2DEK, R-ZGZWJ, R-ZT5HP, R-AVDHZ, R-WSGMQ keep the card readable, scrollable and
  answerable over dialogs.
- R-6DGH0, R-3YG60, R-KJ5VF, R-569FE, R-CEG08, R-2HHWP, R-S3PJN preserve arming, timing and input safety.
- R-FAE6X, R-V4DS0, R-XERM0, R-3PVQA, R-B9RH8, R-NCM7A, R-PBV73, R-7KPFS, R-BHA03, R-9KBGZ, R-N9C6S, R-NJES0 keep
  identities distinct, accessible and copyable.
- R-YNWCW, R-0FVHQ, R-8JN3P, R-EN4P4, R-P1QYF, R-J71VR, R-XBPQ5, R-4XB1H, R-8GH0R preserve focus and dialog input.
- R-G9KB0, R-TS3VJ, R-DT3YT, R-MSEN9, R-2SRFP bind consent to the presented facts and controls.
- R-T55JR, R-A4QZ1, R-7KJS4, R-SBZ3E, R-5939G name consequences, retain additional-tab coverage and keep sidebar
  safeguards and refusal semantics.
- R-RS4TZ, R-TFNPP, R-6QGPK, R-M77NW, R-2AJ7R, R-X4TWQ, R-BEJTJ, R-RH764, R-KT45S, R-BN9KY preserve authority and safe
  display.
- R-050NV, R-YB8NV, R-E5YEC, R-0HEFD, R-BHNCX, R-5V5T8, R-P5Y0N, R-RQJ4A preserve same-host eligibility.
- R-M9ZA5, R-Q0PSB, R-1G8HH, R-8W504, R-CBXAC, R-KWAT6, R-J5RH7, R-KVKSP, R-FBNMB, R-9FSRY retain grant scope, identity,
  ordering and late notices.
- R-3C414, R-6AHKM, R-DKHMF, R-23SV0, R-S3KVR, R-YB868, R-HFCDH, R-BYAJ2, R-H5JWD, R-E3YXW, R-E332F, R-2K7GT, R-P7K6N
  preserve a single winner and expiry.
- R-XC261, R-DYWG3, R-P0J9P, R-CH25D, R-2YMN1, R-WC0FH, R-5Y41Z preserve origin rechecks and confinement.
- R-1QASV, R-V6QWK, R-85V5V, R-86HKJ, R-TD4PH, R-B2QVC, R-Y06B7, R-D81RN keep shared dispatch and HTTP guard defaults.
- R-JGQCF, R-2ABHP, R-EY962, R-R9KTJ, R-YDVED, R-46B1R, R-KW9AD retain guard checks before teardown and launch
  safeguards.
- R-PHXYW, R-W9SPS, R-068V0 preserve agent-facing cleanup notices.
- R-7MK1E, R-9XYYK, R-657YV, R-AWNXH, R-4TE2D, R-XMMNT, R-Z74K5, R-Y967T, R-5G46G, R-S6GA7 preserve relay fencing and
  deadlines.
- R-8K281, R-56C4C, R-66SF7, R-MBTTZ, R-9972H, R-KC3RE, R-6DFVM, R-716X2, R-0GZCQ, R-R73TB keep CLI and failure
  semantics.
- R-SMCM7, R-STXSN, R-F64VS, R-4DGJ9 preserve decisions and reconcile contracts.
- R-C3KTG, R-07KG1, R-8F135, R-GHG95, R-62WE3 retain wire ownership and compatibility.
- R-AF06S, R-CA3FM, R-07RYQ, R-4J7VJ, R-01W00, R-R6TZG display real values safely.
- R-1CA9Z, R-4K6V3, R-8MRC4, R-6A4K7 preserve owner-driven updates.
- R-T2TN6, R-N05K3, R-T7BJX, R-HSMRA, R-VE9DD, R-RQX27 test actual frames and timing deterministically.
- R-SAMRN, R-A9CWW, R-P1Y6J, R-AX2C9, R-P3E9Z, R-83KZX keep stable identity and small-window scrolling.
- R-GF2M4, R-54J4H, R-613A0, R-9K1CK, R-RXA7R preserve focus and activation.
- R-MYHGM, R-H5R6G, R-9V7NV, R-5Z5D9 keep refresh and offline safeguards.
- R-PQZHY, R-SFGWP, R-RY5HT, R-HCTK3, R-YT23K, R-XRNS6, R-PT9X1, R-YDC47 keep seat, keyed operations and reset without
  replay.
- R-B6ZV0, R-CBH9A, R-Y0HXW, R-94YRK keep tab lifecycle, launch safeguards and user Stop intact.
- R-RSKP3, R-ZKTPS, R-20VZQ, R-N0Z5E, R-BDDCN keep exit details accurate and distinguish direct Error from exit.
- R-G6GBH, R-EYMQM, R-9K96Q, R-51HMW preserve read marks and permission boundaries.
- R-44NN4, R-JM7BE, R-MQYER, R-0XJD7, R-17MFR, R-39S32 respect host limits and freshness.
- R-E8PAW, R-V6CP2, R-6TQQR, R-ZJ8DX keep full session identities and the manual compatible.
- R-JEEEJ, R-M9ES0, R-CR7XB, R-W9PAV, R-A2RY0 retain sidebar confirmation, HTTP and result semantics.
- R-RS0C3, R-HHQBD, R-WEFWM, R-AAJ6Z, R-2RM4X, R-QK3AE preserve tab lifetime and separate Delete and Restart checks.
- R-FRGHE, R-2ZY9Q, R-PQ114, R-V21EK, R-ZTSHZ preserve scrolling and accessible identity.
- R-1AA63, R-1Q5TH, R-W4PPP, R-48FS7, R-2TZ5M, R-DRQ71 retain focus and presented controls.
- R-FV7FT, R-6667Z, R-NY4Y2 keep feed updates and command ownership.
- R-DS99D, R-5SAXR, R-2KP80, R-J5VZS retain Add host exclusivity and sound only new requests.
- R-AM9XZ, R-EAHTC, R-JGA9J preserve activity, slot and environment limits.
- R-765KA, R-PKF9T, R-VVQ91, R-2N1JJ, R-CWTPV retain explicit exceptions, isolation and owned work.
- R-Y8JWQ, R-5CS5T, R-0776A, R-7H7DZ, R-HECB1, R-JS9B1, R-5V0X2 preserve compatibility and local and remote parity.
- R-V4HZN, R-61YQM, R-KN8H1, R-5JN3H, R-DGZFS, R-W8FW7, R-X2PC1 preserve cache and memory-only listing semantics.
- R-9J13N, R-B6P9Y, R-CP674 keep routing and recording bound to the correct connection.
- R-G645K, R-F8C4B, R-08Z5Q, R-AMCX3 retain callback checks, UI ownership, action availability and announcement scope.
- R-E2H8W, R-NX2GG, R-2JEE1, R-B0G0D keep reply ordering, presented controls, prompt ownership and link coverage.
- R-C0PHS, R-F1QEG, R-41NWD, R-B77ZX keep explicit targets and local generated help.
- R-FFHBA, R-SZDSW preserve the control seat and grant checks.
- R-AMVY9, R-X79PX, R-7GK73, R-973R7, R-ECBZT keep unreadable rows out, retain status text and preserve the distinction
  between Blocked and supervisor-detected Waiting.

### Must change

**R-1K60C** in `CONTRACT/agent-cli-core.md`. Keep the verb and heading. Current summary and following paragraph.

> An approved agent stop stops the session's main program and closes all its terminal tabs; the card's Stop heading
> names both. Approval covers a new run started while the card waited (accepted).

> If the session restarts while the card waits, Allow stops the new main program. This is accepted because Stop does
> what the card says. It stops the session's main program (R-C5WEG) and closes all its terminal tabs. The card names the
> session without showing a status or identifying a particular run. The target connection must still match (R-YART0).

New summary reflecting the decision.

> The Stop heading names the session's main program and all terminal tabs that Stop closes. Approval covers even a new
> run while waiting and requires the same target connection. Show live status and open tab count, flag stale or
> unavailable information and briefly pause answers on changes. If the card shows zero when answered, refuse Stop if any
> tab is open at the check.

Replace the paragraph verbatim as confirmed by the maintainer on 2026-12-27.

> Approval covers the session, including a new main program started while the card waits. Stop ends its main program
> (R-C5WEG) and closes all its terminal tabs. Show the current status and open terminal tab count, identify stale or
> unavailable information, update both while the card waits and briefly pause answers when either changes. If the card
> showed zero tabs, refuse Stop if any tab has opened and is still open when Stop is checked. The target connection must
> still match (R-YART0).

Append the dated confirmation to `spec-lore/HISTORY.md` retaining the earlier new-run decision. Update `enforced_by` to
cite the revised no-guard test and live card and guard coverage.

The following edits follow directly from that decision. Retain all unchanged text.

- **R-4VRJV** in `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`. Replace “Any change to the waiting list's IDs, to
  the expanded request or to where its answer bar is drawn (scrolling of the region aside) restarts the 700 ms answer
  pause, and a newer pause replaces an older one.” with “Any change to the waiting list's IDs, to the expanded request
  (including the Stop target's displayed status, tab count or freshness) or to where its answer bar is drawn (scrolling
  of the region aside) restarts the 700 ms answer pause, and a newer pause replaces an older one.” In detail after “a
  more recent switch.” add “A change in the Stop information restarts the pause even when the buttons stay put.”
- **R-98CDX** in `crates/farhelm-helm/src/approvals/CONTRACT.md`. Keep “The GUI gets pending approvals as the UI
  channel's pushed collection (re-read on every feed bump) and answers by POST, which returns 410 once the request no
  longer waits.” Append “Refresh Stop facts independently of the sidebar query. Only an affirmative Stop answer may
  carry a zero-tab guard. Send and honor it for zero shown at answer time, including either eligible Always allow.
  Reject misplaced guards before taking the card or granting permission. Never retry unguarded.” After “through the same
  channel.” add “The served Stop facts follow the full target reference without changing the pending request. Absence of
  the guard makes no zero claim. Never drop a supplied guard.”
- **R-9BG71** in `CONTRACT/destructive-consent.md`. Append to the summary ending “Restart exception, in detail).” and
  insert before the detail's “The request carries the precondition matching what was shown” the following scope
  clarification, currently absent. “For an agent Stop card, a displayed zero guards against open tabs, but the displayed
  status never binds approval to an ended agent or a particular failed run (R-1K60C).”
- **R-399SH** in `crates/farhelm-proto/CONTRACT.md`. The summary currently says “Stop and Delete independently guard
  tabs and either an ended agent or (for a non-ended direct Error) the displayed failed run (never both)”. The detail
  says “a displayed direct Error requires the run check” and “Once `agent_ended` is set, the displayed row takes the
  ended-agent check like any ended session”. Append to the summary and insert before “A direct Error carries” in the
  detail the following exception. “An agent Stop card is the exception (R-1K60C). Its displayed zero guards tabs, but
  its status sets neither agent guard.”
- **R-12H9H** in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`. In detail replace “Every surface that draws a
  status,” with “Every surface that draws a status from a session row,”. Before “Lifecycle guards read” insert “The
  agent Stop card gets only the status classification, with the same `SessionRow::effectively_waiting` applied by the
  helm. It shows no read or unread state.” Keep the summary and lifecycle guards unchanged.

### Concern checks

- R-3BX7G yes for the optional Stop facts and GUI to helm answers. The applicable contracts are proto, grid,
  direct-agent and launch contracts, shared agent-relay and agent-credentials, durability-and-upgrades and helm
  approvals. Strict decoding protects the guard. No supervisor format, version or pinned stream fixture changes.
- R-6D400 no host wire or adoption changes. R-RDJKN no release site changes. R-ZM4W8 no persisted data or restart
  survival change. R-QMPWJ no new requirement for running sessions or resumed commands. R-C5698 no installer, updater or
  bundle changes.
- Agent-visible refusal and manual yes under agent-cli-core, CLI agent and agent-relay, without new syntax. Destructive
  consent changes under agent-cli-approvals and destructive-consent, with no new action, connection, credentials or
  grant authority. No new harness or provider branch.

## Release note

No release note now; ask during the release.
