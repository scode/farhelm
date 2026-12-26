# Return to recent Farhelm conversations without replay

## Goal and settled choices

Keep the five most recently visited Farhelm interface conversations attached, including the open one, so switching back
to a connected conversation skips transcript replay. Preserve pending work and leave terminal sessions alone. Skip
benchmarks.

The maintainer saw catch-up even on switching straight back and chose “skip the benchmarking” and “pick five as the
number for now. It'll be easy to change it later.” Count visits, including the selected conversation. Keep the limit
easy to adjust in code. Leave byte budgets, persistence and performance measurement for later. The outline below
proposes how to meet that request under the existing rules. Use Opus High for implementation review.

## Implementation outline

One desktop PR after `keep-typed-messages.md` lands (it changes who owns unsettled messages). Use the landed protection
predicates and tests. Extend the session pane's existing parking path. It already keeps a live conversation while a send
settles. The new reason to retain one is a recent visit. Keep the conversation and its stream together. A second
transcript, background replay or a screenshot would introduce a second source of truth. Don't keep extra shell viewers
merely to save a conversation. They can carry substantial scrollback and receive clipboard writes. No new persistence,
subscription protocol, setting, byte estimate, pressure monitor, timers, telemetry or benchmarks. Five bounds ordinary
views, not memory or the number of outstanding requests.

1. In `crates/gui/farhelm-gui/src/session_pane.rs`, put a small ordered list of distinct full session keys alongside the
   parked owners in the same UI session lifetime (PerSession). Use one named limit of five. Count a visit when the
   selected session actually has a direct main surface, including startup, a late row resolving the kind, and a return
   while a shell tab is chosen. A selected retained conversation behind an unavailable card also counts. Move its key to
   newest once. No preloading, no shared preference changes, no promotion by background output, store refresh,
   settlement or reconnect. A terminal visit neither consumes nor clears a slot. The selected conversation counts,
   leaving four others, or five hidden while using a terminal. Never evict the incoming selection during handoff.
2. Keep one owner per key. Reuse SessionPane::park, pruning and return, separating protection from recency. Keep the
   entire parked TerminalSet exactly while required today for submitted work, answers, retractions, returns and
   qualifying notes, even outside the five. Preserve the distinction between a reason to park on departure and a reason
   to stay parked until first return, including ended runs. When protection ends keep just the direct view if still
   recent, otherwise release immediately. Losing rank removes only the ordinary reason. Never promote an older protected
   session to fill a vacancy. Observe settlement only on protected sets. Scope settlement callbacks to the actual parked
   owner so a late callback cannot discard a replacement. Drop obsolete subscriptions and release evicted owners and
   their streams. Eviction never stops the agent.
3. For ordinary retention keep the live DirectAgentView entity and its attachment lease, letting the shell viewers and
   strip go as on an ordinary departure. Reuse TerminalSet construction in `terminal/set.rs` with the retained main and
   lease supplied before opening anything. Share notice holds between new and returning views. Have the direct view emit
   its measurement after layout and the current set subscribe (R-0M22M). Drop the subscription when the set goes, ignore
   measurements from an earlier mount and fit using current metrics. Restore the remembered tab through existing roster,
   fit, fallback, command guard and focus logic. Protected whole-set returns still use Parked::bring_back. Preserve
   tunnel sharing and transfer completion notices. Do not create extra PTY attachments, keep hidden shell streams for
   recency, or close shell processes.
4. Run existing departure cleanup for both reasons, including tab_hidden, hide_shown_terminal, left_for_another_session
   and voice interruption. Keep receiving bounded updates without drawing, ticking visible clocks or accepting new user
   input. Background events never mark a session seen or originate attention. Honor already accepted actions, including
   a startup interrupt, and trailing attention owed for real interaction. Preserve the normal draft, history, recording,
   attachment, question, approval, slash choice and transfer rules. Re-arm presentation and input guards on return.
   Allow no stale press, automatic answer or duplicate send. Keep scroll and follow semantics as for a hidden tab. A
   healthy return uses the current model immediately with no new open or catch-up state. A genuine loss still shows
   honest status and follows existing retry rules, including the immediate return nudge without duplicating a live or
   dialing stream.
