# Let confirmed Delete and tab Close end verified frozen shell tabs directly

You are the executing agent for the plan `close-and-delete-frozen-shell-tabs`. This file is your goal. You have none of
the conversation that produced it; everything you need is here or in a file this one names. Paths of project files are
relative to the root of the checkout the executing session runs in.

`plans/AGENTS.md` and the files in its executor reading list govern how you claim, resume, push, block, deliver and
close. Where this file and those disagree about procedure, they win. A `## Decisions` entry in this file, if one is ever
added, wins over anything in the body it contradicts.

## Goal

A shell tab whose terminal has stopped answering ("frozen") can be got rid of without a workaround, whenever Farhelm can
verify which running program belongs to that tab:

- **Delete and Replace.** When the user confirms Delete or Replace of a session whose agent has ended, or of a failed
  chat, and the question covered the open tabs, Farhelm ends a verified frozen shell tab and finishes, including after a
  supervisor restart. Ended sessions and failed chats follow one rule.
- **Close, and Stop closing open tabs.** Closing a verified frozen shell tab ends it directly, while the session's agent
  keeps running. This covers a tab that froze while this supervisor was connected to it, and a tab this supervisor could
  not reconnect to after a restart.
- **Refusals stay, and are honest.** When the tab's program cannot be verified, Farhelm refuses before touching anything
  and does not suggest a retry that cannot succeed.

### Acceptance criteria

1. A confirmed, tab-covering Delete or Replace of an ended session ends a frozen shell tab whose process is known, both
   when the running supervisor adopted it earlier and when it is known only from the tab's launch record and the
   verified process at its socket. The session goes, and so do the tab's host, shell and launch record.
2. A matched failed-chat Delete or Replace whose warning covered the tabs behaves exactly as in 1, and refuses in
   exactly the cases an ended-session Delete refuses.
3. Delete and Replace still refuse before any teardown (and before sealing an environment) over: open or unreadable tabs
   the question did not cover; a tab whose process is unknown; a damaged or unreadable launch record; a socket serving
   another terminal's host; a refused socket directory; a hidden tab whose adopted host may still run; an unreadable
   recorded agent host.
4. A refusal that retrying cannot change no longer ends in "Check the session and try again." One that a refreshed
   session or a later retry can change still does.
5. Close, and Stop's closing of open tabs, end a frozen adopted tab and a verified frozen tab left over from before a
   supervisor restart, including one whose tag this build cannot read. The session's running agent and its other tabs
   are untouched.
6. Close refuses with a conflict and touches nothing when the tab cannot be verified: damaged or missing record, a
   readable tag that does not name this session and this tab, an unknown process, a refused socket directory, a child
   that runs but cannot be pinned, or, on Linux, a systemd user manager that is broken or timed out while a tab with an
   unreadable tag may have a scope. A tab left from before a restart whose host is confirmed already gone differs in one
   way: when its cleanup cannot be confirmed, the Close still reports that, but the tab is hidden and retried (R-W9PAV,
   R-YDVED).
7. The automatic reaping of finished tabs still never ends an unreadable tab that no earlier close marked.
8. A replacement program that took over a frozen tab's socket is never signalled or shut down.
9. The specs listed under `### Must change` say what the code now does, in the PR that makes the old text false.
10. Both covered `TODO.md` entries and the covered review-queue item are gone.

### Out of scope

These are tracked separately; do not take them on: general unreachable-tab, recovery-card and failed-close wording
(`review_feedback_queue/unreadable-tab-close-advises-session-delete.md`,
`review_feedback_queue/failed-tab-close-names-internal-id.md`, and gating Restart advice in `unreadable_tab_way_out`
beyond what this change makes false); stable tab numbering (`shell-tabs-renumber-when-one-closes.md`); and a warned
force-delete for damaged records (`power-loss-makes-session-undeletable.md`, `hung-exited-chat-session-undeletable.md`).
There is no GUI layout, helm, wire, database or launch-record format change in this plan.

## Requirement sources

The four sources below carry different weight. Do not treat a planner choice as if the maintainer had asked for it.

### 1. The maintainer's request: covered TODO entries, verbatim

Both entries are in `TODO.md`, `## Plan follow-ups`.

