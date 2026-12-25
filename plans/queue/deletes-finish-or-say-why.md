# Deleting a session finishes, or says what is left

A confirmed Delete no longer gets stuck behind a hung terminal tab or an agent that is setting up a sandbox. When a
Delete, Stop, Replace or Restart fails or leaves something behind, Farhelm says so truthfully, even if the answer comes
late.

## Goal

- **Hung tabs.** The agent has ended, a shell tab has stopped answering, and the user confirms a Delete whose question
  covered the open tabs. Farhelm ends the tab and deletes the session without a second question. It still refuses when
  the question did not mention a tab, when the agent runs again, or when Farhelm lost track of the tab's process.
- **Tabs already ended.** A tab whose close confirmed that its terminal ended never makes Delete refuse, at any point.
- **Undeletable agents.** When no Delete can end the session's agent (its host belongs to another session or a newer
  Farhelm), Delete always gives that reason and its way out, for a failed run too.
- **Environment launches.** The user can delete or replace a session whose agent is waiting for a new sandbox or
  container. The Delete goes ahead at once, and the launch carries on.
- **Stop.** A Stop sent from a display showing an ended agent refuses when Farhelm cannot tell whether a chat agent
  ended.
- **Failed starts.** A failed Restart, or a failed create, of a terminal agent also stops the agent process it had
  started, including where Farhelm has no systemd scope for it.
- **Containers.** A Podman container that has stopped is not reported as possibly running because removing it failed.
- **Checkouts.** Deleting a session in an environment does not briefly list its checkout as a failed removal. When a
  checkout was never moved, the notice names the folder where it still is and does not send the user to the trash.
- **Uploads.** An upload interrupted by a Delete is not told that the session was deleted when that Delete then fails.
- **Several notices.** When several deletions each leave something behind, every notice stays visible until dismissed.
- **Late failures.** When a Delete or Replace fails after Farhelm stopped waiting for the host, the reason appears in
  the notices bell. The notice names the session and says that the action failed, or that Farhelm could not confirm it.

## Outcomes

- `trailing-sweep-roots-misses-host-ended.md` (`fix code`, PR 1): the check just before processes are swept must exempt
  a tab whose close confirmed its host ended, as R-FECXS requires. About 25 lines. **Size gate:** if this fix's diff
  goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog
  fragment), execution blocks and brings the item back to the maintainer. No other outcome here has a size gate.
- `trailing-failed-run-delete-hides-undeletable-host.md` (`fix code`, PR 1): Delete must check for the undeletable host
  first, as Stop does. About 20 lines.
- `trailing-stop-guard-passes-failed-direct-launch.md` (`fix code`, PR 2): a guarded Stop must also refuse when a chat
  agent has no connection and is not known to have no host. About 40 lines.
- `environment-delete-false-trash-failure.md` (`fix code`, PR 3): take the trash remover's marker before the Delete is
  committed and release it once the removal is queued. About 25 lines.
- `delete-notice-points-to-trash-when-nothing-moved.md` (`fix code`, PR 3): say that the folder may have moved only when
  a destination was journaled; otherwise say that it was left in place. About 40 lines.
- `failed-delete-tells-upload-session-deleted.md` (`fix code`, PR 3): say "the session is being deleted", which is true
  whether or not the Delete succeeds. About 12 lines.
- `stopped-container-reported-maybe-running.md` (`fix code`, PR 4): count a confirmed stop as success whatever the
  removal does, or report the failed removal in its own words. About 30 lines.
- `failed-terminal-restart-sweeps-without-root.md` (`fix code`, PR 5): pin the new agent's process before ending its
  host in the failed Restart, and sweep from it. One change can cover failed creates too. About 60 lines.
- `trailing-hung-shell-tab-blocks-close-and-delete.md` (`fix spec+code`, PR 6): a Delete whose warning covered the tabs
  ends an unresponsive tab, at both refusal points, following the council decision of 2026-12-23. The entry names
  R-9BG71, R-NNGTQ, R-JTD92 and R-FECXS. About 100 lines.
- `delete-waits-for-agent-environment-launch.md` (`fix spec+code`, PR 7): a Delete must not wait for an environment
  launch that the asking agent started. The entry lists two shapes: (a) release the fence once the launch is handed to
  its own task, which removes the wait, or (b) bound the wait and explain it. It names R-XMMNT, R-MZC01 and R-4TE2D.
  About 130 lines. PR 7 builds neither shape literally; "By the planner" says why.
- `delete-notice-band-drops-left-behind-paths.md` (`fix code`, PR 8): keep unread notices as a list in the band. About
  90 lines.
- `late-delete-replace-failure-only-logged.md` (`fix spec+code`, PR 9): put a late failure of Delete or Replace into the
  notices bell, the way a late success notice already gets there. The entry names R-068V0. Replacing the stale line on
  the session is a further step and is not required. About 120 lines.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer

- A confirmed Delete that covered the tabs ends a hung tab without a second question. It refuses in the three cases
  under "Goal". (Council decision of 2026-12-23, which the maintainer agreed with:
  `product-council/decisions/2026-12-23-delete-session-with-hung-tab.md`.) Closing only the hung tab stays refused; that
  was not part of the question.
- **After a supervisor restart, a hung tab that Farhelm could not reconnect to stays refused once the agent has ended**
  (answered 2026-12-24: "No, keep refusing"). This keeps the council's decision, which says that Farhelm "may no longer
  be able to tell which process belongs to the hung tab, and then it must not guess." Replace follows the same answer.
- **The rule texts marked "Approved" under "Must change" are approved as shown** (answered 2026-12-24): R-9BG71,
  R-NNGTQ, R-FECXS, R-JTD92, R-1P2ZG, R-06A3M, R-4TE2D, R-MZC01, R-XMMNT, R-74JV4 and R-CP3RF. Use them word for word.
- **No release note is needed** (answered 2026-12-24). Every PR still adds its changelog fragment.
- Whatever was dropped or refused is reported where the user acted, or in the notifications if they have moved on.
- One slow, failed or oversized thing must not block everything around it.
- Of the wrong-process and stuck cases, fix those where Farhelm would act wrongly or leave the user stuck.

### By the planner

- **Close's advice changes for that tab.** Close says today that deleting the session ends it, which would not be true
  once the agent has ended. Where the host does not answer, it says instead that deleting the session while its agent is
  running ends it.
- **An existing disagreement about failed runs stays as it is.** R-9BG71, confirmed on 2026-12-13, says that a Delete of
  a displayed failed run refuses over an unreadable recorded host. The code goes on over a terminal's
  (`still_alive_for_delete`), and R-JGQCF leans the same way. No outcome settles this, so PR 6 changes neither the
  behavior nor what the rules say about it.
- **The environment launch wait ends early in the helm, when a user's Delete or a Replace needs the fence.** The asking
  agent gets the existing "still being set up, it carries on" answer, and that answer releases the fence. This removes
  the wait, as shape (a) does. Releasing the fence at the hand-over instead would let an agent's own Delete of the
  asking session through while the launch still runs, which R-91RPV and R-3GFG3 refuse today.
- **An agent's Delete does not end that wait.** It is normally refused while the fence is held. Ending the wait for it
  would cost the waiting agent its result, and would make it a race whether the Delete is refused.
- **A confirmed container stop counts as success** whatever `podman rm` does; the failed removal is logged. R-78MJ0
  already says this. A separate notice would need more plumbing for something harmless.
- **One Dismiss clears every notice in the band.** Separate buttons would add controls the outcome did not ask for.
- **Late failures reuse the late Delete notice** with one optional field, so the database schema and its kind constraint
  stay as they are.