5. Reuse parking_over and the pane's store follower for both retained forms and their keys. Prune on proven removal,
   retirement, recovery card, or incompatible surface kind, including while hidden. A filtered or cut listing alone
   proves nothing about a hidden session. Preserve R-269TH’s exception for an answered query naming the open session. As
   in TerminalSet::follow_tabs require a real row to infer a kind change. Never take main_kind's missing-row Grid
   default as evidence against a retained view. Never mount behind an unavailable card on entry. Respect existing inert
   handling for a host lost on screen. Reset, displacement or window teardown releases every retained owner and forgets
   order. Respect existing run transitions and stale event fences on Restart, Replace and clear. No reuse across host
   entries or UI sessions. A miss opens normally.
6. In the same PR align R-CZFGC, R-75PZX and R-G4KWT with both retention reasons, eviction, shell ownership and
   restoration. Record the visit and warm return promise in R-SXBM3. Apply the edits in Must change below. Reconcile
   summaries, details, enforcement links, changed lifecycle comments (including question_dock.rs at question_refused)
   and stale test names. Remove the assigned TODO.

## Evidence for execution

Use deterministic GUI fake streams in session_pane/tests.rs and terminal/set/tests.rs. Count opens and observe drops,
entity or lease identity, and displayed state instead of measuring time. Replace the obsolete unconditional direct drop
assertion and separate tests proving mandatory retention from ordinary hits by forcing capacity pressure.

- Leave A without a send, deliver a reply while hidden, return and see it once with the same live stream and no
  connecting frame. Include switching before ready. Exercise A B C D E A F with background traffic to B. Only B loses
  its slot. Reopen B cold. Check repeated visits, terminal interleaving, late kind and identical bare IDs on two hosts.
- Force a protected oldest session past five. Verify settlement exactly once, retention until protection clears, release
  outside the list and direct-only retention inside. Cover a still-protected return, notes, a stale callback and
  repeated switches. Keep typed messages and held answers safe.
- Exercise remembered shells, no background grid retention for ordinary visits, resize on return, focus, hidden output
  without attention, canceled presses and guarded questions. Reuse existing tests where they prove the behavior. Verify
  loss and return, unavailable entry, deletion versus filtering (including return before the row reappears), recovery,
  reset and displacement. Run relevant pane, terminal set and direct agent suites. No vendor turns or live install.

## Execution

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. First verify that the nearest Git
worktree (.git file or directory) or jj workspace enclosing the working directory is scode/farhelm. Never search past a
mismatch. If wrong stop before resume, write nothing, and report that the goal needs a Farhelm checkout. Paths are
relative to that root. After claiming use `cargo xtask records path plan/recent-agent-views` per
`plans/.agents/outside-files.md`, “Files outside the repository”. Immediately invoke `agent-resumeable` on the absolute
path of log.md in that record. Missing means fresh. Otherwise read it all and reconcile with VCS, open PRs, current
Decisions and the resume check before continuing.

### Resources

Immediately after resume, before delegating, start your own watchdog. Resolve the installed scode-build-goal skill's
`scripts/watchdog` by realpath and use Deno. Put `farhelm-plan-recent-agent-views-watchdog.json` in the executing
checkout's parent, outside records. Reconcile earlier monitors first. For a fresh heartbeat stop the previous sampler
via recorded handles or its confirmed status pid before replacing it. Never run two writers. Log handles, delivery
method, status and watched paths, carry them across handoffs, ignore unrelated callbacks and stop owned monitors on
close.

Use `sample --status <file>` every 60 seconds with one `--path` each for checkout root, home, system temporary
directory, status parent and scratch. Restart with extra worktree or build filesystems added. Defaults alert below 5 GiB
free (one quarter for disks under 20 GiB) or below both 10% and 20 GiB, and below both 10% and 4 GiB available memory
including cgroup limits. Expect another warning per quarter lost and a recovery event.

- Claude Code runs `observe --status <file>` then sample in two 30-minute Monitors. Act on every line. Expiry warnings
  are routine. On rearm or restart stop both, restart observer first, then check.
- Interactive Codex uses skillette-codex-wake-on-exit for two separate runs, observer first with `--exit-on-event`, then
  sampler. Check immediately. Acknowledge callbacks by owned handles. Observer exit 10 reports an event or stale
  heartbeat. Rearm the observer, on STALE stop the hung sampler by handle, inspect its stdout for alerts and replace it,
  then check. Sampler exit is a failure.