> - **Let a confirmed Delete of an ended session end a known-process frozen terminal tab directly.** When a confirmed
>   Delete covers open tabs, the session's agent is confirmed ended, and Farhelm knows which running program holds a
>   frozen shell tab's connection (preserving the tab-vs-agent distinction in recorded launch files so Delete can use
>   the same verified socket-peer evidence the restart-then-delete workaround already uses), end that tab and delete the
>   session directly instead of refusing after a supervisor restart. Keep refusing with honest wording (dropping "Check
>   the session and try again") when the program is unknown, the tab's stored details are damaged, or the session's
>   agent record itself is unreadable. On 2026-12-25 the maintainer adopted the council's reserved recommendation for
>   this change (`product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`, Q1), revising the
>   2026-12-24 ruling to keep refusing Delete after a supervisor restart. Settle
>   `review_feedback_queue/failed-chat-delete-ends-unreadable-tab.md` in the same plan so failed-chat Delete and
>   ended-session Delete share one consistent rule. From plan `deletes-finish-or-say-why`.

> - **Let Close end a verified unresponsive or frozen shell tab directly.** When a live shell tab stops answering and
>   its contact loss is lasting, **Close** currently refuses even when Farhelm still holds the verified terminal-host
>   process identity. Let **Close** end an unresponsive or frozen shell tab directly whenever Farhelm can verify which
>   running program belongs to it, using the same process-identity and cleanup safety checks **Delete** already uses so
>   it never stops an unrelated process and the user does not have to delete a whole session with a working agent just
>   to clear one tab. Keep refusing when the terminal cannot be verified. Pairs with the ended-session Delete frozen-tab
>   follow-up. From plans `deletes-finish-or-say-why` and `tab-closes-ask-and-report`.

### 2. Decisions the maintainer settled at planning

Do not silently reverse these.

- **Close also ends verified frozen tabs left from before a supervisor restart** (the larger of two offered designs).
  Close, and Stop closing open tabs, use the tab's saved launch record and the verified identity of the process at its
  socket. Reason: after a restart the user can clear a frozen tab without deleting a session whose agent still works.
  This revises R-06A3M, R-KW9AD and R-W9XEF, whose new summaries were approved as recorded in `### Must change`. The
  accepted cost is a more general record-settling helper and a close and retry path for such tabs.
- **One rule for ended-session and failed-chat Delete and Replace over verified frozen tabs.** This updates R-9BG71 in
  the approved words recorded in `### Must change`, along with the supervisor guard rules coupled to it, and settles
  `review_feedback_queue/failed-chat-delete-ends-unreadable-tab.md`.
- **Spec updates.** The maintainer authorized every spec update that follows from this plan, so the listed
  `### Must change` edits need no further approval.
- **Mode, review gate, release note and dependencies.** No-workhorse mode. One fresh-context `opus` reviewer at `high`
  effort per PR. No release note is needed. The plan depends on no other plan.

### 3. Binding repository constraints

- `AGENTS.md`, notably "The live install is off-limits", "Sharing the machine with other agents", "Agent scratch space",
  "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation" and "Code rules".
- The module spec tree: the rules under `## Spec compliance`.
- `.agents/test-authoring.md`, `.agents/validation.md`, `.agents/test-evidence.md`, `.agents/narrow-tests.md`,
  `docs/test-sleep-check.md` and `review_feedback_queue/AGENTS.md`.

### 4. Planner choices

These are proposals with reasons. You may simplify them when the behavior above and the constraints still hold, within
"Scope reassessment" and "Unattended fallback".

- Two PRs: Delete first, then Close. They touch mostly separate modules and rules, and the second builds on the first's
  verification rule and wording.
- `SessionHosts::untold` distinguishes standing from retryable refusals, and standing ones use the single-layer
  `Err(RequestError)` channel `still_alive_for_delete` already has. A second refusal type beside that channel would
  duplicate it.
- `GuardedDelete::recheck` goes once failed-chat Delete takes the common path, since nothing else sets it to `false`.
- Stop inherits Close's new behavior through the call it already makes, instead of gaining a flag that keeps it worse.
- Close picks the pinned-child sweep root for every user close of an adopted tab, not only one already seen unreadable.
  That needs no extra parameter and closes the race where a tab freezes in the middle of its close.

## Implementation outline

The change stays in the supervisor crate. Paths below are under `crates/farhelm-supervisor/src/`; re-read each symbol
before editing, since `main` moves.

### What exists and is reused

| Existing mechanism                                                                                    | Where                                               | How this plan uses it                                                                                                                                           |
| ----------------------------------------------------------------------------------------------------- | --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `crate::launch::parse_launch_file_name` (`LaunchFileOf::Tab`, `LaunchFileOf::Launch`)                 | `service/session_hosts.rs`, via `launch_records_of` | Keep the tab-or-agent distinction that is dropped today                                                                                                         |
| `RecordedHost::Unreadable { socket, peer, why }`, `SessionHosts::end`, `signal`, `terminate_verified` | `service/session_hosts.rs`                          | Already end a verified known process; now also for covered tab records                                                                                          |
| `UnreadTabs::under(guard)`, `SessionHosts::untold`, `SessionHosts::sweep_roots`                       | `service/session_hosts.rs`                          | The one guard path for ended-session and failed-chat Delete                                                                                                     |
| Single-layer `Err(RequestError)`, passed through by `delete_check_error`                              | `service/core.rs`, `service/handlers.rs`            | Standing refusals; in `handlers.rs` only the docs change                                                                                                        |
| `HostTerminal::leftover_child_root`                                                                   | `hosts/terminal.rs`                                 | The sweep root for a frozen adopted tab                                                                                                                         |
| `end_launch_host`, `end_adopted_process`                                                              | `service/core/host_launch.rs`                       | End the adopted process and spare a replacement                                                                                                                 |
| `existing_hosts_dir`                                                                                  | `hosts/dir.rs`                                      | The socket-directory check, as `settle_failed_restart_host` in `service/core/host_restart.rs` makes it; `recorded_socket` only builds a path and checks nothing |
| `read_launch_record`, `recorded_socket`, `settle_launch_record`, `pin_child`, `remove_ended_socket`   | `service/core/host_launch.rs`, `hosts/terminal.rs`  | Settle a post-restart tab from its record                                                                                                                       |
| `close_host_tab`, `sweep_for_close`, `mark_end_failed`, `names_tab`                                   | `service/core/host_tabs.rs`                         | The single close procedure, its retries and its tag check                                                                                                       |
| `ScopeManager::reprobe`                                                                               | `scope.rs`                                          | The Linux scope check for a tab whose tag was not read                                                                                                          |

### Reuse decisions

- **Generalize one helper, for exactly two callers.** Delete's settle-and-classify step for a single record gains a
  small matcher: any host of the session (Delete), or only this tab (Close, through `names_tab`). A second copy of
  settling in `host_tabs.rs` would have to be kept in step with Delete's safety checks. Do not generalize past these two
  callers.
- **Keep `end_host_tagged_for` separate.** It serves failed creates and Restart rollbacks, which do not fence a first
  stage, accept any tag of the session and refuse an unreadable tag. Never call it for a recorded frozen tab.
- **Keep one `close_host_tab`.** Its sweeps, viewer detach, Podman notices, fault seams and retries are not copied.

### Substantial new pieces

There is no new persisted state, file format, wire message, background task, lock or start-up sweep. New are: the origin
(which tab, or the agent) on `RecordedHost::Unreadable`, the two-variant `Untold`, one `TabReapAnchor` variant, the
two-variant matcher, and a branch of the tab close for a post-restart placeholder. That last branch is where most of the
cost and risk is; validate it hardest, on both a scoped and an unscoped platform path.

## The PR stack

Two PRs, linear, bottom first. Follow "PR discipline" for each.

### PR 1: `plan/close-and-delete-frozen-shell-tabs/01-delete-frozen-recorded-tabs`

Title: `fix(supervisor): end verified frozen shell tabs on confirmed delete`

**`service/session_hosts.rs`**

- Check the socket directory, which Delete does not do for terminal hosts today. Before any terminal launch record, or
  the socket of a placeholder no record names, is settled, call `crate::hosts::existing_hosts_dir` on the absolute state
  directory. An error refuses the Delete, guarded or not, before any first stage is fenced and before anything is
  contacted, signalled or sealed (R-9BG71, R-JTD92, R-9K9QQ). A missing directory passes, since nothing can listen in
  it. A Delete with nothing of that kind to settle does not check.
- Record on `RecordedHost::Unreadable` whether its launch record was a tab's, and which tab's, or an agent's.
- Rename `UnreadTabs::EndAdopted` to `UnreadTabs::EndKnown`. Under it, an unreadable recorded host that came from a
  tab's record and has a known process is let through to `SessionHosts::end`, which ends it by the verified signal.
- `SessionHosts::untold` returns `Option<Untold>`, with `Untold::Standing(String)` and `Untold::Retryable(String)`:

  | Case                                                                                                                       | Kind      | What the reason says                                                                                 |
  | -------------------------------------------------------------------------------------------------------------------------- | --------- | ---------------------------------------------------------------------------------------------------- |
  | Unreadable host from an agent record, tabs covered (`EndKnown`)                                                            | Standing  | The session's main program may run there                                                             |
  | Unreadable host from an agent record, tabs not covered (`Refuse`)                                                          | Standing  | The main program or a terminal tab may run there; a tab still cannot be ruled out (R-1P2ZG, R-NNGTQ) |
  | Unreadable recorded agent host of a direct agent                                                                           | Standing  | As today                                                                                             |
  | Held tab with no adopted process, tabs covered                                                                             | Standing  | As today                                                                                             |
  | Unreadable host from a tab record that a listed tab stands for (matched by tab id in `placeholder_tabs`), tabs not covered | Retryable | A terminal tab may run there; a fresh question covers it                                             |
  | Unreadable host from a tab record with no listed tab (left by a failed open, R-QM9QE), tabs not covered                    | Standing  | A terminal tab that never finished opening may run there                                             |
  | Held unreadable tab, tabs not covered                                                                                      | Retryable | As today                                                                                             |
  | Hidden tab whose adopted host may still run                                                                                | Retryable | As today; the reap may finish                                                                        |

- Unknown processes, damaged records and foreign tags keep refusing, and so does a refused directory, now for terminal
  records too. Check that each of those error paths also drops the retry advice where retrying cannot help, as the first
  TODO entry asks.
- Make `unreadable_agent_host` private, or fold it into `untold`.

**`service/core.rs` and `service/teardown.rs`**

- In `still_alive_for_delete`, remove the early return for a matched `DeleteGuard::FailedRun` whose request covered the
  tabs, so that it takes the common path. A matched run whose host has gone still takes the ended-agent check.
- Map `Untold::Standing(why)` to a `Conflict` `RequestError` reading `{why}, so nothing was deleted.` through the
  existing single-layer channel, at both places `untold` is asked. Map `Untold::Retryable(why)` as today.
- Delete `GuardedDelete::recheck`. `prepare_teardown` derives the unread-tab policy from the guard when there are
  checked hosts, and `UnreadTabs::End` when there are none.
- Replace the comments and docstrings that restate the old refusal: the module docs (their part on agent hosts, which
  names `unreadable_agent_host` for a matched failed run, included) and the tag-less host comment in `session_hosts.rs`,
  the docs of `UnreadTabs` and `UnreadTabs::End`, of `untold` and of `unreadable_agent_host`, the docs and failed-run
  comment of `still_alive_for_delete`, the docs of `GuardedDelete`, and in `service/handlers.rs` the docs of
  `delete_check_error`, whose list of whole-message refusals lacks the new standing ones. Give the local reason and cite
  R-9BG71 and R-JTD92.
- In `hosts/dir.rs`, correct the docs of `check_agent_socket`: discovery is no longer all that protects terminal hosts,
  since Delete now checks before settling a terminal record (R-9K9QQ).

**`service/core/host_tabs.rs`**

- In `unreadable_tab_way_out`, a placeholder whose process is known now gets the advice that deleting the session may
  end the tab, without telling the user to delete while the agent runs or to restart it first: any Delete whose warning
  covered the tabs may now end it. The reasons that get no advice today stay without. Update the function's docs, which
  say that every such Delete refuses, and `a_refused_close_advises_only_a_delete_that_would_end_the_tab` with its docs.
  The end-to-end tests that assert the old advice change with it. PR 2 keeps the part about which closes still refuse.

**Specs and bookkeeping**

- Make the PR 1 edits under `### Must change`, with their history entries.
- Update the `enforced_by` lines of touched rules for tests you add, rename or retire.
- Delete `review_feedback_queue/failed-chat-delete-ends-unreadable-tab.md` and its entry in
  `review_feedback_queue/INDEX.md`, following `review_feedback_queue/AGENTS.md`.
- Follow `AGENTS.md`, "Changelog fragments". `releasing/changelog.d/delete-ends-hung-tabs.md` says that a Delete is
  still refused after Farhelm restarted, which this PR makes false: while that change is unreleased, edit that fragment
  instead of adding a second entry. Check `delete-hung-session-after-reconnect.md` and `damaged-tab-record.md` there for
  statements this PR makes false. If they have shipped, add a new fragment.

**Tests**

- Unit tests in `session_hosts.rs`: tab and agent records under both policies, including a Delete that showed no tabs
  and still refuses over a tab record no runtime holds whose process is known; standing versus retryable for every row
  above; a no-tabs Delete over an unreadable main placeholder keeps naming a possible terminal tab and drops the retry
  advice. Update `a_hung_tab_is_let_through_only_when_covered_and_its_process_is_known`.
- In `service/core/tests/direct_agents.rs`: update
  `a_failed_run_delete_whose_host_went_away_treats_a_hung_tab_as_an_ended_agents`. Add matched failed-chat Deletes that
  covered the tabs, plain and through `DeleteSessionOrSeal`, over: an adopted frozen tab and a recorded frozen tab after
  a restart (both succeed); a held tab with an unknown process, a hidden tab whose adopted host still runs, and an
  unreadable agent host (each refuses, and before sealing).
- With a `hosts` directory that is not 0700 and a tab record naming a socket in it: a tab-covering Delete of an ended
  session, a matched failed-chat Delete and an unconditional Delete each refuse, with nothing fenced, contacted,
  signalled or sealed, and the host still running.
- In `crates/farhelm/tests/e2e/host_tabs.rs`: in `an_unreadable_tab_host_at_restart_is_listed_refused_and_deleted`, a
  Delete guarded on nothing alive still refuses, while the Delete the listed row offers now ends the tab. Cover a tab
  host with an unreadable tag under that same Delete. A damaged record, an unknown process and an unreadable agent
  record still refuse, without the retry advice.

### PR 2: `plan/close-and-delete-frozen-shell-tabs/02-close-verified-frozen-tabs`

Title: `fix(supervisor): let close end verified frozen shell tabs directly`

**Which closes change.** The automatic reap (`only_if_dead`) keeps skipping any unreadable tab that is not marked
`end_failed` (R-7FHN1). A user's Close, and Stop through `close_tabs_for_stop`, take the paths below. Never decide on
`Unavailability::may_pass()`: a stopped or wedged live host gives exactly the reasons that "may pass", so gating on it
would keep refusing the tabs this plan is for.

**A frozen tab this supervisor adopted (`service/sweep.rs`, `service/core.rs`, `service/core/host_tabs.rs`)**

- Add `TabReapAnchor::PinnedChild`. `reap_tab_tree` handles it with `leftover_child_root()`, which fails closed when the
  process table cannot be read.
- `close_host_tab_under_claim` lets an unreadable tab with an adopted process through. `close_host_tab` selects
  `PinnedChild` when the tab is not marked `end_failed`, the close is not the reap's, and the tab has an adopted
  process. Every other close keeps its present anchor.
- The rest is the existing order: sweep, detach the viewer, end the adopted process, marker-only sweep, then remove the
  record and the tab. When another program has replaced the socket, only the adopted process is ended.

**A frozen tab from before a supervisor restart (a startup placeholder)**

- Require `owns_state_dir()`. Do not filter on the placeholder's stored `Unavailability`: reload records reasons such as
  `Unidentified` and `NotScanned` for tabs that a fresh look can verify. Settle the record live instead.
- Under the held lifecycle claim: read `<state>/launch/<id>.tab-<tab id>.host`; check the socket directory with
  `crate::hosts::existing_hosts_dir` on the absolute state directory; then resolve the socket with `recorded_socket`,
  which only builds the path. All of this comes before any fence, connection or signal. Require the socket to equal the
  placeholder's, unless the placeholder stands for a record that could not be read at the last start
  (`Unavailability::UnreadableTabRecord`), whose handle holds the record's own path instead of a socket. In every case
  require it to collide with neither the agent's terminal nor another tab's runtime (R-K6QFQ). Then settle it.
- Refuse, touching nothing, over: a missing or damaged record; a refused socket directory; any readable tag that
  `names_tab` rejects (another session, this session's agent, a sibling tab); an unknown process.
- Then act on what the settle found:

  | Found                                                             | What Close does                                                                                                                                                                                                                  |
  | ----------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
  | Answers, tag names this tab                                       | Store the tag's `created_ns` and `scoped` on the tab. Pin the running child over the checked connection. Sweep with that root and scope, detach the viewer, shut the host down over the same connection, sweep again marker-only |
  | Does not answer usefully, or its tag is unreadable; process known | Check the scope manager (below). Sweep from the kept child, if there is one (below), else without a root. Detach the viewer, end the known process by the verified signal, sweep again marker-only                               |
  | Gone                                                              | Check the scope manager (below). Sweep from the kept child, if there is one (below), else marker-only. Detach the viewer, remove the ended socket, then remove the record and the tab                                            |

- **A kept child and a known scope.** Where the platform named no host process, a tab this supervisor once drove also
  reads as a startup placeholder after a failed reconnect, and its handle still has the child it pinned. Use
  `leftover_child_root()` for it, on a retry too, as Delete's `sweep_roots` does; it fails closed when the process table
  cannot be read. Such a tab, and any whose tag was read since, also has a known `scoped`: use that and skip the scope
  check. A `created_ns` of `u64::MAX` is what says that no tag was ever read, since an unread `scoped` is `false` too.
- **Scope check when the tag was never read.** Call `reprobe()`. `NoManager::TimedOut` and `NoManager::Unusable` refuse
  the close. `NoManager::NoScopes` proceeds with the portable sweep alone. With a usable manager, stop and confirm the
  tab's derived scope and still require the portable sweep, since a guessed scope name that is absent proves nothing.
  The same rule covers the sweep after the end.
- Report Podman cleanup exactly as other tab closes do.

**Failures and retries (both kinds of tab)**

- On a user's first close of a tab whose host may still run, a child that cannot be pinned, a scope manager that cannot
  be used, or a failed sweep before the end, refuses without detaching, ending or marking the tab.
- A host whose end is not confirmed, or a failed sweep after the end, marks `end_failed`. When the host is confirmed
  ended the mark also sets `host_ended`, and hiding a listed tab emits `hint_sessions_changed()`.
- A placeholder whose host the settle finds gone counts as confirmed ended, and its one sweep as the sweep after the
  end. If that sweep or its scope check fails, report it, mark `end_failed` and `host_ended`, and emit the listing hint
  (R-W9PAV, R-YDVED). Left unmarked, nothing would retry such a tab: a placeholder never reads as finished.
- A retry of a placeholder with `host_ended` set does not settle or end anything again. It only sweeps, by marker and
  from a kept child, using the stored `scoped`, or the scope check above if the tag was never read.
- A retry without `host_ended` uses the same verified settle path.
- A retry that fails at any step, the settle, the pin and the scope check included, advances the backoff through
  `mark_end_failed`, so the reap never spins (R-P4JPM).

**Wording and comments**

- Update `unreadable_tab_way_out` and the refusal texts for the cases that still refuse. Advice that names a Delete must
  name one that would work after PR 1. The damaged-record text describes the record as read at the last start; keep it
  true now that Close reads it live.
- Replace the comments that restate the old refusal with the local reason and citations of R-KW9AD and R-W9XEF. In
  `service/core/host_tabs.rs`:
  - the docs of `unreadable_tab_way_out`, `close_host_tab_under_claim`, `HostTab::placeholder` and `adopt_tab_hosts`;
  - the module docs: a placeholder "refuses its verbs", a tab record is how Delete alone finds a tab host no runtime
    holds, and what a restart leaves goes to the session's Delete (R-BV9CM);
  - the comment in the unreadable branch that Close can use a repaired record only after the next start;
  - the comment on a failed last sweep that leaves the remainder to the session's Delete (R-BV9CM).
- In `service/sweep.rs`, update the docs of `TabReapAnchor` and `reap_tab_tree`, which know only two choices. In
  `hosts/dir.rs`, name a tab's close beside Delete in the docs of `check_agent_socket`.

**Specs and bookkeeping**

- Make the PR 2 edits under `### Must change`, with their history entries and `enforced_by` updates. R-W9XEF is enforced
  only by review today; name the new agent-tag and sibling-tag test on it.
- Add `"R-MSEN9"` to `implements_rules` in the manifest of
  `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`: this module now decides, from a record and a
  socket peer, which host one tab's Close may end.
- This is the last code PR: remove **both** covered entries from `TODO.md`. Match them by their bold first sentences,
  quoted above.
- Follow `AGENTS.md`, "Changelog fragments". `releasing/changelog.d/delete-ends-hung-tabs.md` also says that closing
  only the hung tab is still refused, and `damaged-tab-record.md` describes the advice a refused close gives. While
  those changes are unreleased, edit the fragments this PR makes false instead of adding a second entry.

**Tests**

- Unit: update `a_refused_close_advises_only_a_delete_that_would_end_the_tab` for the refusals that remain.
- In `service/core/tests/host_terminals.rs`, adopted tabs: Close roots at the pinned child; spares a replacement; leaves
  the tab unmarked when the first sweep fails; refuses an unreadable tab that is no placeholder and has no adopted
  process; the automatic reap still skips an unmarked unreadable tab.
- In `service/core/tests/host_terminals.rs` and `service/core/tests/user_manager.rs`, placeholders:
  1. With an unread tag, Close refuses on an unusable or timed-out manager, checks again and confirms the derived scope
     after a definite negative recovers while keeping the portable sweep and the Podman notice, and succeeds with the
     portable sweep alone where scopes are disabled.
  2. A socket answering with this session's agent tag or a sibling tab's tag refuses with a conflict and leaves that
     host running. A refused socket directory refuses before any connection or signal.
  3. A child that cannot be pinned refuses with nothing detached, shut down or marked.
  4. A tag that records a scope is remembered: when the host ends and the later sweep fails, the retry does not settle
     again and still requires the scope manager.
  5. An automatic retry of a marked placeholder uses the verified path and advances its backoff on failure. A user's
     first close whose first sweep fails leaves the tab unmarked. An automatic retry whose settle fails advances the
     backoff too.
  6. A record that was unreadable at startup and is readable now lets Close end the tab.
  7. The host is already gone. When the one sweep fails, and separately when the tag was never read and the user manager
     times out, the first Close reports it, hides and marks the tab, and the retry only sweeps.
  8. A placeholder whose handle kept a pinned child roots its sweep there and uses the scope it already knows.
- In `crates/farhelm/tests/e2e/host_tabs.rs`:
  - `a_tab_runtime_that_becomes_unreadable_is_untold_and_deleted` and
    `an_unreadable_tab_host_at_restart_is_listed_refused_and_deleted` assert today that Close and Stop refuse. Both now
    end the tab. Keep their Delete coverage by freezing the tab only after Stop, so Stop does not end it first.
  - `a_confirmed_delete_of_an_ended_session_ends_its_hung_tab` stops the agent before the tab becomes unreadable, for
    the same reason.
  - `a_tab_host_with_an_unreadable_tag_is_ended_by_the_delete_its_close_names` asserts a refused close. Close now ends
    that tab; keep separate coverage that Delete ends one too.
  - `a_tab_with_a_damaged_record_names_it_and_sends_nobody_to_delete` still refuses.
  - New: Close of a frozen live tab and of a stopped (`SIGSTOP`) tab after a restart ends its host and shell,
    hangup-immune children included, removes its record and its place in the strip, and leaves the running agent
    untouched. Stop ends a frozen tab too. Unverified, damaged and foreign-tag tabs still refuse and nothing is touched.
  - Rename any test whose name no longer says what it checks, and follow the rename in every `enforced_by`.

## Setup, in order

### 1. Checkout check

This goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing the session's working directory; a `.git` file counts as well as a
`.git` directory. It counts as the project when any of its remotes points at that repository, compared by host, owner
and name, over SSH or HTTPS, with or without `.git`.

Confirm that first. If the nearest checkout is not one of the project, do not try an enclosing one: stop before the
resume protocol, write nothing, the log included, and say that the goal has to be started from a checkout of the
project.

### 2. Resume protocol

The working log is `log.md` in this plan's record, `plan/close-and-delete-frozen-shell-tabs`. After the claim, resolve
its directory from the checkout root with `cargo xtask records path plan/close-and-delete-frozen-shell-tabs`, per
`plans/.agents/outside-files.md`, "Files outside the repository". Never create a log beside the checkout.

Then invoke the `agent-resumeable` skill with that log's absolute path. If the log exists, an earlier session started
this plan: read all of it, check it against reality (version-control state and the open
`plan/close-and-delete-frozen-shell-tabs/*` PRs, GitHub being authoritative for what was pushed), run the resume check
of `plans/.agents/executing.md`, "Executing one plan", step 7, and carry on from there. If it does not exist, this is a
fresh start.

### 3. Execution mode: no-workhorse

- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. The maintainer chose this mode explicitly,
  so if galaxy-brain is already active, this is the instruction to stop it.
- No unit of your own decomposition goes to a weaker model or a lower effort than your own. Sub-agents at your own model
  and effort are fine, and worth considering when they are likely to finish the work sooner without costing quality;
  that is your call. Agents that might conflict can work in separate worktrees or jj workspaces, placed per `AGENTS.md`,
  "Agent scratch space", with their results merged back by you. You own the stack and every PR.
- Launch a sub-agent natively, or through `scode-harness-shellout` when its model is not available natively. Name the
  governing instruction files in every delegate's prompt and give it a subdirectory of your scratch directory.
- Reviews are not units of your decomposition. The review gate keeps the model and effort demanded below; scope
  reassessment runs at your own model and effort.
- The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists are exempt from any delegation limit
  here and are never routed through galaxy-brain: the resume check; the cold read of a Blocked question; the cold read
  of the report; the spec-compliance review; and the final user-facing text review, which keeps the fixed model that
  section names.

### 4. Resource watchdog

Mandatory in every session, right after the resume protocol and before the first delegation or slow build. Unattended
runs fan out builds and worktrees, and a full disk or an out-of-memory kill ends one with no other signal. Use the
watchdog bundled with the `scode-build-goal` skill, `scripts/watchdog` next to its `SKILL.md`; find it at run time and
resolve symlinks. Do not write your own.

**What it watches.**

- Status file: `farhelm-plan-close-and-delete-frozen-shell-tabs-watchdog.json` in the parent directory of the executing
  checkout, derived as `scode-build-goal`, "Placing the files", derives it. Never put it in the record's directory.
- Paths, each passed to `sample` as `--path` in absolute form: the checkout root, the home directory, the system
  temporary directory, the directory holding the status file, your scratch directory, and any worktree or build
  directory you later create on another filesystem (restart the sampler with it added).
- Interval: 60 seconds. Alert levels: the script's defaults. A filesystem is short under 5 GiB free (under a quarter of
  its size when it is smaller than 20 GiB), or under 10% free while also under 20 GiB. Memory, any cgroup limit
  included, is short under 10% available while also under 4 GiB. A shortage is reported once, again each time another
  quarter is lost, and once on recovery.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout. Each printed line
is a notification; a quiet sample prints nothing. The observer prints `STALE` once the status file is two intervals old.
Whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry
notice is routine; a monitor exit is a monitoring failure.

**Delivery in Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry. Arm
`watchdog observe --status <file> --exit-on-event` first, then the sampler, as two separate runs; run `check` and keep
working. The sampler's run wakes you only if it dies. The observer exits with status 10 on the first event after it
started, or on a heartbeat going stale: acknowledge it and arm a fresh observer. After `STALE`, also stop the hung
sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new sampler. Then run `check`
and act. Stop only your own runs, through their handles. Wake-ups arrive at turn ends and only in an interactive session
with a connected client; a `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval, and do not count a process-exit notice as delivery of alerts from a
sampler that is still running. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until
it is installed.

**Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert` delivers an
`ALERT`; one killed through the `pid` in its status file is reported as an exit; one with `--stall-after 2`, watched by
its own observer armed first, produces `STALE` within two intervals of the missed sample. Stop the throwaway runs
afterwards.

**Acting on it.**

- A shortage (`ALERT`, `WORSE`, or `check` reporting one) is an instruction to act. Stop launching, remove gated
  worktrees and build caches this run owns, wait for or kill the delegate most likely responsible, and resume launches
  only once `check` passes. When nothing you own frees enough, log it as a blocker with launches paused, and follow
  `plans/.agents/executing.md` on giving a claim back over a disk alert that cannot be cleared.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses new launches until monitoring is restored and `check` passes. Stop a hung sampler before starting another, so
  two never write one status file. A sampler that dies again before writing a sample, or a source still unreadable after
  a restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need only a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries: a delegate returning,
  a PR finished, a handoff.

**Lifecycle.** Log the monitor handles, the status file, the watched paths and the delivery mechanism, and carry them in
every handoff note. If the heartbeat is still fresh when a session starts, an earlier session's monitors are running:
stop them through the logged handles where that works, otherwise kill the `pid` in the status file, before starting your
own. Ignore callbacks from runs you did not arm. A resumed session runs `check` before its first launch. Stop your
monitors when the plan closes.

## PR discipline

- Build the stack with the `jjstack` skill: one commit, one bookmark and one PR per change, linear. The bookmarks are
  `plan/close-and-delete-frozen-shell-tabs/<nn>-<short-name>`, as named above.
- PRs are drafts. Never mark one ready and never merge one.
- The base is `main@origin` as set up in `plans/.agents/executing.md`, "Executing one plan", step 6, or this plan's own
  open PRs on a resume; never another plan's PRs. After step 6, do not rebase onto `main@origin` again, neither between
  PRs nor before delivery, even when `main` moves under you. The landing monitor does that rebase. Note in the report
  anything on `main` that affects the stack.
- When a PR of this plan needs correcting, restructure the stack so the fix is in the PR that owns it. Do not stack a
  correction on top, and do not add code in one PR that a later one deletes.
- Before every push, follow step 9 of that same section, including the check that the queue line still carries your
  claim.
- Never edit `plans/`. Never edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`; the
  only exception is `custom-agent-contract.md` for a public custom-agent contract change, which this plan does not make.
  An optional pointer note in `website/docs-notes.d/` is fine if the change holds a gotcha a docs writer would miss.
- For commit messages, PR titles, changelog fragments and validation, follow `AGENTS.md`, "Conventional Commits",
  "Changelog fragments" and "Tests and validation", as they stand when you run.
- Pick validation per `.agents/validation.md` for supervisor code, end-to-end tests, spec files and instruction checks.
  Run slow builds and tests where the maintainer's settings say (`plans/.agents/outside-files.md`, "The maintainer's
  settings").

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on **`opus` at `high` effort**. The
maintainer demands that model and effort; do not substitute another. Launch it natively or through
`scode-harness-shellout`. It starts with none of your conversation. Its prompt carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also gives the repository root (the root of your checkout, filled in at run time), the commit range or
bookmark to review, this goal file, the findings file in your scratch directory, and the full text of
`.agents/test-authoring.md`, since both PRs change tests. Address what it finds before moving on. Finish this gate
before launching a PR's spec-compliance review, as step 8 of `plans/.agents/executing.md`, "Executing one plan",
requires.

## Scope reassessment

Before implementing a substantial departure from the implementation outline, get a fresh-context review at your own
model and effort, with the charter below included in full. Supply the TODO entries, the decisions, the outline, the
current diff and the proposed departure: what changed, why it is necessary, and which simpler alternative you ruled out.
A new parser, registry, recovery protocol or compatibility layer can signal such a departure. So can a new mechanism
that does an existing one's job, or a generalization the outline did not plan. These are examples, not a blacklist.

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

- A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within
  the agreed scope: decide it after the reassessment and log it as DECISION.
- When the same component keeps drawing corrective reviews, reassess whether it is needed before another repair round.
- Reuse a review or delegation checkpoint that can answer the question. Do not schedule periodic reviews or review every
  helper.
- Give delegates bounded units within the outline; new mechanisms are outside their task. A delegate that finds it needs
  one leaves that part unimplemented and reports it, with its checks and unfinished work stated honestly.
- The boundary for what you may decide is the one in "Unattended fallback".

## Decision logging

Log major design decisions in the working log as they happen, labelled DECISION, with the alternatives you considered,
especially ones that could reasonably have gone another way. The maintainer reviews them later, so an unlogged decision
is a hidden one.

## Unattended fallback

Nobody watches this conversation, so never ask the maintainer anything in it: no direct question, no question tool, no
approval or plan-mode prompt, no optional offer or "should I also", no menu of next steps, and no turn that ends waiting
for a reply. This holds whatever a skill or the harness suggests. Every fork goes one of two ways:

- **You decide it.** Resolve routine forks within the agreed scope with the option that best fits this plan, its
  Decisions and the specs. Log it as DECISION and carry on. Remove planner-invented machinery that turns out unnecessary
  when the requested behavior and the constraints still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, omitted required behavior, or a rule change that
  needs the maintainer and is not listed below has no agreed fallback. Neither a review finding nor a log entry
  authorizes one. Finish and push the consistent, independent work, then block per `plans/.agents/executing.md`,
  "Executing one plan", step 10. Do not claim completion.

There is no agreed fallback that narrows this plan. In particular, dropping the post-restart case from Close because it
proves costly is a block, not a simplification.

Things the maintainer should know, optional ideas and possible follow-ups are neither. State them in the report. Fix
small, obvious details in the owning PR instead (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

## Done criterion

The goal is done when both PRs exist as an open, unmerged, linear stack that meets the acceptance criteria, each has
passed its review gate, and the latest `## Decisions` entry, if any, is satisfied. The finishing steps, including the
whole-stack spec-compliance review, the user-facing text review and delivering the report, are your closing step under
`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12. Refusal texts change here, so the user-facing text
review applies.

## Spec compliance

This section records the planning review. During execution, the review runs per `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when a pass is
finished. Both PRs edit spec files, so both qualify at step 8.

- Every edit on the must-change list is a step of the PR it names.
- A rule change not listed here that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
  maintainer") is a block. Any other unlisted edit is made in the owning PR and reviewed on its merits.
- Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
  runtime checks.

### Must honor

- **Root and global** (`INTERNALS.md`, `CONTRACT/global.md`): R-STXSN, R-SMCM7, R-F64VS, R-4DGJ9, R-S6GA7, R-CWTPV,
  R-AZJV7, R-7NVTN, R-0GZCQ, R-KJ5VF, R-Y06B7, R-VVQ91, R-765KA. Confirmed rulings are revised only with confirmation
  and a dated history entry; mutations run on supervisor-owned tasks; processes are identified by pinned start identity,
  never a bare pid; no new start-up sweep or inter-process lock; refusals are honest; equivalent controls behave alike.
- **Destructive consent** (`CONTRACT/destructive-consent.md`): R-MSEN9, R-T55JR, R-SBZ3E, R-7KJS4, R-A4QZ1, R-CR7XB,
  R-KZ5JW, R-BTHWQ, R-X4PSX, R-G7ACS. Consent covers only what was shown, and a tab Close acts on the named tab alone; a
  refusal touches nothing of the live agent or tabs; Delete and Replace over open tabs always ask; bulk and
  skipped-confirmation guards stay enforced.
- **Delete and lifecycle** (`CONTRACT/sessions-delete.md`, `CONTRACT/sessions-lifecycle.md` and the parts they cite):
  R-K3WPG, R-PAD9D, R-W1MDY, R-1N89H, R-5ZTSZ, R-B6ZV0, R-94YRK, R-PHXYW, R-CBH9A, R-Y0HXW, R-VZ9N7, R-FHFW5, R-5ET5A,
  R-FZD2N, R-2PHC8, R-DEXZZ, R-FYHV7. The process tree goes first and failures are visible; Stop closes frozen tabs only
  when its tab guard allows closing tabs, and reports each tab that fails in its notice; Replace creates before it
  deletes and inherits Delete's guard; Restart keeps tabs running.
- **Terminal tabs** (`CONTRACT/terminal-tabs.md`): R-W9PAV, R-SQN98, R-W8CDF, R-X6VMT. A user's first close whose first
  sweep fails while the shell may still run stays unmarked; an unconfirmed end or later sweep marks the tab in memory
  only (R-BV9CM, whose summary changes below) and retries with backoff to about a minute.
- **Process cleanup** (`CONTRACT/process-cleanup.md`): R-91B8Y, R-CEY1Z, R-YQ043, R-V41AF, R-TMNM3, R-A2RY0, R-VWAAM,
  R-M2CHK, R-EWWP0, R-MP3CE, R-SB991, R-WTDKM, R-WJ1HG. Cleanup counts as confirmed only under every mechanism in use,
  so a Linux tab's scope is never silently skipped and an unpinned child fails closed; the portable sweep stays whenever
  containment is uncertain; Podman containers stop first, and their failures notify without failing confirmed cleanup.
- **Running sessions and agent CLI** (`CONTRACT/durability-and-upgrades.md`, `SHARED/running-sessions.md`,
  `CONTRACT/agent-cli-core.md`, `crates/SHARED/agent-relay.md`): R-5519D, R-XJFA6, R-A2BX8, R-SNEXS, R-1K60C, R-XSZ2K,
  R-YJHT6, R-WEFWM, R-KC3RE. Tabs outlive a supervisor restart undisturbed; `farhelm agent delete` keeps its flags and
  output, refuses open tabs without `--stop-if-running`, and with it follows the app's Delete.
- **Supervisor service and sweep** (`crates/farhelm-supervisor/src/service/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`): R-MQYER, R-DCQ1C, R-QNMRT, R-CKFZJ, R-M9NRD, R-MARCS,
  R-FDKYK, R-EEMBV, R-1THJK, R-DMQQK, R-GPRZM, R-6BWN3, R-75GZX, R-2ABHP, R-R9KTJ, R-YNYEV, R-5HNEH, R-S3E58, R-BDF96,
  R-E9QT5, R-VJ01A, R-5FYAM, R-2YZEB, R-W2K13, R-MPCM6, R-FKDG1, R-E1ZBH, R-00GZB, R-JYC0E, R-HBEHS, R-GVF5A, R-QTPAC,
  R-7Z3VW. A close that removes or hides a tab hints a listing change; Delete acts on records only, never a scan;
  damaged records, foreign tags, unrecorded placeholders and unknown processes refuse; the 60-second budgets and the
  preflight before sealing stay.
- **Host launch, handover and hosts** (`crates/farhelm-supervisor/src/service/core/host_launch/` and
  `crates/farhelm-supervisor/src/service/core/host_handover/` CONTRACT and INTERNALS,
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`,
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): R-WBJ5C, R-JNRMR, R-A0APH, R-MT8AT, R-YDVED, R-46B1R,
  R-QM9QE, R-KBE93, R-6EKEX, R-WQRM7, R-ZS4XF, R-3PDFZ, R-NN9S9, R-NCAFY, R-NJAEC, R-4ZJMK, R-JDZK3, R-EXVER, R-J8B55,
  R-BY6RJ, R-NFG8B, R-HQRVS, R-BXHPM, R-K6QFQ, R-9Q4QD, R-2BWZ4, R-T7MEZ, R-QGEBR, R-3CPK9, R-SCC4F, R-BYFGV. Removing a
  socket file holds `host_scan` exclusively; each host keeps one owning connection, so a socket another runtime holds is
  never contacted; the socket directory is checked with `existing_hosts_dir` before a recorded terminal host is fenced
  or contacted; the verified signal requires the start identity and the exact `--socket` path; a replacement is spared;
  failed retries advance their backoff; an unreadable recorded agent host stays refused.
- **Protocol, helm, app and terminal host** (`crates/farhelm-proto`, `crates/farhelm-helm`, `crates/gui/farhelm-gui`,
  `crates/terminal-host/SPEC.md`): R-399SH, R-M429Y, R-2VD3M, R-B2QVC, R-M6373, R-WBB7X, R-APG16, R-FG7RX, R-2RM4X,
  R-25VX6, R-8KXJG, R-ZAA63, R-7GYHB, R-QPZ8A, R-068V0, R-5939G, R-P529B, R-A84PB, R-CYFE7, R-6DWQA, R-2TZ5M, R-X6EM7.
  No contract of these changes.

### Must change

For items marked **maintainer-confirmed**, text introduced as approved was agreed at planning; use it word for word. One
approved summary, R-06A3M's, has its ending tightened below, and the item says why. Text introduced as planned follows
from the settled behavior and may be tightened to match the code without changing what it promises. Update summary and
detail together wherever both are listed.

#### Maintainer-confirmed

**1. R-9BG71** (`CONTRACT/destructive-consent.md`, detail only; its summary line stays as it is). PR 1.
Maintainer-confirmed.

Current, first passage:

> A warning that explicitly covers all tabs still covers them, including one whose terminal has stopped answering:
> Delete or Replace ends the process the supervisor connected to there, without asking again. Under such a warning, a
> request that requires the agent to have ended still refuses over a tab whose process the supervisor never connected
> to, such as one it could not reconnect to after its own restart, and over a tab that is no longer shown while its
> process may still run. An unconditional Delete follows R-JTD92.

Approved, first passage:

> A warning that explicitly covers all tabs still covers them, including one whose terminal cannot be read (stopped
> answering, or answered with a tag this build cannot read, R-JTD92): Delete or Replace (whether for an ended agent or a
> matched failed run) ends the tab without asking again whenever the supervisor holds a verified process identity for it
> — either the process it adopted before losing contact, or the verified process serving the socket named in the tab's
> launch record (such as after a supervisor restart). Under such a warning, Delete or Replace still refuses over a tab
> whose process cannot be verified, whose launch record is damaged or unreadable, whose socket serves another terminal's
> host, or that is no longer shown while its process may still run, and over any unreadable recorded agent host. An
> unconditional Delete follows R-JTD92.

Current, second passage:

> Foreign session tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded hosts
> (except the session's own main terminal when the request may stop the agent, and a tab the warning covered whose
> process the supervisor connected to, both as above), and open terminal tabs the warning did not cover still refuse
> before teardown.

Approved, second passage:

> Foreign session tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded hosts
> (except the session's own main terminal when the request may stop the agent, and a tab the warning covered whose
> process is verified as above), and open terminal tabs the warning did not cover still refuse before teardown.

**2. R-06A3M** (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, summary and detail). PR 2.
Maintainer-confirmed.

Current summary:

> Reload finds each stored session's tab hosts by tab record; a usable live host tagged for that session and tab is
> adopted; a host that may run but cannot be used, a tag naming anything else or an unreadable record leaves a
> placeholder that lists the tab and refuses its close (an empty socket in detail).

Approved summary, with its ending tightened:

> Reload finds each stored session's tab hosts by tab record; a usable live host tagged for that session and tab is
> adopted; a host that may run but cannot be used, a tag naming anything else or an unreadable record leaves a
> placeholder that lists the tab and refuses its close when it cannot be verified from its record or its cleanup cannot
> be confirmed (R-KW9AD, R-7KBNE; an empty socket in detail).

The words approved at planning ended "refuses its close only when it cannot be verified from its record (an empty socket
in detail)". That "only" hides the refusals that R-TMNM3 requires and R-KW9AD's and R-7KBNE's details state: a child
that cannot be pinned, and a scope manager that cannot be used while the tag is unread. The tightening matches the
summary to that detail and leaves the approved guarantee as it is, which `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", allows without asking again.

Current detail, the sentences that change:

> The session's Delete settles it from its record (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: R-JTD92
> for a host that does not answer usefully, R-EEMBV for another terminal's host, R-M9NRD for an unreadable record, which
> Delete refuses). So the refused close names a Delete only where, going by that tab alone, it would end the tab, and
> does not promise that it will, since Delete also refuses over another record of the session that it cannot read
> (R-M9NRD); for an unreadable record it names the record and says that Delete is refused as well.

Planned detail for those sentences:

> A user's Close, Stop's tab close and the session's Delete each settle it afresh from its record, and end the tab when
> its process can be verified (R-KW9AD for a close; `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, R-JTD92,
> for Delete). They refuse a damaged record (R-M9NRD), another terminal's host (R-EEMBV, R-W9XEF), an unknown process, a
> refused socket directory (R-9K9QQ) and a start that cannot be settled. A refused close names a Delete only where,
> going by that tab alone, it would end the tab, and does not promise that it will, since Delete also refuses over
> another record of the session that it cannot read (R-M9NRD); for an unreadable record it names the record and says
> that Delete is refused as well.

**3. R-KW9AD** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, summary and detail). PR 2.
Maintainer-confirmed.

Current summary:

> A close of a tab whose host cannot be read is refused, unless an earlier close of that tab failed.

Approved summary:

> A user or Stop close of an unreadable tab host ends it directly when its process is verified (adopted process or
> settled tab launch record); automatic dead-tab reap and unverified tabs still refuse unless an earlier close failed
> (detail).

Current detail:

> When an earlier close of that tab failed, the close proceeds as a retry.

Planned detail:

> A user's Close or Stop's tab close ends an unreadable tab host when its process can be verified: through the process
> its handle adopted, or, for a startup placeholder, by settling its launch record (`<id>.tab-<tab id>.host`, its socket
> directory checked by R-9K9QQ) and then shutting down a host whose tag names the tab (R-W9XEF) or signalling the known
> process as Delete does (R-JTD92). A tab with neither, a missing or damaged record (R-M9NRD), a tag that names anything
> else, an unknown process or a refused socket directory is refused with nothing touched. So is a verified tab whose
> running child cannot be pinned (R-KQHJK), or whose tag was never read while the scope manager is unusable or did not
> answer in time (R-V4D35, R-EJ80N); R-7KBNE says what happens when the host is already gone. The automatic reap refuses
> an unreadable tab host (R-7FHN1). When an earlier close of that tab failed, a close or the reap proceeds as a retry;
> for a startup placeholder it verifies the host the same way again, or only sweeps once the host is confirmed ended
> (R-P4JPM).

**4. R-W9XEF** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, summary and detail). PR 2.
Maintainer-confirmed.

Current summary:

> A tab close acts only on hosts whose tag names one of the session's tabs; a close aimed at the agent's own runtime is
> refused.

Approved summary:

> A tab close acts only on hosts whose tag names that session's tab, or (for an unreadable startup placeholder) on the
> verified process serving the socket named in that tab's launch record (R-KW9AD); a close aimed at the agent's own
> runtime or an answering host tagged for another terminal is refused.

Current detail:

> The session's cell holds only hosts whose tag names one of its tabs: the open wrote that tag, and a reload checked it.

Planned detail:

> An adopted tab in the session's cell had its tag written at open or checked at reload, and its close ends only that
> host (or its adopted process, R-FYA95). When Close settles a startup placeholder from `<id>.tab-<tab id>.host`
> (R-KW9AD), an answering host with a readable tag must name this session and this tab, never the session's agent or a
> sibling tab, and a host that does not answer usefully or whose tag cannot be read is ended only by the verified signal
> to its known socket peer (R-BY6RJ). Foreign tags, damaged records, a socket another runtime of the session holds and
> unknown processes are refused.

#### Routine: follow directly from the settled behavior

**5. R-FECXS** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, summary and detail). PR 1.

Current summary, the clause that changes:

> "cannot tell" when unreadable (which refuses a guarded Delete unless its warning covered all tabs and the runtime's
> handle still holds the process it adopted)

Planned clause:

> "cannot tell" when unreadable (which refuses a guarded Delete unless its warning covered all tabs and either the
> runtime's handle still holds the process it adopted or the process of an unheld tab record's host is known, R-JTD92)

Current detail sentence:

> A tab's startup placeholder is settled from its record like the rest.

Planned detail sentence:

> A tab's startup placeholder is settled from its record like the rest; under a guarded Delete whose warning covered all
> tabs (for an ended agent or a matched failed run), an unreadable host of an unheld tab record whose process is known
> is ended by the verified signal (R-9BG71, R-JTD92), while an unknown process or an unreadable record still refuses
> (R-JTD92, R-M9NRD).

**6. R-JTD92** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, summary and first detail paragraph). PR 1.

Current summary:

> Unusable recorded hosts no runtime holds (R-MARCS) refuse guarded Delete (unconditional signals known process without
> root, refusing if unknown); an agent host whose tag this build cannot read, or a refused socket directory (R-9K9QQ),
> refuses every Delete (detail).

Planned summary:

> Unusable recorded hosts no runtime holds (R-MARCS) refuse guarded Delete, except that a guarded Delete whose warning
> covered all tabs signals a known-process recorded tab host without a root like an unconditional Delete (refusing if
> unknown); an agent host whose tag this build cannot read, or a refused socket directory (R-9K9QQ), refuses every
> Delete (detail).

Current detail, the part after "whose process is known (...)":

> a guarded Delete refuses, since whether its program runs cannot be told (for an ended agent, also when its warning
> covered all tabs and the record is a tab's; a tab that a handle still holds follows R-FECXS); an unconditional Delete
> ends that process with the verified signal after the sweep, without connecting again, and gives the sweep no root, so
> the program is reached by the marker sweep, the scope kill and its hangup.

Planned detail for that part:

> an unconditional Delete, or a guarded Delete whose warning covered all tabs (for an ended agent or a matched failed
> run) when the record is a tab's (`<id>.tab-<tab id>.host`; a tab that a handle still holds follows R-FECXS), ends that
> process with the verified signal after the sweep, without connecting again, and gives the sweep no root, so the
> program is reached by the marker sweep, the scope kill and its hangup. Any other guarded Delete refuses, since whether
> its program runs cannot be told.

The sentences after it, on an unknown process and on an agent host with an unreadable tag, stay.

**7. R-FYA95** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, summary and detail). PR 1.

Current summary, the clause that changes:

> (or, on an unconditional Delete, the known process)

Planned clause:

> (or, on an unconditional Delete or one that let an unreadable recorded host through under R-JTD92, the known process)

Current detail sentence, in the paragraph on agent hosts:

> A recorded host that did not answer usefully before teardown is ended by the verified signal to its known process on a
> Delete that let it through (R-JTD92).

Planned detail sentence:

> A recorded host, terminal or agent, that did not answer usefully before teardown is ended by the verified signal to
> its known process on a Delete that let it through (R-JTD92), which for a tab's record includes a guarded Delete whose
> warning covered all tabs.

**8. R-1P2ZG** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, first and second detail paragraphs). PR 1.

Current words, first paragraph:

> a recorded agent host whose socket directory is refused (R-9K9QQ), until the directory is private again

Planned words, since the check now covers terminal records too (item 18):

> a recorded host whose socket directory is refused (R-9K9QQ), until the directory is private again

Current sentences, second paragraph:

> A Delete or Replace of a session whose agent has ended also keeps refusing, even when its warning covered the tabs,
> while a tab's host that the supervisor could not reconnect to after its restart does not answer. A Delete while the
> agent runs ends that host if its process is known.

Planned text: remove both sentences. The rest of the known gap stays: no-tabs Delete and Replace over unreadable hosts,
damaged records, foreign tags, unknown processes and unreadable agent records.

**9. R-JGQCF** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, fourth detail paragraph). PR 1. This removes
the disagreement recorded in `review_feedback_queue/failed-chat-delete-ends-unreadable-tab.md`.

Current sentence:

> For Delete, once the run matches, only a remaining liveness condition requires guarded host checks (R-JTD92).

Planned sentence:

> For Delete, once the run matches, guarded host checks still run under the request's tab coverage (R-9BG71, R-FECXS,
> R-JTD92): unreadable recorded agent hosts, unreadable held tabs without an adopted process, hidden gone tabs whose
> adopted host still runs, and (when tabs were not covered) any open or unreadable tab still refuse, while a warning
> covering all tabs lets verified unreadable tabs through.

The sentences around it stay.

**10. R-NNGTQ** (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, first detail paragraph). PR 1, then PR 2.

Current sentence:

> Exception: a guarded Delete whose warning covered all tabs ends an unreadable tab host if its handle still holds the
> process adopted earlier, at both points (R-9BG71).

Planned sentence, PR 1:

> Exception: a guarded Delete whose warning covered all tabs (for an ended agent or a matched failed run) ends an
> unreadable tab host when the supervisor holds a verified process identity for it: the process its handle adopted
> earlier, at both points, or the known process of a recorded tab host no runtime holds, as after a supervisor restart
> (R-9BG71, R-JTD92).

Planned addition after it, PR 2:

> A user's tab Close and Stop's tab close likewise end a verified unreadable tab host (R-KW9AD); the automatic reap does
> so only to retry a close that failed (R-P4JPM).

**11. R-KQHJK** (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, summary and detail). PR 2.

Current summary, its opening:

> Stop, Restart, Delete and the rollback of a create or a Restart whose host started take their kill root from the
> host's child

Planned opening:

> Stop, tab Close, Restart, Delete and the rollback of a create or a Restart whose host started take their kill root
> from the host's child

Current detail, its opening:

> Stop, Restart and Delete take the root of their process sweep from the host's child as pinned at adoption (pid plus
> start identity), re-checked against the process table, also when they find no live agent but that pinned child still
> runs

Planned detail: keep that text, and add this paragraph after its paragraph:

> A user's tab Close and Stop's tab close root the same way: an adopted tab, readable or not, at the child pinned at
> adoption (a retry of its failed close takes no root, since the earlier close already swept from that child or found
> its shell exited), and a startup placeholder whose host answers with the tab's tag at its child, pinned over that
> checked connection. A child that runs but cannot be pinned refuses the close. A placeholder that does not answer
> usefully gives no root, unless its handle kept the child an earlier runtime pinned.

Rename the detail heading to "Kill roots for Stop, tab Close, Restart and Delete".

**12. R-7KBNE** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, detail). PR 2.

Current sentence:

> A close then uses the scope the tag names; roots the sweep at the child only while it runs; tells the attached viewer
> the tab closed before the host ends (a grid stream would otherwise report its terminal ended first); ends the host as
> a failed open does (R-QM9QE), except that for a runtime that judged its host gone from its socket alone, the process
> it adopted is confirmed gone first, by the verified signal; runs a marker-only sweep to catch what outlived the
> hangup; and removes the record only once the end is confirmed and that sweep succeeded.

Planned detail: keep that text, and add these paragraphs after its paragraph:

> A user or Stop close of an unreadable adopted tab (R-KW9AD) follows the same order, roots at the child pinned at
> adoption (R-KQHJK), and ends only the adopted process by the verified signal, never whatever has replaced it at the
> socket (R-NJAEC, R-FYA95).
>
> A user or Stop close of a startup placeholder first settles its launch record. A host whose tag names the tab
> (R-W9XEF) has its recorded scope kept on the tab for any retry and its running child pinned, and is shut down over
> that checked connection. A known process that does not answer usefully, or whose tag cannot be read, is ended by the
> verified signal; when the tab's tag was never read, its scope is unknown, so the close also requires a usable scope
> manager on a platform with scopes and keeps the portable sweep (R-TMNM3, R-V4D35, R-EJ80N). A child that cannot be
> pinned, a scope manager that cannot be used, or a failed sweep before the end, on a user's first close refuses with
> nothing detached, ended or marked (R-W9PAV). A host already gone counts as confirmed ended: it is swept for under the
> same scope rule, and a sweep that fails, or a scope manager that cannot be used, hides and marks the tab for retry
> like a failed sweep after the end (R-W9PAV, R-YDVED). A retry after a confirmed end only sweeps; any other retry
> verifies again; each backs off when it fails (R-P4JPM).

**13. R-1TMAS** (`CONTRACT/terminal-tabs.md`, detail). PR 2.

Current detail: none beyond its `enforced_by` line. The summary stands: "A tab can be closed individually, which kills
its shell and its processes; that is the whole per-tab operation set in v1."

Planned detail:

> Closing an unresponsive shell tab ends it directly whenever Farhelm can verify which terminal host process belongs to
> it (whether previously adopted or verified from its tab launch record after a supervisor restart), and refuses when it
> cannot, or when it cannot confirm the cleanup (R-A2RY0).

**14. R-V4D35** (`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, summary and detail). PR 2. Required by
R-TMNM3, which does not change.

Current summary, its last clause:

> and an unreadable tag counts as unscoped.

Planned clause:

> and an unreadable tag keeps the portable sweep required, while closing such a tab on a platform with scopes still
> requires the user manager (R-EJ80N).

Current detail sentence:

> A tab whose host's tag cannot be read (a startup placeholder) counts as unscoped, which keeps the portable sweep
> required.

Planned detail sentence:

> A tab whose host's tag cannot be read (a startup placeholder) may or may not have a scope. The portable sweep stays
> required (R-HBEHS), and a close of such a tab on a platform with scopes also asks the user manager again and refuses
> when it is unusable or did not answer in time (R-TMNM3, R-EJ80N).

**15. R-EJ80N** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, summary and detail). PR 2. Required by
R-TMNM3.