- **The late failure also covers the Delete of one session in an environment**, because it shares the route. Deleting
  the whole environment (R-3575J) and Suspend or Resume (R-SQRNA) keep their own rules.
- **The Stop guard and the container fix have PRs of their own**, because they do not change the same code as the
  others.

## Implementation outline

Line numbers move; function names are the anchor. Everything here was checked by reading the code, not by running it.

### PR 1: Delete refuses only for a true reason

- In `SessionHosts::sweep_roots` (`crates/farhelm-supervisor/src/service/session_hosts.rs`), add `!tab.host_ended` to
  the condition that refuses an unavailable tab. Keep the `pinned_child_root()` read that follows. `untold` and
  `live_tabs` already make this exemption (R-FECXS). Test: extend
  `a_tab_whose_close_confirmed_its_host_ended_is_not_untold_for_delete` with `sweep_roots(true)`.
- In `Supervisor::still_alive_for_delete` (`crates/farhelm-supervisor/src/service/core.rs`), ask
  `direct_agents::undeletable_direct_host` once, before the `match guard`, and remove the three later calls. The
  failed-run check then cannot hide its answer (R-0GZCQ, R-NNGTQ, R-FYA95). Test: beside
  `an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown`, use the guard that
  `DeleteGuard::for_session` draws from the listed row, for a foreign tag and for a newer Farhelm's tag.

### PR 2: Stop refuses when it cannot tell

- In `handle_stop_session` (`crates/farhelm-supervisor/src/service/handlers.rs`), `refuse_if_agent_running` also refuses
  for a direct agent with no runtime whose evidence is `Unattributed`. Reuse `entry_evidence` (`service/status.rs`),
  which already holds the "no runtime and not known to have no host" rule, instead of a third copy of it.
- A recorded exit (`Exited` or `Interrupted`) is authoritative evidence, and the session lists as ended because of it,
  so the guard passes then. A recorded `Error` is not. Whether a session can reach the first state with no runtime was
  not established.
- The message says that Farhelm cannot tell whether the agent ended, not that it runs again, and names a way out that
  works: Restart if it is offered, and Delete only when the session does not list as Error. For an Error it says that
  deletion is blocked because the failed run cannot be identified, as `stopped_direct_refusal` does (R-1P2ZG). An
  unguarded Stop does not change (R-JGQCF, R-9BG71, R-2ABHP).
- Test: such an entry, which today reaches the stop; one with a proven missing host and one with a recorded exit, which
  must both still pass; both forms of the message.
- Not built: a new guard or wire field.

### PR 3: true messages from a Delete

- `finish_teardown_steps` (`crates/farhelm-supervisor/src/service/teardown.rs`): when the teardown will discard a
  checkout, take `trash_remover.retiring()` just before `delete_session_archiving_memberships` and hold it until
  `enqueue` has run, or until the step fails. `delete_checkout_trash` in `service/core.rs` is the model. Directory
  admission is held there, as R-M2PHD requires; drop the marker before admission is released (also R-KVBZ1). Test: list
  the trash between the commit and the enqueue; no entry may say that background removal is unavailable. This may need a
  fault gate in that window.
- `archive_last_reference` (same file): when the live-row archive fails, decide by the registry row read afterwards.
  Only a journaled destination (`archive_pending`) means the folder may have moved; otherwise return
  `ArchiveSkipped::untouched`. If that read fails, keep "may have moved". `current_archive_destination` already does the
  read but returns `None` for both cases, so the fix has to separate them. `archive_move_with_effects`
  (`crates/farhelm-supervisor/src/working_copies.rs`) refuses in several ways before it writes the journal (R-74JV4,
  R-0H21T). The recovery branch for pending rows does not change. Test: beside
  `a_refused_archive_rename_leaves_the_checkout_with_a_notice`, with a trash folder that cannot be created.
- The `abort_session_uploads` call in `teardown.rs`, and in `service/uploads.rs` every message that a Delete's
  cancellation signal produces: the cancelled start in `stage_upload`, both cancelled branches of `commit_upload`
  (waiting for the claim, and during publication), and `commit_without_upload`. Say that the session "is being deleted"
  or "was being deleted while this upload was in flight". Keep the error kinds, and keep "nothing was published" and
  "publication completion is unknown" where each stands today (R-632BV). The check that finds the session really gone
  keeps "was deleted" (R-A24HN, R-1N89H). Correct the comments in `uploads.rs` that call the session gone in those
  cases. Update the tests that pin the old words, and add a failed Delete to one of them, with an upload that is still
  waiting to start.
- Not built: recording in the remover why a Delete could not move a discarded checkout aside. The finding mentions it,
  the outcome does not ask for it.

### PR 4: a stopped container is not called running

- `stop` in `crates/farhelm-supervisor/src/service/sweep/podman.rs`: once the container is confirmed stopped, still run
  `podman rm`, log its failure and return success (R-78MJ0, R-AB8JM). A removal that never answers must not turn the
  confirmed stop into a failure either; check which deadline ends first. Scope and process cleanup still follow.
- Test: change the two rows that expect failure in `stop_checks_failed_state_and_finishes_auto_removal`, and add a
  removal that hangs.

### PR 5: failed starts clean up from the agent's process

- Extend `end_host_tagged_for` (`crates/farhelm-supervisor/src/service/core/host_launch.rs`), whose one caller is
  `end_launch_host`, so that it can pin the host's child with `hosts::terminal::pin_child` over the connection whose tag
  matched, before it shuts the host down over that connection, and return the root. Do not copy the function, and do not
  merge it with `end_agent_host_rooted`: the two use different connections and confirmations.
- When the child runs but cannot be read, still end the host over that connection and report the process cleanup as
  unconfirmed. A failed create then keeps its failed session (R-A2RY0, R-3ZX8N), and a failed Restart stays ambiguous
  (R-ZWW0Y). Leaving the host running would break R-FPGPW and R-RZQAY.
- `unwind_failed_host_relaunch` (`service/core/host_restart.rs`) passes the root to `reap_process_tree` instead of
  `None`. A root that was read is used even if the host's end was not confirmed; the outcome then stays ambiguous and
  the pending scope cleanup is still recorded (R-9A5TQ). Without a root,
  `failed_terminal_restart_checks_again_after_the_starter_ends` still expects no sweep there.
- `tear_down_relaunch_deleted_meanwhile` (same file) also sweeps without a root, although it holds the adopted new host.
  Pass that host's pinned child, as R-KQHJK already requires.
- Use the same step for a failed create in `service/core.rs`, whose `sweep_failed_create` call gets no root today.
  `retain_unconfirmed_create` can already remember the root for a session that is kept.
- Keep R-1C96D: a failed Restart removes its launch's profile only once the process tree is confirmed swept.
- Binding rules: R-KQHJK and R-9A5TQ (changed), R-FPGPW, R-RZQAY, R-3ZX8N, R-C0AHZ, R-ZWW0Y, R-VWAAM, R-SB991, R-TMNM3,
  R-A2RY0, R-BQ832, R-XJFA6.
- Tests: a terminal version of `check_failed_start_with_a_running_agent` (`service/core/tests/direct_agents.rs`): no
  scope, no readable marker, the start fails after the agent started, and the agent process must be gone, for a Restart
  and a create. A child that cannot be read, for both. A Restart whose session was deleted meanwhile. A deleted session
  with an unconfirmed host end and a root that was read, which keeps its obligation. Add the last one to `enforced_by`
  of R-9A5TQ and the others to that of R-KQHJK.