- First prove delivery each session on separate scratch status files at `--interval 5`. Require ALERT with
  `--synthetic-alert`, exit after killing the test sampler by status pid, and STALE within two intervals after a missed
  sample with observer first and `--stall-after 2`. Stop throwaways. If unsupported, one-shot or verification fails, log
  it and use a background sampler with boundary checks. No timer polling.
- Run `check --status <file>` before every workload and at every boundary, including resume. Pause launches on shortage
  or monitor failure until healthy. Reclaim only owned gated worktrees and caches, wait for or stop responsible
  delegates. Restart failed monitoring after stopping any hung writer. Log a blocker if Deno is missing, resources
  cannot be recovered, a sampler dies twice before a sample or a source stays unreadable after restart. Retry persistent
  failures only at the next natural boundary.

### Work and reviews

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. Block before dependent
work on an unresolved active-mode conflict. No weaker model or lower effort for any decomposition. Consider same-model,
same-effort agents when faster without quality loss. Isolate conflicting writers in separate worktrees or jj workspaces
and integrate their results yourself. Prefer native agents and use scode-harness-shellout when unavailable. Required
resume, block and report cold reads, spec reviews and conditional user-facing text review are exempt per
`plans/AGENTS.md`, “Sub-agents this file requires”.

Use jjstack for a small linear draft stack on main@origin or this plan's own resumed PRs only, bookmarks
`plan/recent-agent-views/<nn>-<short-name>`. Follow steps 6–12, including claim and record checks before pushes. Keep
the step 6 base. Rewrite the owning PR even on resume instead of stacking corrections. Never mark ready or merge. Change
queue state only through its script. No edits under plans, website docs pages or screenshot specs. Follow AGENTS.md
“Tests and validation”, “Conventional Commits” and “Changelog fragments”.

Before finishing each PR require one fresh-context Opus High agent. Give the actual checkout root, range or bookmark, a
private findings path, the goal and this charter. Review the PR for correctness, bugs, missed cases, broken invariants
and acceptance criteria, design fit and simpler alternatives, and idiomatic code. Write findings to the named file in
descending severity, each with file, quoted code, problem and smallest fix. Edit nothing else and touch no VCS state.
Resolve findings before proceeding.

Before a substantial departure or another repair round on a repeatedly corrected component, commission a fresh review at
your model and effort. Reuse a suitable checkpoint. Supply the original request, decisions, outline, diff, proposed
departure, need, rejected simpler option and private findings path. Bound delegates to the outline. Have them return
unapproved mechanisms unimplemented with dependencies, checks and gaps.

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

Resolve routine forks, including close reuse choices within scope after review, logging major decisions as DECISION with
alternatives as they occur. Remove unjustified machinery. Apply scope reductions to code and checks. Never ask in chat,
even optionally. Put possible follow-ups in the report. For scope expansion, weaker promises or dropped requirements
without prior authorization, finish independent work then block per step 10. A log or review cannot authorize a change.
Done when the open PRs meet all acceptance criteria, pass their gates and satisfy the latest Decisions. Delivery is the
closing step.

## Spec compliance

### Must honor

- R-QDBET R-5HAG9 R-48XTJ R-K9N6P R-GB343 R-VVQ91 R-K1MAG — Rust, route by surface, keep terminal and direct roles
  distinct and existing harness interfaces unchanged.
- R-GQR9N R-CZJE4 R-2N1JJ R-0GZCQ R-BN9KY R-KT45S — session work survives eviction, failures remain visible and local,
  preserve trust boundaries.
- R-C8037 R-VQKYV R-B37QE R-PFA82 R-XBJDM R-J76YW R-30C28 R-2N7QS — full identity, reset and displacement invalidate
  owners and callbacks.
- R-TA0MY R-EKCCH R-3WZXD R-51X61 R-4J40Y R-CTQCG R-09JCZ R-M95F6 R-FVEH4 — current store drives the open session,
  startup and shared visit history unchanged.
- R-9V7NV R-GBEB2 R-269TH R-G9MQX R-ZA9CQ R-H7K1G R-KFDYW — honor pushed removals, replacement and partial-list proof.
- R-0Y33Y R-11XY6 R-B7W3Y — only real interaction generates attention, owed trailing signals still fire.
- R-ZW3YM R-BQP53 R-S4T8H R-08DR0 R-WHJ9X — recovery excludes main, unavailable entry mounts nothing and mounted loss
  stays inert.