Current summary, its opening:

> After a timed-out scope probe, Stop and tab close on a recorded scope, and Delete, refuse until a minute after the
> latest such probe

Planned opening:

> After a timed-out scope probe, Stop and tab close on a recorded scope, tab close of a startup placeholder whose tag
> was not read, and Delete, refuse until a minute after the latest such probe

Current detail, its opening:

> After a scope probe timed out, Stop and tab close on a session or tab whose scope is recorded (a scoped launch row, or
> a tab whose host's tag records a scope) wait out the one-minute re-probe interval (R-YR8KD)

Planned detail: keep that text, and add after the sentence that begins "Delete does the same":

> So does a close of a startup-placeholder tab whose tag could not be read, on a platform with scopes, since that tab
> may have one (R-V4D35).

**16. R-YR8KD** (`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, detail). PR 2. Required by R-TMNM3.

Current sentence:

> Teardown probes again after a definite negative when it holds evidence of a scope, and always for Delete, and waits a
> minute after a time-out (R-EJ80N).

Planned sentence:

> Teardown probes again after a definite negative when it holds evidence of a scope or closes a tab whose tag could not
> be read (R-V4D35), and always for Delete, and waits a minute after a time-out (R-EJ80N).

**17. History entries** (R-SMCM7). No current text; these are additions. Each is dated, cites the rule IDs, says that
the 2026-12-24 ruling is revised where it is, and records lasting decisions only. The source is this plan's planning
questions and, for Delete, the council decision the first TODO entry names.

- PR 1: `spec-lore/HISTORY.md` (R-9BG71, maintainer-confirmed),
  `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md` (R-FECXS, R-JTD92, R-FYA95, R-1P2ZG, R-JGQCF), and
  `spec-lore/crates/farhelm-supervisor/src/hosts/HISTORY.md` (R-NNGTQ, R-9K9QQ; the terminal module has no history file
  of its own). The sweep history gives the old reason for refusing a recorded tab, that the process at its socket is not
  known to be the tab's; say that the maintainer now accepts the launch record plus the verified socket peer as that
  proof. The hosts history of 2026-12-12 says why R-9K9QQ named only agent hosts; say why it no longer does.
- PR 2: `spec-lore/HISTORY.md` (R-1TMAS, R-BV9CM),
  `spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md` (R-KW9AD and R-W9XEF,
  maintainer-confirmed; R-7KBNE, R-P4JPM, R-7FHN1),
  `spec-lore/crates/farhelm-supervisor/src/service/core/host_handover/HISTORY.md` (R-06A3M, maintainer-confirmed),
  `spec-lore/crates/farhelm-supervisor/src/hosts/HISTORY.md` (R-KQHJK, R-NNGTQ, R-9K9QQ), and
  `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md` (R-V4D35, R-EJ80N, R-YR8KD). `spec-lore/HISTORY.md`
  also has a separate 2026-12-24 entry for R-06A3M, on what a refused close says; the new root entry says that it is
  partly superseded: Close now ends tabs for which it used to name a Delete while the agent runs, and since PR 1 the
  advice no longer asks for a running agent.

**18. R-9K9QQ** (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, summary and detail). PR 1, then PR 2. Required by
the approved R-9BG71 and by R-JTD92, which already say that a refused socket directory refuses the Delete.

Current summary:

> A missing socket directory means no hosts; a refused directory shape fails scans and blocks every agent-host contact
> or first-stage fence, leaving the host unavailable (never gone) until the directory passes again (detail).

Planned summary, PR 1; PR 2 changes "Delete's settling" to "Delete's or a tab close's settling":

> A missing socket directory means no hosts; a refused directory shape fails scans and blocks every agent-host contact
> or first-stage fence, and Delete's settling of a terminal host no runtime holds, leaving the host unavailable (never
> gone) until the directory passes again (detail).

Current detail: the paragraph that begins "An agent host is reached by name rather than by scan" covers agent hosts
only.

Planned detail, PR 1: keep that text, and add this paragraph after its paragraph. PR 2 changes "when Delete settles it"
to "when Delete or a tab close settles it":

> A terminal host that no runtime holds, named by a launch record or by a startup placeholder no record names, is held
> to the same check when Delete settles it, before its first stage is fenced or its socket contacted.

**19. R-BV9CM** (`CONTRACT/terminal-tabs.md`, summary; the detail stays true). PR 2.

Current summary:

> A tab close's retry lives only while the supervisor runs; after a supervisor restart, what remains is left to the
> session's Delete (accepted).

Planned summary:

> A tab close's retry lives only while the supervisor runs; after a supervisor restart, what remains is left to a new
> Close or Stop while the tab is still listed, and otherwise to the session's Delete (accepted).

**20. R-P4JPM** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, detail; the summary stays true).
PR 2.

Current sentence:

> A retry whose own sweep fails moves the next try on too.

Planned sentences:

> A retry that fails moves the next try on too, whether its sweep failed or, for a startup placeholder, verifying the
> host or checking its scope again did (R-KW9AD). Once a close confirmed a placeholder's host ended, or found it already
> gone, its retries only sweep; the one sweep of a host found gone counts as the sweep after the end.

**21. R-7FHN1** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, detail). PR 2. A marked startup
placeholder that answers on a retry has no runtime.

Current words:

> The tab's host is then ended through its runtime or by the verified signal, which checks the host's own identity

Planned words:

> The tab's host is then ended through its runtime, over a connection whose tag was just checked (R-W9XEF), or by the
> verified signal, which checks the host's own identity

### Planning checklist of concerns

Triggers in the root `INTERNALS.md`:

- **R-3BX7G, supervisor wire: no.** No message, `DeleteGuard` variant, framing, stream or launch-record format changes.
- **R-6D400, terminal and agent host wire: no.** No frame, client tag, negotiation, adoption, replay or checkpoint
  change.
- **R-RDJKN, release site and web: no.** No fetch changes.
- **R-ZM4W8, persisted state: no.** No schema, record format, directory layout or default changes. The plan only reads a
  distinction that launch-record file names already carry.
- **R-QMPWJ, running sessions across builds: yes.** Opened `SHARED/running-sessions.md`,
  `CONTRACT/durability-and-upgrades.md`, and the CONTRACT files of the supervisor's hosts, hosts/terminal, service/sweep
  and host_handover modules. Tabs started by another build keep their record name and `--socket` argument. A tab from a
  newer build whose tag this build cannot read is now ended by a tab-covering Delete and by Close, both confirmed at
  planning. Damaged records, foreign tags and unknown processes keep failing closed.
- **R-C5698, installer and updater layout: no.**

Concerns no path can route (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):

- **What an older or newer component sees: no.** No wire, schema, stored format or snapshot fixture changes.
- **What survives a restart, or what a running session needs after an update: yes.** Opened the files under R-QMPWJ plus
  `CONTRACT/terminal-tabs.md` and the host_launch CONTRACT. A frozen tab still survives a supervisor restart; what
  changes is that a confirmed Delete or a Close can then end it. No refusal over unverified state is weakened.
- **Installer, updater, Mac bundle or release site: no.**
- **CLI surface agents are taught, or what an agent sees: no.** Checked `CONTRACT/agent-cli-core.md` (R-1K60C, R-XSZ2K,
  R-YJHT6, R-WEFWM). `farhelm agent delete` keeps its flags and output format and inherits R-9BG71.
- **Outbound connection, credential flow, trust decision or destructive action: yes, destructive action.** Opened
  `CONTRACT/destructive-consent.md`, `CONTRACT/sessions-delete.md`, `CONTRACT/terminal-tabs.md`,
  `CONTRACT/process-cleanup.md`, `CONTRACT/sessions-lifecycle.md`, `CONTRACT/agent-cli-core.md`, `CONTRACT/global.md`
  and the supervisor contracts above. Every termination needs consent that covered the tab (a tab-covering Delete or
  Replace, a user's Close, or a Stop allowed to close tabs) and a verified process identity. The consent-rule changes
  are maintainer-confirmed.
- **Per-harness or per-provider branch outside the places `AGENTS.md`, "Code rules", names: no.**

## Release note

No release note needed.