- Not built: a root for a failed tab open (`unwind_unstarted_tab`, R-QM9QE), which the outcome does not name.

### PR 6: end a hung tab the user agreed to close

- "Tabs covered" means the guard is `AgentEnded`, or `FailedRun` with `refuse_if_tabs_open` false. Put it in one method
  on `DeleteGuard` (`crates/farhelm-proto/src/lib.rs`) beside `failed_run()`. In `still_alive_for_delete` it equals
  `!require_no_tabs`. No wire change.
- First refusal: `still_alive_for_delete` asks `SessionHosts::untold`. When tabs are covered, skip a tab whose host
  reads `Unavailable` if its handle still has the process adopted earlier (`adopted_process()`).
- Second refusal: `prepare_teardown` (`service/teardown.rs`) passes `false` to `sweep_roots` when tabs are covered. That
  argument serves only the unreadable-tab check, and the function then uses the pinned child, as it does for an
  unconditional Delete. Confirm that a tab which answers at the first check always has an adopted process. If it may
  not, keep a check in `sweep_roots`, so that the refusal comes before teardown.
- Ending the tab needs nothing new: `SessionHosts::end` already ends it through `end_launch_host`, with the verified
  signal to the adopted process. If that is not confirmed, the session is kept (R-FYA95, R-A2RY0).
- Still refused, when the request requires that the agent has ended: a tab with no adopted process, a recorded host that
  does not answer, an unreadable agent host or main terminal, and a tab that reads gone while its process runs, since
  the app hides that tab. A Delete that may stop the agent behaves as it does today. So does a Delete of a displayed
  failed run, which goes on over an unreadable tab host while that run's host is not gone (see "Decisions already
  made").
- An agent's Delete with `--stop-if-running` of an ended agent's session with tabs sends `AgentEnded` too, so it also
  ends a hung tab. Its card describes the same tabs (R-2RM4X). Replace shares the guard and does the same.
- In `host_tabs.rs`, change the Close message for a startup placeholder as described under "Decisions already made".
  Give the advice only for a host that does not answer usefully. Every Delete refuses over another terminal's host or an
  unreadable record (R-EEMBV, R-M9NRD), so the message must not send the user there.
- Tests, using the guard `DeleteGuard::for_session` draws from the listed row: the runtime case beside
  `a_tab_runtime_that_becomes_unreadable_is_untold_and_deleted`, and the restart case beside
  `an_unreadable_tab_host_at_restart_is_listed_refused_and_deleted` (both `crates/farhelm/tests/e2e/host_tabs.rs`),
  whose Delete while the agent runs must keep working. Cover a tab that goes silent between the two checks, a failed run
  whose host has gone (a held hung tab is ended, a startup placeholder refuses), and a no-tabs Delete over a hung tab,
  which still refuses. `delete_refuses_a_tab_that_becomes_unreadable_between_its_checks` uses guards that allow no tabs
  and must keep passing. `guarded_delete_refuses_a_tab_lost_before_taking_its_root` uses `AgentEnded` and pins the old
  refusal: change it to a guard that allows no tabs, and add the covered case beside it. Add the new tests to
  `enforced_by` of R-9BG71, R-NNGTQ and R-FECXS.
- Not built: a tab health state in the session list, a new question, a way to close only the hung tab.

### PR 7: Delete does not wait for an environment launch

- `Approvals::deny_session` (`crates/farhelm-helm/src/approvals.rs`) already marks a session as being deleted before the
  helm forwards a Delete. Add a wake-up that tells waiters about a new mark, and a parameter that says whether this
  Delete ends launch waits. Do not add a second table.
- In the environment launch handler (`crates/farhelm-helm/src/agent_requests.rs`, the
  `timeout(ENVIRONMENT_LAUNCH_WAIT, result)` wait), also stop waiting when the asking session has such a mark. Subscribe
  before checking the mark, so none is missed. The launch is already registered on its own task, so ending the wait does
  not end it. Answer with the existing `Timeout` error, and take the number of minutes out of its text so that it is
  true for both endings.
- The user's Delete (`delete_session_teardown` with no agent connection) and the Delete inside Replace
  (`finish_replacement`) end the wait. An agent's Delete does not. `sandbox::delete_environment_session` does not need
  to: R-53E06, R-YJGVF and R-8WQ9G refuse every new-environment launch from inside an environment.
- If such a Delete is then refused, the asking agent has still been told that the launch carries on, which is true.
- Binding rules: R-4TE2D, R-MZC01, R-XMMNT, R-J2P84 and R-GX2TV (changed), R-3GFG3, R-91RPV, R-J2N01, R-VG710, R-56C4C,
  R-2K7GT, R-S6GA7, R-N7GHQ, R-EMX7P, R-Z74K5.
- Tests: hold a launch and delete the asking session; the wait ends at once and the launch still completes. The same for
  Replace. A mark set before the wait starts also ends it. An agent's Delete leaves the wait running.
- Not built: a new relay message, or cancelling the launch.

### PR 8: keep every Delete notice

- In `crates/gui/farhelm-gui/src/session_list/delete_notice.rs`, `Shown.notice` becomes a list, newest last. `notice`
  and `environment_delete` append to it. A "stays" count still replaces an earlier count and retires as it does today,
  and its retirement keeps the notices. Dismiss clears everything. Each notice stays its own host text (R-7KPFS).
- The notices get a bounded height and scroll in the labelled `ScrollBox`
  (`crates/gui/farhelm-gui/src/components/scroll_box.rs`), which is a tab stop with scroll keys (R-W4PPP, R-A06TZ,
  R-KNSJK, R-R6TZG). Dismiss stays outside it and always visible; when it held focus, focus goes home (R-S0XCJ).
  `session_list/attention.rs` has a capped scroll area in the same column to follow for the height.
- A new notice scrolls into view without moving focus, as R-PNXHJ requires of banners. `ScrollBox` keeps its scroll
  handle to itself, so let it take one, or draw the region with `components::scroll_stop_on`. Each notice's element ID
  comes from a counter, not its position (R-SAMRN).
- Update the module docs of `delete_notice.rs` and `session_list/replace.rs`, and the R-74JV4 gap entry in
  `docs/gpui/parity/sidebar-and-session-view.md`: a newer notice no longer replaces an earlier one (R-74JV4).
- Tests: in `delete_notice_tests.rs`, the test
  `a_later_notice_replaces_the_band_and_one_with_nothing_to_report_keeps_it` now expects both notices, and a bulk Delete
  of two sessions shows both paths; in `environment_delete_tests.rs`,
  `the_band_keeps_a_count_until_its_environment_moves_on` also keeps an earlier notice; the last path can be reached by
  keyboard; a notice added to a full band is in view and focus has not moved.
- Not built: moving the band into the notice center, one Dismiss per notice, or saving the band.

### PR 9: late failures reach the bell

- `delete_session` and `replace_session` (`crates/farhelm-helm/src/sessions.rs`) already send a late success notice
  through a one-shot channel to `retain_late_checkout_notice`. Send the error through the same channel.
- `retain_late_checkout_notice` recognizes the deadline by its 504 status, but a timely failure can be a 504 too.
  `await_host_reply` knows when its own wait expired. Let an internal form of it report that beside the response. Do not
  add a `HelmMarker`: that is a value the app decodes, and `StopAndSuspendReplyBound` belongs to Stop and suspend
  (R-F4FQM, R-8SEYK).