- R-58N4A R-48MNQ R-RSRBF R-48NJ4 R-GTBE3 R-FCWQN R-GRV1B R-MSPRF R-NVPBC R-MGAHC R-QN2WF — nudge retry waits on return,
  preserve ordering, stopped states, fault counters and real catch-up validation.
- R-QFYPG R-CQ5K5 R-6A50T R-ZE9PQ R-J75PP R-6BWN3 R-RRTQ6 R-VVYHG — reuse lease, one snapshot per attach, respect
  detachment, replacement and bounded host history.
- R-5H8MK R-7HFD2 R-0BN45 R-2VD3M R-NQFDG R-Z88Y9 R-W8CDF R-X6VMT R-F9MX6 — shells survive, restore eligible choices
  only, honor sizing, silent exits and fallback.
- R-HD5JQ R-GWJA3 R-VTMCW R-Z8SP5 R-KGT1P R-T9ZRX R-DKAHM R-M0DN7 R-X3S14 R-J71VR R-XBPQ5 R-C6Q1P R-895Y0 — preserve
  focus coordination, modal traps, tab reveal and close guards.
- R-TS3VJ R-2TZ5M R-45WFZ R-PT006 R-N40W8 R-YC4WY R-P8XKC R-QHC43 — preserve actual presentation checks, fresh
  permission and question guards, answers and command choices.
- R-ATSYP R-DBDAA R-A70GF R-F8PMQ R-MQKCY R-22S1P R-37E83 R-2P4J5 — preserve delivery, interrupt, drafts and recordings.
  No resend.
- R-P2FZ3 R-3WY57 R-0STE1 R-0HQSX R-F20D9 R-S3PJN R-43P5B R-6JJR1 R-67S0N R-WZMRH — live stream model, no cached
  rendering, hidden clocks off, truthful readiness, ages, folds, safe host text.
- R-Q52B9 R-XJGTX R-KG94Z R-GJ3JZ R-99F5K R-05VEM R-DVRZ1 R-9XT34 — current size, preserve transfer notices, disclosure,
  tunnel ownership and gesture cancellation.
- R-MQ0PF R-14Z7Z R-1JGRX — filtered selection, link press cancellation and tunnel sharing.
- R-0M22M R-6A4K7 — child-to-parent measurement after layout goes through events subscribed to by the current set. No
  parent update from a handle held by the child.
- R-1CA9Z R-T2TN6 R-HSMRA R-RQX27 R-N05K3 R-7RVP9 R-S6GA7 — existing GUI ownership, fake streams and deterministic
  tests.
- R-BNSTJ R-FF3JB R-D7EJM R-KD04V R-PT9X1 — unavailable hosts, preference lifetimes, displacement and reset.
- R-H800G R-Q76YA R-W4Y0S R-9AFFA R-X2Z4P R-F6GJV — preserve view ownership, transcript trim, layout, scroll and
  attachment identity.
- R-1S9PD R-27FD6 R-3J7J9 R-6YTCT R-DYVZK R-P79B4 — interrupted voice input, pending transfers and notices.
- R-40VYY R-51AQN R-9K1CK R-CAC7H R-K1HWE R-S0XCJ — inert exclusion, fresh input and focus guards.
- R-G6GBH R-KAMR0 R-KTGQA R-Q43TG — hidden updates leave attention and notification accounting alone.
- R-6B2BH R-K4AJW R-NY4Y2 R-6HJWY R-KDK16 — existing shared history, keyed reads, render and completion boundaries.
- R-Z6HX9 R-PW8TS R-YHQG8 — disclosure, gestures, refitting tables and visible clocks.
- R-DR3QM R-1TMAS R-W9PAV R-C1C20 R-453WA R-XEHXG — preserve independent shells, tab notices and close guards.
- R-GTEKC R-8GH0R R-DT3YT R-35JH4 — preserve focus, layering and shown-target checks.
- R-APDH7 R-PSX9S R-A84PB R-2K6VH R-1RGP7 R-9Z1BY R-G31KT — preserve retry, detach, flow control, fresh snapshots and
  file handling.