- `NoticeContent::LateDelete` (`crates/farhelm-proto/src/notices.rs`) gets one optional field, absent for a success. It
  holds the action (Delete or Replace), whether it failed or could not be confirmed, and the session's title as it was
  when the request began.
- An outcome is unconfirmed when the request was sent, or may have been, and no usable answer came: a connection lost
  after sending, `delete_environment_session`'s "cannot tell whether the session was deleted" for a lost answer, or
  `finish_replacement`'s "is unknown". Such a notice never says that the action failed (R-WBB7X, R-GMSJ7, R-T9JPD).
  `finish_replacement` makes this distinction today and then flattens it into one error; it has to reach the channel.
  The type `EnvironmentUnasked` does not decide this, since it covers both kinds. Not connected, a transport error of
  `NotSent`, and "busy" after the wait for a turn (`ENVIRONMENT_DELETE_TURN_WAIT`) are failures in which nothing was
  deleted (R-T9JPD). A connection lost after sending, an unusable reply and the passed
  `ENVIRONMENT_DELETE_REPLY_DEADLINE` are unconfirmed. `delete_environment_session` gives `NotSent` the same "cannot
  tell whether the session was deleted" text as a lost answer today: give it its own, saying that the request was not
  sent and nothing was deleted. It stays `EnvironmentUnasked`, so a timely answer keeps its header (R-GMSJ7).
- A late Delete whose answer is that the session no longer exists records nothing, since the session is gone. A Replace
  that fails because its source is gone is recorded like any other failure, except in an environment, where that counts
  as success (R-SQ92G, R-JA8WQ).
- The GUI title (`crates/gui/farhelm-gui/src/rail_notices.rs`) says, for example, "Delete failed on" or "Could not
  confirm Delete on", and the same for Replace, instead of "Session deleted on". The notice shows the session's title.
  Title and detail are host text (R-BN9KY).
- `HelmStore::record_late_delete` (`crates/farhelm-helm/src/notices.rs`) ignores a second notice for the same session.
  Give failed and unconfirmed notices a condition key of their own per session and action, and write them with
  `INSERT OR REPLACE`, as `raise_new_announcement_notice` does. A newer one is then a new row with a new ID, and closing
  a panel that showed the old one cannot mark it read (R-809DX, R-DEVQF, R-GFYXA, R-JHPB3). A later cleanup notice still
  gets its own row.
- Bound the saved text, but keep both session IDs and the closing instruction of a Replace failure, which stand at the
  end of its message (R-WBB7X). The 400 characters of `log_excerpt` are not enough by themselves.
- The timeout answers of Delete and of the environment session Delete say that a failure appears in the notices bell.
  Replace needs its own text instead of the generic one. Update the comments this makes false: on `HOST_REPLY_BOUND`,
  `within_host_reply_bound_saying`, `log_late_failure` and `environment_session_delete_carries_on`, and in
  `sessions/sandbox.rs` on `EnvironmentUnasked` and `ENVIRONMENT_DELETE_TURN_WAIT`.
- Add `"R-BBMQG"` to `implements_rules` in the manifests of `crates/farhelm-proto/src/gui_api` and
  `crates/gui/farhelm-gui/src/layers`, which own the notice's shape and its title.
- Binding rules: R-068V0, R-CP3RF, R-BBMQG, R-MGMZY, R-T383X, R-1CJK0, R-FYHV7 and R-5ET5A (changed), R-FN8KY, R-5T0NE,
  R-JEEEJ, R-1N89H, R-5ZTSZ, R-WBB7X, R-0GZCQ, R-BN9KY.
- Tests: failure versions of `a_late_delete_keeps_its_checkout_notice_in_the_feed` for both routes; a connection lost
  after the deadline is unconfirmed, not failed; a late "not found" for a Delete, a late whole-environment Delete
  failure and a timely failure, a timely 504 included, add nothing; a late Replace whose source is gone adds a notice;
  in an environment, a late "not connected", a request that was not sent and a "busy" after the wait for a turn are
  failures whose text leaves no doubt that nothing was deleted, and a lost answer is unconfirmed; marking the first
  failure's ID read leaves a newer failure unread; a success after a failure is recorded; two failures on one host can
  be told apart; a long Replace failure keeps its last instruction; a saved notice without the field still reads; the
  GUI titles. Add the failure tests to `enforced_by` of R-068V0.
- Uncertain: a failed environment session Delete may also show on the host with Retry. The bell then repeats it, which
  is acceptable.
- Not built: changing the session's stale line, or a notice for Stop, Restart or Rename.

PRs 1 to 4, 6, 7 and 9 change words users see, so the user-facing text review at the end of the plan covers them. Every
PR adds a `fixed` changelog fragment.

## PR stack

| # | Bookmark                | Findings                                                                                                                                   | Rough size | Rule files edited                                                                                                                                                                                                                                     |
| - | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-true-refusals`      | `trailing-sweep-roots-misses-host-ended`, `trailing-failed-run-delete-hides-undeletable-host`                                              | 45         | none                                                                                                                                                                                                                                                  |
| 2 | `02-stop-when-sure`     | `trailing-stop-guard-passes-failed-direct-launch`                                                                                          | 50         | none                                                                                                                                                                                                                                                  |
| 3 | `03-true-messages`      | `environment-delete-false-trash-failure`, `delete-notice-points-to-trash-when-nothing-moved`, `failed-delete-tells-upload-session-deleted` | 80         | none                                                                                                                                                                                                                                                  |
| 4 | `04-stopped-containers` | `stopped-container-reported-maybe-running`                                                                                                 | 40         | `CONTRACT/notifications-notices.md`, `CONTRACT/process-cleanup.md`, `crates/farhelm-supervisor/src/service/status/INTERNALS.md`, manifest of `crates/farhelm-supervisor/src/service/sweep`                                                            |
| 5 | `05-root-failed-starts` | `failed-terminal-restart-sweeps-without-root`                                                                                              | 60 to 120  | `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`                                                                                                                      |
| 6 | `06-end-hung-tabs`      | `trailing-hung-shell-tab-blocks-close-and-delete`                                                                                          | 100        | `CONTRACT/destructive-consent.md`, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, history files       |
| 7 | `07-delete-past-launch` | `delete-waits-for-agent-environment-launch`                                                                                                | 130        | `crates/SHARED/agent-relay.md`, `CONTRACT/agent-cli-environments.md`, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, manifest of `crates/farhelm-helm/src/approvals`, `spec-lore/crates/HISTORY.md`                                            |
| 8 | `08-keep-notices`       | `delete-notice-band-drops-left-behind-paths`                                                                                               | 100        | `CONTRACT/sessions-delete.md`, `spec-lore/HISTORY.md`                                                                                                                                                                                                 |
| 9 | `09-late-failures`      | `late-delete-replace-failure-only-logged`                                                                                                  | 160        | `crates/farhelm-helm/src/notices/CONTRACT.md`, `CONTRACT/sessions-delete.md`, `crates/farhelm-helm/src/environment/CONTRACT.md`, `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/sessions-lifecycle.md`, two manifests, `spec-lore/HISTORY.md` |

PR 1 comes before PR 6 because both change the same two checks.

## Dependencies

None.

`deletes-spare-what-you-use`, `failed-restart-keeps-conversation`, `menus-act-on-what-you-chose` and
`always-ask-before-hidden-loss` touch nearby code but not the same behavior. `bulk-actions-cover-what-you-see` expects
PR 9's late failures as planned here, for the Delete of one session only. `replies-match-session-changes` (late Stop
notices, and Replace when the original is already gone) can reuse PR 9's route.

Two queued plans edit the same rule sentences. Neither has to land first. Extend whatever text stands when this plan
runs, and never drop the other plan's effect:

- `direct-history-survives-restart`, PR 4, does for a failed create of a directly integrated agent what PR 5 does for a
  terminal agent, and changes the same part of R-KQHJK. Once both have landed, that part reads: "A host start that
  itself failed (R-FPGPW) gives no root when no host is left. A new host that still answers with a tag that reads as
  this session's, as an agent host that may be left or a terminal host that reported ready but could not be adopted may,
  is read first, and its running child is pinned over the connection the host is then ended over, for the rollback of a
  create or a Restart alike. One whose child cannot be read is ended all the same and leaves the cleanup unconfirmed
  (R-TMNM3), except a failed Restart's agent host, which is left running (R-BQ832). A terminal host that no longer
  answers so gives no root, and that rollback goes by the scope and the markers." That plan's sentences on a session
  kept because its cleanup was not confirmed follow, with the exception that a terminal Restart whose cleanup was not
  confirmed does not keep the child its rollback pinned (R-XJFA6).
- `tab-closes-ask-and-report`, PR 6, changes the same sentence of R-06A3M and the same Close message as PR 6 here. In
  the rule, keep the approved text below and let that plan's sentence about the refused close follow it. In the message,
  keep its words for an unreadable record. For a host that does not answer usefully, the advice here (deleting the
  session while its agent is running ends it) replaces the vaguer "may end it".

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/deletes-finish-or-say-why`: after claiming the plan, find its directory with
`cargo xtask records path plan/deletes-finish-or-say-why`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/deletes-finish-or-say-why/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-deletes-finish-or-say-why-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-0GZCQ: every failed operation shows a concrete error that names what to do; a late one names its session.
- R-1N89H, R-QV14R, R-5ZTSZ: a failed Delete may leave partial progress, and its failure stays visible.
- R-MSEN9, R-SBZ3E, R-7KJS4: one answer covers all tabs, later ones included, and a refusal changes nothing.
- R-FECXS: a tab whose close confirmed its host ended never makes Delete refuse.
- R-399SH, R-M429Y, R-2RM4X, R-WEFWM: the guard's fields, their mapping and Replace's checks do not change, and an
  agent's Delete stays within what its card showed.
- R-KW9AD: closing only an unreadable tab stays refused.
- R-EEMBV, R-M9NRD: another terminal's host, or an unreadable record, refuses every Delete.
- R-FYA95, R-MARCS, R-1THJK, R-DMQQK, R-QNMRT: hosts come from records and are ended over a checked connection or by the
  verified signal, never whatever now serves the socket.
- R-A2RY0, R-TMNM3, R-GPRZM: unconfirmed cleanup keeps the session and fails visibly.
- R-JGQCF, R-2ABHP, R-Y0HXW, R-CF6Z6, R-1PMHJ: Stop's guards need authoritative evidence; a missing runtime proves
  nothing by itself; a recorded exit does.
- R-VWAAM, R-SB991, R-QM9QE: without a scope, cleanup starts from the pinned child; a failed tab open keeps its own
  rule.
- R-FPGPW, R-3ZX8N, R-RZQAY: a new terminal host that cannot be used is ended, not left running.
- R-BQ832: a failed Restart's new agent host whose child cannot be read is still left running.
- R-XJFA6: two rare faults together may leave a process untracked, so a failed terminal Restart need not keep its root.
- R-P529B: an environment session's Delete keeps showing its progress and result as it does today.
- R-1P2ZG: a chat agent's Error whose failed run cannot be identified blocks the app's Delete, so no message may send
  the user there.
- R-JGQCF: a matched failed run whose host has gone takes the ended-agent check.
- R-K3WPG, R-W1MDY, R-PAD9D: Delete ends the whole session, and one with open tabs is always asked about.
- R-BY6RJ, R-J8B55, R-E9QT5: hosts from earlier releases are only ended, never changed, over the connection that
  verified them or by the signal.
- R-0NRH2, R-SH76K, R-CCZG5, R-B2QVC, R-G5ZC9, R-H0WDZ: how the container warning updates stays; Suspend follows only
  clean Stops, and a refused Stop is not one.
- R-ZTKTN, R-4K56R, R-Z74K5, R-H5JWD: the fence's last resort stays, and without a Delete or Replace the launch's own
  result is still the answer.
- R-R77B1, R-4S0RT, R-T4580: late seals come from the listing, and their failures show on the host.
- R-SQ92G, R-JA8WQ, R-MSM0D: in an environment, a source already gone counts as a successful Replace, and a failed one
  keeps and names the environment.
- R-PNXHJ, R-1AA63, R-SAMRN: a new notice scrolls into view, takes no focus, and has an ID that is not its position.
- R-J9MZ8, R-3K871, R-91YA1, R-GSDNM, R-BBQ36: the bell's exact-ID marks, saved read state and removal with the host
  stay.
- R-C0AHZ, R-KZ016, R-H47Y8, R-ZWW0Y, R-1C96D: only a definitive failure restores the previous run, and a profile goes
  only after a confirmed sweep.
- `crates/terminal-host/SPEC.md`: only version 1 messages, and no change to the host.
- R-78MJ0, R-AB8JM, R-WJ1HG: a confirmed stop is a success, removal is tried before the scope signal, and an unconfirmed
  stop is still reported.
- R-M2PHD, R-KVBZ1, R-VBMDN, R-M3446: the marker covers commit to queue under admission; real removal failures stay
  listed.
- R-0H21T, R-74JV4, R-JT6BN, R-02QYE: archiving never blocks Delete, and the notice names where the folder can be.
- R-A24HN, R-AR0S4, R-EDBS2, R-632BV: attachments go with the session, and a cancelled upload fails visibly and
  truthfully.
- R-3GFG3, R-91RPV: an agent's Delete never waits on a fence.
- R-J2N01, R-EDWSR, R-S6GA7, R-CWTPV: ending a wait never ends the work, which runs on a task the helm owns.
- R-VG710, R-56C4C, R-MBTTZ: the budgets stay, and `Timeout` means an unknown outcome.
- R-2K7GT, R-S3KVR, R-D3VHJ: the mark still denies waiting cards and refuses new requests until the Delete ends.
- R-N7GHQ, R-EMX7P, R-NX4XQ: other work never waits on session management; brief queueing on one host is accepted.
- R-Y8JWQ, R-GHG95, R-BHMV9: no message between helm and supervisor changes; if one has to, the protocol is bumped, and
  the bump is no reason against it.
- R-JEEEJ, R-6EA17, R-E0MQN, R-9DAVH: answers come within 20 seconds and the work carries on.
- R-R73TB, R-F4FQM, R-8SEYK: the deadline's own 504 is told apart from a host's, without reusing Stop and suspend's
  marker.
- R-3SVK0, R-5T0NE: an agent's Delete notices and late cleanup notices are still saved.
- R-WBB7X, R-5ET5A, R-GMSJ7, R-T9JPD: an unanswered Delete or Replace is unknown, never failed or done, and both
  sessions are named.
- R-3575J, R-19PR4, R-HH78C, R-AJ1SR, R-SQRNA, R-6T8VQ, R-V1F7P: whole-environment Deletes, Suspend, Resume and bulk
  rows keep their late behavior.
- R-FN8KY, R-DEVQF, R-JHPB3, R-GFYXA, R-809DX, R-K4XZ4, R-Q48J6: reading acts on exact IDs, a resolved notice is not
  reopened, and a newer failure is a new notice.