- R-C3KTG R-07KG1 R-4K6V3 R-8MRC4 R-G645K — existing dependencies and owners, no detached workers, tolerate stale
  callbacks.
- R-T7BJX R-9CBSD R-VE9DD — flush outside render and updates, activate for focus, use real text metrics where needed.
- R-J5DDH R-TQH4R R-1G35Z — ordinary reset and tab selection, preserved recordings and current fit.
- R-8XZ82 R-46MDH R-91S3P R-CJBKS — no synthetic attention or return, preserve tunnel consent.

### Must change

These edits follow directly from the settled behavior. Make them together in the desktop PR. Keep unrelated text and
bring summaries and details into agreement. Integrate the following deltas with the landed message rules.

- CONTRACT/session-view.md R-SXBM3 currently says “Opening a session attaches to it, and opening a client counts as
  opening a session.” Keep it and add “Within one UI session, the five most recently visited direct-agent conversations,
  including the open one, stay attached where available. Returning to a connected one skips replay. Terminal visits
  leave the five alone. Protected work may keep more attached (R-CZFGC).” Detail the visit, expiry and real disconnect
  cases in steps 1–5. Keep the terminal-only test and cite the new switching and eviction tests.
- GUI direct_agent/CONTRACT.md R-CZFGC currently parks “the set while submitted work or a note naming prompts only it
  holds remains” and says “It drops the set once they settle and no such note is left.” Preserve the landed outbox, form
  and note criteria and closed-run exception as whole-set protection. Add “Recent visits independently retain the direct
  surface and its lease (R-SXBM3). Only protection keeps the whole set. When protection ends, release the rest of the
  set and keep the surface only if still recent. Losing a place among the five never ends protection.” Apply the same
  hidden, retirement and gesture guarantees to both forms. Replace the obsolete no-send drop citation.
- GUI session_pane/INTERNALS.md R-75PZX currently says “a set it parked for the session is mounted rather than new
  ones”. Use “the pane reuses the parked set or the retained direct surface with its lease when mounting is allowed.
  Both wait behind the unavailable card and both go on proven removal, retirement, recovery, or a known incompatible
  kind. Reset and displacement clear both and the visit order.” Preserve open-card shell rules.
- GUI terminal/INTERNALS.md R-G4KWT replaces “Choosing another session drops the views of the one left (the session
  pane's keyed remount), unless the pane parks its set while a directly integrated agent holds submitted work (R-CZFGC),
  whose views then keep the state alive out of view.” with “A switch can drop all views, retain the recent direct
  surface alone or park the protected set (R-CZFGC). Any surviving view keeps the shared tunnel state alive.” Leave weak
  ownership and failure lifetimes intact.
- GUI direct_agent/INTERNALS.md R-NFHM0 replaces “or the session pane parking the set for another session” with “or the
  session pane parking the direct surface, with or without its shell tabs, for another session”. No change to press
  handling.
- In GUI session_pane and direct_agent CONTRACT manifests add the missing R-B37QE pin to implements_rules for distinct
  viewer and draft identity across host entries. Pin R-MQ0PF in session_pane too. Hiding a row leaves selection and the
  viewer intact.

### Concerns

- R-3BX7G and R-6D400 — no message, version, default, frame, host, adoption or snapshot changes. A retained stream
  simply stays open. Reattachment uses the existing wire and fixtures.
- R-ZM4W8 and R-QMPWJ — no new disk state, restart guarantee or changed path for older sessions. UI retention ends at
  reset. Stored launches and resume inputs stay the same.
- R-RDJKN and R-C5698 — no site, feedback, release payload, installer, bundle or updater change.
- No public API, CLI command, taught instruction, PTY behavior, new destination, credential flow, trust decision,
  destructive operation or per-provider or per-harness special case. Existing streams can live longer and retry as
  before (session-view R-58N4A, helm-client R-FCWQN). No new connection mechanism.
- Check actual changes at execution per `plans/.agents/executing.md`, “Executing one plan”, steps 8 and 11, and
  `.agents/spec-compliance-review.md`, “Repeating a review”. An unlisted edit needing the maintainer blocks. Verified
  local spec or text corrections do not restart ordinary review, scope reassessment or unaffected checks.

## Release note

No release note needed.