- R-W4PPP, R-A06TZ, R-KNSJK, R-R6TZG, R-S0XCJ: the scrolling band works by keyboard, and focus goes home after Dismiss.
- R-BN9KY, R-7KPFS, R-5MTN3: host text is untrusted and drawn as such, and the notice keeps one shared type.
- R-SMCM7, R-F64VS, R-4DGJ9: a confirmed decision changes only by an explicit answer, which history records, and its
  detailed rules follow.

### Must change

All of these are settled by an outcome's Decision and Completion criteria, or follow from it. Texts marked "Approved"
were approved by the maintainer on 2026-12-24 exactly as they stand here. No change below still needs an answer.

**R-1E79V**, `CONTRACT/notifications-notices.md`, PR 4. Follows from the outcome.

- Current title: "A failed Podman cleanup warns the session"
- Proposed title: "An unconfirmed container stop warns the session"
- Current summary: "When Podman cleanup fails during Stop, Restart or a tab close, the session's warning names the
  affected containers."
- Proposed summary: "When Podman cannot confirm that a container stopped during Stop, Restart or a tab close, the
  session's warning names the affected containers."
- Current detail: "The Podman cleanup that can fail on Stop, Restart and tab close is in R-WJ1HG (the process-cleanup
  part)."
- Proposed detail: "R-WJ1HG (the process-cleanup part) says when this happens. A container that stopped but could not be
  removed raises no warning (R-S3YVB)."

**R-S3YVB**, `CONTRACT/process-cleanup.md`, PR 4. Follows from the outcome. The rule has no detail text today.

- Current summary: "`--rm` containers are removed, other stopped containers are kept, including on Delete."
- Proposed summary: "`--rm` containers are removed (accepted gap in detail), other stopped containers are kept,
  including on Delete."
- `enforced_by` gains
  `test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::stop_checks_failed_state_and_finishes_auto_removal`.
- Proposed detail: "Accepted gap: when Podman stops a `--rm` container but fails to remove it, the stopped container
  stays, and Farhelm only logs the failure."

**R-RZNNN**, `crates/farhelm-supervisor/src/service/status/INTERNALS.md`, PR 4. Follows from the outcome.

- Current summary: "`podman_stop_failed` records failed Podman cleanup on Stop/Restart/tab close (never resolving on
  capture);"
- Proposed summary: "`podman_stop_failed` records that Podman could not confirm a container stopped, on Stop, Restart or
  tab close (never resolving on capture);"
- Current: "records a failed Podman cleanup on Stop, Restart or tab close"
- Proposed: "records that Podman could not confirm a container stopped (a removal that failed after a confirmed stop is
  only logged, R-S3YVB) on Stop, Restart or tab close"

**R-KQHJK**, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, PR 5. Follows from the outcome.

- Current summary: "Stop, Restart, Delete and the rollback of a create whose host started take their kill root"
- Proposed summary: "Stop, Restart, Delete and the rollback of a create or a Restart whose host started take their kill
  root"
- Current: "A host start that itself failed (R-FPGPW), a terminal host that reported ready but could not be adopted
  included, never pinned a child, so that rollback has no root and goes by the scope and the markers."
- Proposed: "A host start that itself failed (R-FPGPW) never pinned a child, so that rollback has no root and goes by
  the scope and the markers. The exception is a new terminal host that still answers with a tag that reads as this
  session's, as one that reported ready but could not be adopted may: the rollback of a create or a Restart pins its
  child over that connection before ending it there. If that child runs but cannot be read, the host is still ended and
  the cleanup counts as unconfirmed (R-TMNM3). A failed Restart's new agent host is read as above, and one whose child
  cannot be read is left running (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832)."
- Current: "A failed session it keeps because that sweep was not confirmed keeps the pinned child as the root of its
  later Stop, Restart or Delete while this supervisor runs."
- Proposed: "A failed session a create keeps because that sweep was not confirmed keeps the pinned child as the root of
  its later Stop, Restart or Delete while this supervisor runs. A terminal Restart whose cleanup was not confirmed does
  not keep the child its rollback pinned (R-XJFA6)."

**R-9A5TQ**, `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, PR 5. Follows from the outcome.

- Current summary: "record it if the process-tree sweep fails or, for terminals only, if uncertainty about the host or
  launcher prevents the sweep."
- Proposed summary: "record it if the process-tree sweep fails or, for a failed terminal start only, if the host or
  launcher could not be confirmed ended, even when a sweep from the pinned child succeeded."
- Current: "a launcher that could still start a host makes an empty scope inconclusive."
- Proposed: the same sentence, followed by "The sweep still runs when the new host's child was pinned, and the
  obligation stays."

**R-9BG71**, `CONTRACT/destructive-consent.md`, PR 6. Settled by the outcome, whose Completion criteria say "a confirmed
Delete ends the hung tab without a second question, and still refuses when the question didn't mention the tab, when the
agent runs again, or when Farhelm lost track of the process." Approved.

- Current: "A warning that explicitly covers all tabs still covers them."
- Proposed: "A warning that explicitly covers all tabs still covers them, including one whose terminal has stopped
  answering: Delete or Replace ends the process the supervisor connected to there, without asking again. Under such a
  warning, a request that requires the agent to have ended still refuses over a tab whose process the supervisor never
  connected to, such as one it could not reconnect to after its own restart, and over a tab that is no longer shown
  while its process may still run. An unconditional Delete follows R-JTD92."
- Current: "Foreign session tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded
  hosts (except the session's own main terminal when the request may stop the agent, as above), and open terminal tabs
  still refuse before teardown."
- Proposed: "Foreign session tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded
  hosts (except the session's own main terminal when the request may stop the agent, and a tab the warning covered whose
  process the supervisor connected to, both as above), and open terminal tabs the warning did not cover still refuse
  before teardown."
- Current summary: "(warnings, the unanswering main terminal and the Restart exception in detail)"
- Proposed summary: "(warnings, an unanswering main terminal or covered tab, and the Restart exception, in detail)"

**R-NNGTQ**, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, PR 6. Named by the outcome. Approved.

- Current: "Stop, Restart, prompt delivery and guarded Delete refuse, including when the host becomes unreadable between
  checking liveness and taking the kill root."
- Proposed: "Stop, Restart, prompt delivery and guarded Delete refuse, including when the host becomes unreadable
  between checking liveness and taking the kill root. Exception: a guarded Delete whose warning covered all tabs ends an
  unreadable tab host if its handle still holds the process adopted earlier, at both points (R-9BG71)."
- Current summary: "(no-tabs Delete exception in detail)"
- Proposed summary: "(exceptions for a no-tabs Delete and for a covered tab in detail)"
- The last sentence, "An unreadable tab, or an unreadable recorded host other than that adopted main terminal, still
  refuses", stays, since it is about a Delete that requires no open tabs.

**R-FECXS**, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 6. Named by the outcome. Approved.

- Current: "and as "cannot tell" when it cannot read its host"
- Proposed: "and as "cannot tell" when it cannot read its host, which refuses unless the warning covered all tabs and
  the runtime's handle still holds the process it adopted (R-9BG71)"
- Current summary: ""cannot tell" when unreadable or when it reads gone while the host it adopted may still run"
- Proposed summary: ""cannot tell" when unreadable (which refuses a guarded Delete unless its warning covered all tabs
  and the runtime's handle still holds the process it adopted) or when it reads gone while the host it adopted may still
  run"

**R-JTD92**, same file, PR 6. Named by the outcome. Approved.

- Current: "a guarded Delete refuses, since whether its program runs cannot be told"
- Proposed: "a guarded Delete refuses, since whether its program runs cannot be told (for an ended agent, also when its
  warning covered all tabs and the record is a tab's; a tab that a handle still holds follows R-FECXS)"

**R-1P2ZG**, same file, PR 6. Follows from the council decision, which leaves this case stuck. Approved.

- Current: "Retrying with the same evidence still cannot rule out a tab."
- Proposed: "Retrying with the same evidence still cannot rule out a tab. A Delete or Replace of a session whose agent
  has ended also keeps refusing, even when its warning covered the tabs, while a tab's host that the supervisor could
  not reconnect to after its restart does not answer. A Delete while the agent runs ends that host if its process is
  known."

**R-06A3M**, `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, PR 6. Follows from the outcome,
whose Assessment names it as one side of the conflict. Approved.

- Current: "A host there that may run and cannot be used, a tag naming anything else, or a record that cannot be read
  leaves the placeholder; the session's Delete ends it."
- Proposed: "A host there that may run and cannot be used, a tag naming anything else, or a record that cannot be read
  leaves the placeholder. The session's Delete settles it from its record
  (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: R-JTD92 for a host that does not answer usefully, R-EEMBV
  for another terminal's host, R-M9NRD for an unreadable record)."

**R-4TE2D**, `crates/SHARED/agent-relay.md`, PR 7. Named by the outcome. Approved.

- Current: "So the supervisor claims a per-asking-session fence (`Supervisor::agent_request_locks`) before it checks the
  credential, and `handle_delete_session` waits on the same key before tearing anything down."
- Proposed: "So the supervisor claims a per-asking-session fence (`Supervisor::agent_request_locks`) before it checks
  the credential, and `handle_delete_session` waits on the same key before tearing anything down. It does not wait out
  an environment launch: a user's Delete or a Replace ends the helm's wait for one, and the helm's answer releases the
  fence (R-XMMNT)."

**R-MZC01**, same file, PR 7. Named by the outcome. Approved.

- Current: "a create that completes while the asking credential is being invalidated would otherwise leave a session
  running that nobody was told about."
- Proposed: "a create that completes while the asking credential is being invalidated would otherwise leave a session
  running that nobody was told about. An environment launch is the exception when the asking session is deleted: it
  carries on, and its host and session appear in the lists like any other."

**R-XMMNT**, same file, PR 7. Named by the outcome. Approved.

- Current: "The fence is released when the mutation ends, not when the CLI's answer budget does: a budget expiring says
  nothing about whether the helm is still working, so the guard is held until the helm answers or the connection dies."
- Proposed: "The fence is released when the mutation ends, not when the CLI's answer budget does: a budget expiring says
  nothing about whether the helm is still working, so the guard is held until the helm answers or the connection dies.
  For an environment launch the helm answers with an unknown outcome as soon as a user's Delete or a Replace of the
  asking session needs the fence; the launch runs on its own task and carries on. An agent's Delete does not cause
  this."

**R-J2P84**, `CONTRACT/agent-cli-environments.md`, PR 7. Follows from the outcome.

- Current: "If either wait (the helm's or the command's) ends while the launch is still running, the command reports an
  unknown outcome"
- Proposed: "If either wait (the helm's or the command's) ends while the launch is still running, as the helm's does
  when the user deletes or replaces the asking session, the command reports an unknown outcome"

**R-GX2TV**, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, PR 7. Follows from the outcome.

- Current summary: "The helm bounds its wait for an approved environment launch's task to `ENVIRONMENT_LAUNCH_WAIT`
  (thirty minutes) after Allow, then answers `Timeout` saying the launch carries on; neither its expiry nor the relay's
  cancels the helm-owned task."
- Proposed summary: "The helm waits for an approved environment launch's task until `ENVIRONMENT_LAUNCH_WAIT` (thirty
  minutes) after Allow, or until a user's Delete or a Replace of the asking session needs its fence (R-XMMNT), then
  answers `Timeout` saying the launch carries on; no end of this wait, nor of the relay's, cancels the helm-owned task."
- Proposed, at the end of the detail: "A user's Delete or a Replace's removal of the asking session ends the wait early
  with the same `Timeout` kind. An agent's Delete does not." PR 7's wait tests join `enforced_by`.

**R-74JV4**, `CONTRACT/sessions-delete.md`, PR 8. Follows from the outcome ("Keep unread notices as a list in the
band"). Approved.

- Current: "Wherever Delete's result is shown, the notice is shown with it."
- Proposed: "Wherever Delete's result is shown, the notice is shown with it. In the app's window it stays until the user
  dismisses it or the window's session with its helm is reset; notices from several Deletes are shown together, and a
  new one scrolls into view without moving focus."
- Current summary: "naming the path and, where known, why, wherever Delete's result is shown."
- Proposed summary: "naming the path and, where known, why, wherever Delete's result is shown, and a later Delete's
  result never replaces it."

**R-068V0**, `crates/farhelm-helm/src/notices/CONTRACT.md`, PR 9. Named by the outcome. The title becomes "Late Delete
and Replace notices".

- Current summary: "Once the helm's reply deadline for a Delete or Replace has passed, a late cleanup notice is saved
  under the host and session and wakes the notices feed;"
- Proposed summary: "Once the helm's reply deadline for a Delete or Replace has passed, a late cleanup notice, or the
  reason the operation failed or could not be confirmed, is saved under the host and session and wakes the notices feed
  (a whole-environment Delete follows R-3575J);"
- Current: "if the helm's reply deadline expires, it saves any late cleanup notice under the host and the removed
  session's ID and wakes the notices feed after committing it. This includes Replace's source Delete. A timely client
  reply carries its own notice and adds nothing to this history;"
- Proposed: "if the helm's reply deadline expires, it saves any late cleanup notice, or the reason a late Delete or
  Replace failed or could not be confirmed, under the host and the session's ID and wakes the notices feed after
  committing it. This includes Replace's source Delete and the Delete of one session in an environment; a
  whole-environment Delete follows R-3575J. A failed or unconfirmed one names the session and is marked as such:
  unconfirmed when the request was sent, or may have been, and no usable answer came. It never hides a later cleanup
  notice. A newer one for the same session and action replaces it as a new row, so that marking the old one read cannot
  hide the new one (as in R-809DX). A late Delete's answer that the session no longer exists adds nothing; a Replace
  that fails because its source is gone is saved like any other failure. A timely client reply, a failure included,
  carries its own text and adds nothing to this history;"
- Current opening: "(a timed-out Delete's or Replace's checkout notice reaches the bell once the host reports)"
- Proposed opening: "(a timed-out Delete's or Replace's checkout notice, or the reason it failed or could not be
  confirmed, reaches the bell once the operation ends)"

**R-T383X**, same file, PR 9. Follows from the outcome.

- Current summary: "Marking a late Delete's notice read also resolves it."
- Proposed summary: "Marking a late Delete's notice read also resolves it, as it does for a late Delete or Replace that
  failed or could not be confirmed."
- Current: "A late Delete's notice has no later condition to resolve it, because the Delete it reports has already
  finished;"
- Proposed: "A late Delete or Replace notice has no later condition to resolve it, even when its outcome could not be
  confirmed: a cleanup notice that still arrives (R-5T0NE) is a notice of its own and resolves nothing;"

**R-CP3RF**, `CONTRACT/sessions-delete.md`, PR 9. Follows from the outcome. The title becomes "A timed-out Delete's
outcome reaches the bell". Approved.

- Current summary: "If Delete or Replace already answered with a timeout, the checkout notice appears in the rail's
  notices bell once the host reports the removal outcome."
- Proposed summary: "If Delete or Replace already answered with a timeout, its checkout notice, or the reason it failed
  or could not be confirmed, appears in the rail's notices bell once the operation ends (a whole-environment Delete
  follows `crates/farhelm-helm/src/environment/CONTRACT.md`, R-3575J)."
- Current: "A late Delete notice is the notice of a Delete whose result arrived after the client stopped waiting."
- Proposed: "A late Delete notice is the notice of a Delete or Replace that ended after the client stopped waiting, a
  failed or unconfirmed one included."
- R-FN8KY then covers the new notices without an edit.

**R-BBMQG**, same file, PR 9. Follows from the outcome.

- Current summary: "A late or agent-requested Delete notice in the bell names the host and shows the cleanup details
  (checkout left behind with path and reason, unconfirmed container stop)."
- Proposed summary: "A late or agent-requested Delete notice in the bell names the host and shows the cleanup details
  (checkout left behind with path and reason, unconfirmed container stop), or, for a late one, names the session and
  says that the Delete or Replace failed or could not be confirmed, and why."
- Current: "such a notice names the host and shows the Delete's cleanup details"
- Proposed: "such a notice names the host. If the Delete or Replace failed, it names the session, says so and gives the
  reason; if its outcome could not be confirmed, it says that instead and never calls it a failure. Otherwise it shows
  the Delete's cleanup details"

**R-MGMZY**, `crates/farhelm-helm/src/environment/CONTRACT.md`, PR 9. Follows from the outcome.

- Current summary: "Past the bound, late environment Delete outcomes show through the pushed session list and the seal
  record (list in detail)."
- Proposed summary: "Past the bound, late environment Delete outcomes show through the pushed session list and the seal
  record, and a session Delete that failed or could not be confirmed also in the notices bell (list in detail)."
- Current: "A late "nothing decided" or refusal leaves the session listed;"
- Proposed: "A late "nothing decided" or refusal leaves the session listed, with the reason in the notices bell
  (R-068V0);"
- Current: "A late Retry shows the same way."
- Proposed: the same sentence, followed by "If the session Delete itself runs the destruction and it fails, the reason
  is also in the bell (R-068V0). A destruction started later from the listing (R-R77B1) shows only on the host."

**R-1CJK0**, `CONTRACT/environments-sandbox-sessions.md`, PR 9. Follows from the outcome.

- Current summary: "the list later shows the outcome."
- Proposed summary: "the list later shows the outcome, and the notices bell the reason if it failed or could not be
  confirmed."
- Current: "leaves the session listed to delete again."
- Proposed: "leaves the session listed to delete again, with the reason in the notices bell (R-CP3RF)."

**R-FYHV7**, `CONTRACT/sessions-lifecycle.md`, PR 9. Follows from the outcome.

- Current summary: "a failure or partial result shows on the source row and at the top when reopened."
- Proposed summary: "a failure or partial result shows on the source row and at the top when reopened (past the reply
  deadline, the failure or cleanup notice of a Replace or of one session's Delete shows in the notices bell instead)."
- Proposed, at the end of the detail: "When the Delete of one session or a Replace ends after the helm's reply deadline,
  its failure or cleanup notice appears in the notices bell instead (R-CP3RF). The row keeps the message that the
  operation is still running until the session's next operation, a window reset, or the row goes. The Delete of a
  session in an environment leaves no such message on the row (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`,
  R-P529B)."

**R-5ET5A**, same file, PR 9. Follows from the outcome.

- Current summary: "if the following removal fails, the reply names both sessions and the user resolves it by hand"
- Proposed summary: "if the following removal fails, the reply (past the reply deadline, the notice in the notices bell)
  names both sessions and the user resolves it by hand"
- Current: "If the create succeeds and the removal that follows fails, the reply names both sessions."
- Proposed: the same sentence, followed by "Past the reply deadline, the notice in the notices bell names them instead
  (R-CP3RF)."

**Manifests.** PR 4 adds `"R-1E79V"` to `implements_rules` of `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`,
whose `podman.rs` decides when that warning is due. PR 7 adds `"crates/farhelm-helm/src/sessions"` to `participants` of
`crates/SHARED/agent-relay.md`, because its Delete and Replace now decide when a launch wait ends. PR 7 also adds
`"R-J2P84"` to `implements_rules` of `crates/farhelm-helm/src/approvals/CONTRACT.md`, whose mark now decides when a
launch wait ends. PR 9 adds `"R-BBMQG"` to those of `crates/farhelm-proto/src/gui_api/CONTRACT.md` and
`crates/gui/farhelm-gui/src/layers/CONTRACT.md`.

**History** (R-SMCM7, R-4DGJ9). PR 6 adds a dated entry to `spec-lore/HISTORY.md`, "Destructive consent": the maintainer
agreed with the council decision of 2026-12-23 that a confirmed Delete whose question covered the open tabs ends a tab
that stopped answering, without a second question, and still refuses in the three cases under "Goal". On 2026-12-24 the
maintainer chose to keep refusing over a hung tab that Farhelm could not reconnect to after a supervisor restart, also
for Replace, and approved the wording of the six rules PR 6 changes. An agent's Delete carries the same guard and
follows it. This is an exception to the confirmation of 2026-12-13 that open tabs and unreadable hosts refuse. The entry
names the council decision and the outcome. PR 6 also adds an entry to
`spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md` and
`spec-lore/crates/farhelm-supervisor/src/hosts/HISTORY.md`. PR 7 adds an entry to `spec-lore/crates/HISTORY.md`, "Agent
relay": on 2026-12-24 the maintainer approved the wording of R-4TE2D, R-MZC01 and R-XMMNT, under which a user's Delete
or a Replace no longer waits out an environment launch that the asking agent started. PRs 8 and 9 each add a line to
`spec-lore/HISTORY.md`, "Deleting sessions", for R-74JV4 and R-CP3RF, whose wording was approved on the same day.

### Concerns

- R-3BX7G (supervisor wire): no. No message or field between helm and supervisor changes. The helm sends an existing
  error sooner.
- R-6D400 (terminal and agent host wire): no. PR 5 pins over a connection whose tag was already read, with version 1
  requests.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes, PR 9. A saved notice gains an optional field, and failures get their own key. Rows
  without the field still read, and exports leave notices out (R-CC2S1). Contract:
  `crates/farhelm-helm/src/notices/CONTRACT.md`.
- R-QMPWJ (running sessions): yes, PR 6. An older release may have started the hung tab's host. It is ended with the
  verified signal to its process, so no request to the host changes. Contracts: `SHARED/running-sessions.md`,
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (R-BY6RJ, R-J8B55). PR 5: no. Its new host is always this build's.
- R-C5698 (installer and updater): no.
- Does an older or newer component see something different? No. The helm is embedded in the desktop app, so the two
  always ship together (R-D81RN, R-B9WN9).
- Does it change what survives a restart, or what a running session needs after an update? Only the saved notice above.
- Installer, updater, Mac bundle or release site? No.
- Command line that agents are taught, or what an agent sees? Yes, PR 7: an agent whose session is being deleted may see
  the existing unknown-outcome message sooner. No command changes. Contract: `crates/SHARED/agent-relay.md`.
- Outbound connection, credential flow, trust decision or destructive action? Yes. PR 6: a Delete ends a process it
  refused to end before, under consent already given (R-9BG71). PR 5 ends a process that a failed start left behind.
- Branch per harness or provider outside the allowed places? No. PR 2 uses the existing `runs_direct` distinction.

## Release note

No release note needed.
