# Session actions match the list they came from

When the session list changes while an action, a question or a slow reply is still open, Farhelm acts on what is true
now and says what it left out. It no longer opens a session that is being deleted, replaces one with settings you were
not asked about, or forgets what a slow Stop reported.

## Goal

- When the open session goes, Farhelm never opens another session that is being deleted: not one whose sandbox or
  container is being deleted (or waits for Retry), and not one whose Delete timed out in this window and may still be
  running. If only such sessions are left, none is opened. The user can still open one by clicking it.
- Every answer to Replace's YOLO question starts the settings the question showed, on the host it named, or starts
  nothing and says that the session changed. A permanent answer that is already out of date does not save the host
  setting. If it goes out of date while the setting is being saved, the session's message also says that the setting was
  saved.
- **New group…** leaves out sessions that the list proves gone, says so in the dialog, and turns Create off when none is
  left.
- The quick switcher, the Rename dialog and a row's waiting line call a session's own sandbox or container what the
  sidebar calls it, and the quick switcher finds the session by that name.
- Replace succeeds when the original session is already gone by the time Farhelm removes it, on every host.
- If a Stop finishes after its reply timed out and could not close a tab, the notices bell says so, naming the host, the
  session and the tab.
- However many sessions agents start, they never push the user's own recent setups out of the New session dialog.
- When a session is gone, its forwarded ports on the user's computer close, also when the Delete's answer was lost or
  came late.
- Text and session IDs from a host cannot break or disguise lines in Farhelm's log at the places the two findings name.

## Outcomes

- `automatic-pick-opens-session-being-deleted.md` (`fix spec+code`, PR 7): leave out sessions whose sandbox or container
  is being deleted, which the app already knows. Optionally also remember sessions whose Delete timed out until their
  row goes. The rule (R-6B2BH) states the behavior.
- `replace-yolo-answer-launches-changed-settings.md` (`fix spec+code`, PR 6): either apply the guarded answer's check of
  host and launch to all three answers, before the permanent one writes the host setting, or do that and also send the
  expected launch with Replace, so that the host refuses a mismatch. The rule (R-WCVME) states the behavior.
- `new-group-dead-end-when-session-gone.md` (`fix code`, PR 8): leave out sessions the current list proves gone, say so
  in the dialog, and switch Create off when none is left. The entry allows a smaller alternative: clear the marks only
  on success and name the missing session in the error.
- `environment-sessions-show-internal-resource-name.md` (`fix code`, PR 9): use the sidebar's label in all three places
  through one shared helper. In the switcher also search it, and decide whether the generated name stays searchable.
- `replace-says-deleted-source-still-exists.md` (`fix spec+code`, PR 2): treat not-found on the original's removal as
  success on every host, and add that exception to the rule (R-WBB7X).
- `late-refusal-log-keeps-line-breaks.md` (`fix code`, PR 1): pass the reply through the existing escaping helper before
  logging it.
- `late-stop-drops-unclosed-tab-notice.md` (`fix spec+code`, PR 3): either deliver the late notice to the notices bell
  as Delete does, or only write it to the log. The rule (R-068V0) states the behavior.
- `agent-creates-evict-recent-setups.md` (`fix spec+code`, PR 5): either keep the newest 100 recent setups by their own
  count and use the shared window only to recognize repeats, or say in the rule that agent sessions use up the window.
  The rule (R-6AHDZ) states the behavior.
- `session-ids-logged-unescaped.md` (`fix code`, PR 1): escape the ID with the existing helper at the seven places, or
  refuse IDs outside printable ASCII where they enter. Size gate: if the diff for this outcome goes over about 100 lines
  (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), it blocks and
  goes back to the maintainer.
- `tunnel-port-survives-lost-session-delete.md` (`fix code`, PR 4): close a session's tunnels when a late delete answer
  succeeds and when a complete refresh shows the session gone.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer (2026-12-24):

- A message is tied to what it is about and goes away with it.
- Every question and card shows the whole action and what it leads to, or says what it can't show. Where Farhelm no
  longer knows what was reported, it withdraws the request and says so.
- Whatever was dropped or refused is reported where you acted, or in the notifications if you have moved on. The only
  reason not to fix such a thing would be a rare case with small consequences against extreme complexity.
- Each untrue message gets the smallest correction that makes it true.
- Your last choice wins, and Farhelm never takes away what you typed or chose last.
- Fix the rare cases where Farhelm would act wrongly or leave you stuck; the tunnel port is one of them.

`session-ids-logged-unescaped.md` was recorded without asking, because R-RJVZX already requires the behavior.

By the planner, each with its reason:

- Automatic selection also skips timed-out Deletes, the optional part. The finding's own case is a Delete that outlasts
  20 seconds on an ordinary host, which the environment check alone does not cover.
- Replace takes the full shape. The app's list can lag behind the host, so a check in the app alone can still pass with
  settings the question did not show. The helm already reads the session live before it copies the launch, so the check
  there is one comparison.
- The approving answers send the expected launch. The guarded answer does not, because it sends its own selection and
  copies nothing from the live session.
- New group takes the main shape, not the smaller alternative. With the smaller one every retry would still fail until
  the user starts over.
- The name the helm sends for a sandbox or container (its alias, or else the generated resource name) stays searchable
  in the quick switcher, although it is no longer shown there. Someone may type the alias they gave it or paste the name
  from a provider's console, and it costs one more comparison. A match on it has no highlight.
- The late Stop notice goes to the bell, as the maintainer's decision says for a user who has moved on. A log line would
  not reach the user.
- Recent setups get their own count. The alternative keeps the behavior the maintainer decided against. The count is of
  the user's own launches, which the dialog groups into setups, so a user who launches one setup 100 times still pushes
  out the others, as today.
- PR 1 holds two small fixes in different files, because both apply the same escaping helper to log text from a host.
  The size gate still counts only the session-ID fix.
- Log text is escaped where it is logged. Refusing session IDs outside printable ASCII where they enter would drop a
  host's session list over one odd ID.
- Tunnels are checked against the session list by a small task beside the helm's other serving-loop watchers, not by the
  host connections. A configuration import holds the tunnel gate while it waits for each host's cache-write lock, so a
  refresh that waited for the gate while committing its list would deadlock with it.
- If a permanent answer has saved the host setting and nothing is replaced after that, the session says so, whether the
  app or the helm refused. Otherwise a user who reads that nothing was replaced can fairly think that nothing changed.
- That message shows only while the window lists the session or has it open. If the session was deleted meanwhile, or a
  filter hides it and it is not the open one, nothing else says that the setting was saved. The user has just picked
  "Start, and don't ask again on this host", so the missing message would only repeat that choice. This is an accepted
  gap: asked whether Farhelm may leave it unsaid, the maintainer chose "Leave it unsaid" (2026-12-25).
- On 2026-12-25 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-WCVME,
  R-QT4W7, R-Y0FQK.

## Implementation outline

Nothing here was built or run. Everything below comes from reading the code at the revision this plan was written on.

### PR 1: escape host text in the log

- `late-refusal-log-keeps-line-breaks.md`: `log_excerpt` in `crates/farhelm-helm/src/sessions.rs`, which
  `log_late_failure` logs, shortens a reply but does not escape it. In `log_late_failure`, pass the excerpt through
  `manager::peer_text`, which bounds and escapes. Leave `log_excerpt` itself alone: `sessions/sandbox.rs` logs it with
  Debug formatting, which already escapes.
- `session-ids-logged-unescaped.md`: use `manager::peer_text` for the session ID at the four places in
  `crates/farhelm-helm/src/uploads.rs` and the three in `crates/farhelm-helm/src/ntfy.rs` that log it raw. Only the log
  gets the escaped text; the original ID keeps driving the operation (R-GZX6D).
- `deletes-finish-or-say-why`, which has landed, keeps the end of a long Replace failure for the bell. That is a
  different bound from the log's, so leave it alone.
- Not built: a new escaping helper, or a refusal of IDs at the helm's ingress.
- Binding rules: R-RJVZX, R-GZX6D, R-BN9KY.
- Tests: a late refusal whose text contains a line break produces one log line; an ntfy observation (`Policy::observe`)
  of a session whose ID holds U+202E logs it escaped. Use the logging formatter the helm uses, since that is what lets
  these characters through today. The upload sites are the same call and need no test each.

### PR 2: Replace succeeds when the original is already gone

- `finish_replacement` (`crates/farhelm-helm/src/sessions.rs`) accepts the supervisor's `NotFound` for the original's
  removal only when the host is a session-owned environment. Drop that condition and keep the other two: the error is
  the supervisor's own reply, and its kind is `NotFound`. The branch then goes on as it does today: it forgets the row
  and closes the session's tunnels.
- Correct the docs of `do_replace_session` and `finish_replacement`, which say that every refusal leaves both sessions.
  The comment at the match says why the supervisor's `NotFound` may count as success there (R-R73TB): its Delete handler
  answers that way only when it holds no such session.
- PR 9 of `deletes-finish-or-say-why`, now on main, saves a late Replace that failed because its source is gone, with
  sandboxes and containers as the only exception, and tests that. After this PR only a source that was gone before the
  create is such a failure. Correct that comment, and make its test remove the source before the create if it does not
  already.
- Not built: anything for an original that is gone before the replacement is created. That Replace still fails, with
  nothing created.
- Binding rules: R-WBB7X, R-JA8WQ, R-5ET5A and R-068V0 (changed), R-SQ92G, R-FZD2N, R-2PHC8, R-MSM0D, R-R73TB, R-399SH,
  R-M429Y.
- Tests in `crates/farhelm-helm/src/sessions_tests.rs`: on an ordinary host, `NotFound` for the removal returns the
  replacement and forgets the original's row, for Replace and for Replace with; when that answer comes after the reply
  deadline, nothing is saved in the notices.
  `a_delete_failure_after_a_successful_create_reports_both_ids_and_leaves_both_rows` already covers another refusal
  (`Internal`).

### PR 3: a late Stop's notice reaches the bell

This PR builds on `deletes-finish-or-say-why`, PR 9, which is on main: `LateProblem`, `LateAction` and `LateOutcome` in
`crates/farhelm-proto/src/notices.rs`, `record_late_problem` in `crates/farhelm-helm/src/notices.rs`, and
`await_reply_or_expiry` in `crates/farhelm-helm/src/sessions.rs`.

- `stop_session` (`crates/farhelm-helm/src/sessions.rs`) runs its work in a helm-owned task and drops a late success
  with its notice. Send that notice through a one-shot channel as `delete_session` does. Record it only when the helm's
  own wait expired, which `await_reply_or_expiry` reports; a 504 status does not prove it.
- `NoticeContent::LateDelete` (`crates/farhelm-proto/src/notices.rs`) has an optional field with the action, the result
  and the session's title. Add Stop as an action, with a result that means "finished, with a notice". Old saved rows and
  old notices keep their meaning. The database's list of notice kinds does not change.
- Save it through `record_late_problem` in `crates/farhelm-helm/src/notices.rs`, under its own key per session and
  action. A newer Stop's notice then replaces an older one as a new row, and a Delete's notice for the same session
  stays separate.
- The title in `crates/gui/farhelm-gui/src/rail_notices.rs` says that a tab could not be closed on that host, for
  example "Stop left a tab open on <host>". The notice shows the session's title and the host's text, which is untrusted
  (R-BN9KY).
- The timeout answer of plain Stop says that the notices bell will name any tab that could not be closed. Correct the
  comments that say late content reaches only the log: on `HOST_REPLY_BOUND`, `within_host_reply_bound_saying` and
  `log_late_failure`. The doc of `LateDelete` in `crates/farhelm-proto/src/notices.rs` gains the late Stop.
- Bulk Stop uses the same route and gets the same notice. An agent's Stop still answers the agent, and Stop and suspend
  keeps its own reporting (R-8SEYK).
- Not built: a notice for a late Stop, Restart or Rename that failed. Today its reason reaches only the log, and no
  outcome covers that. The rule texts below neither promise such a notice nor accept its absence, and the queued reports
  `timed-out-action-line-never-settles.md` and `late-restart-launch-failure-only-logged.md` hold it.
- Binding rules: R-068V0, R-T383X, R-PHXYW, R-FYHV7 and R-R9KTJ (changed), R-JEEEJ, R-5ZTSZ, R-8SEYK, R-F4FQM, R-BN9KY.
- Tests: a Stop version of `a_late_delete_keeps_its_checkout_notice_in_the_feed`; a timely Stop with a notice and a late
  Stop without one add nothing; a second late Stop is unread after the first was read; a late Delete's notice survives a
  late Stop's for the same session; the GUI title.

### PR 4: tunnels close when their session is gone

- Add a watcher to `crates/farhelm-helm/src/tunnels.rs` and run it in the serving loop's `select!` in
  `crates/farhelm-helm/src/lib.rs`, beside `environment::auto_suspend::run`, which has the same shape. It subscribes to
  the fleet feed (`manager.events()`), makes one pass at the start and one after each change, and ends with the serving
  loop, before `tunnels.shutdown()`.
- One pass returns at once when no tunnel is open. Otherwise it takes `tunnels.mutation`, checks each session that has a
  tunnel, closes those that are gone with `close_session_locked`, and wakes the feed if it closed any, so the pill
  disappears.
- A session is gone only when all of this holds:
  - The host's current connection has delivered a complete list. Add a flag for that to the published host status in
    `crates/farhelm-helm/src/manager.rs`. Every new connection clears it. A refresh whose list was accepted sets it to
    whether that list was uncut; a failed or discarded refresh leaves it alone. Turning the flag on counts as an
    observable change in `publish_refresh`, so it wakes the feed even when nothing else changed. Neither existing sign
    is enough: a host without an installation identity publishes an empty list as soon as it connects, and
    `RefreshHealth::Ok` also covers a refresh that was discarded.
  - The published live list, if there is one, is not marked cut and does not hold the session.
  - For a host with an identity, one new query in `crates/farhelm-helm/src/store.rs` reads, in a single statement, that
    `cache_truncated` is off and that the session is not in `session_cache`. The single statement matters: a cut list is
    stored before the status is published, and a row that was cut must not read as deleted.
- The check runs under the gate because a tunnel is opened, and a session is forgotten, under the same gate.
- The late answer: `observe_expired_delete_notice` (`crates/farhelm-helm/src/sessions/sandbox.rs`) reacts only to a
  deletion that carries a notice. On every late `Deleted`, make it also call `forget_deleted_session` with the claim the
  request was made on, as a timely `Deleted` does. That closes the tunnels under the gate and clears the rest of the
  session's local state. The caller, `delete_session`, already holds an `Arc<AppState>`; pass it down. Make sure the
  feed is woken when a tunnel closed. An ordinary late Delete needs nothing, because its helm-owned task still runs
  `forget_deleted_session`.
- After the user adopts a new installation, its first complete list does not hold the old installation's sessions, so
  their tunnels close as well. They could not connect any more (`same_owner`).
- Correct the comments this makes false: on `observe_expired_delete_notice`, which says that its wait owns only the
  notice write, and the module docs of `tunnels.rs` on what the gate orders.
- Not built: closing tunnels from the host connection's own task (see the planner's choices), or a timer.
- Binding rules: R-05VEM, R-N6T5H and R-C5RDQ (changed), R-9HWHF, R-8K2DW, R-CP674, R-YC0FY, R-KT45S, R-PSNSB, R-DRTZS,
  R-Z0J91, R-3FF5Q, R-269TH.
- Tests in `crates/farhelm-helm/src/tunnels.rs`: the connection drops after Delete was sent, the host comes back with a
  complete list without the session, and the port closes and the active relay ends; a cut list, a failed refresh and a
  disconnect keep it, on a host with an identity and on one without; on a host without an identity, a reconnect whose
  first list is held back, fails or is discarded keeps it, and the next complete list closes it even if it equals the
  discarded one; a host that reports an identity for the first time keeps the port of a session its first list holds; a
  late `Deleted` with no notice closes it; a tunnel of a session created while an older refresh was out stays; stopping
  and restarting the agent keep it.

### PR 5: recent setups keep their own count

- `record_create_history_with_environment_if_current` (`crates/farhelm-helm/src/store.rs`) deletes every
  `launch_history` row whose session fell out of the 100-row `create_history_sessions` window. Replace that with a bound
  of its own, the newest `MAX_LAUNCH_HISTORY` rows per host installation in the order the window uses, the way
  `folder_history` is already bounded.
- `launch_history()` reads a fresh checkout's repository from the `create_history_sessions` row. So the window's
  eviction must also keep a row that a `launch_history` row still points to, or a checkout setup would come back as a
  plain folder (R-SDCQG, R-FB2G4). Bound `launch_history` first, then evict the window, and drop the orphan delete at
  the end.
- The cutoff that refuses a replayed old create stays where it is. The kept rows sort behind the window's newest 100, so
  neither the boundary query nor the cutoff query changes. When a create without a sequence number switches an
  installation to ordering by time, the kept rows are sorted again with all others; cover that switch with a test. The
  table holds at most 200 rows per installation.
- There is no schema change. Setups that were already pushed out do not come back.
- Correct the comments in `store.rs` that this makes false: the one at the evictions in
  `record_create_history_with_environment_if_current`, which calls recent setups projections of the admission window,
  and the one on `MAX_LAUNCH_HISTORY`, which says that one window supplies recency and frequency. Check the docs of
  `launch_history` and of the tests in that file for the same claim.
- Not built: anything about folders. The decision is about recent setups, and R-6AHDZ will say that the two differ.
- Binding rules: R-6AHDZ (changed), R-0S4WZ, R-5QZ93, R-V97RC, R-S3MJX, R-SDCQG, R-FB2G4, R-VBKH2, R-2BTA1, R-V8Z0H,
  R-A5HE0, R-ZM4W8.
- Tests in `crates/farhelm-helm/src/store.rs`: turn `raw_creates_evict_structured_projections_from_the_shared_window`
  into its opposite, named `other_creates_leave_recent_setups`, with command launches and agents' creates; the user's
  own 101st setup pushes out the oldest; a checkout setup keeps its repository after 100 later creates; a replay of a
  session whose window row was kept, and of one whose row was evicted, records nothing, also after a reopen
  (`evicted_create_replay_stays_rejected_after_reopen` is the model).

### PR 6: Replace's YOLO answers start what the question showed

This PR changes a rule about approvals and stays on its own.

- `ask` in `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs` checks host and launch for the guarded answer only.
  Make that check one function and run it before every answer. If it fails, nothing is sent and the row gets today's
  note, "This session changed while the dialog was open. Try Replace again."
- The permanent answer saves the host setting before it launches. The shared question already asks its owner whether it
  is still current, before that write and after it (`stop_asking_then_launch`), but `replace_owner`
  (`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`) always says yes. Give it the real check, passed in from
  `replace_yolo.rs` through `entry::ask_yolo_for_replace`, and a callback for a stale answer, since
  `stale_permanent_answer` only knows how to tell the launcher. If the setting was already saved, the note also says
  that the host now starts YOLO sessions without asking, as the launcher does (R-Y0FQK). The note is kept for the
  session, also while the window has no row for it, and shows if the row comes back. For the open session the header
  shows it, also while a filter hides the row (R-4J40Y). Cancel is not checked and leaves no note.
- The approving answers send the launch the question showed. `ReplaceSessionBody`
  (`crates/farhelm-proto/src/session_requests.rs`) and `ReplaceReq` (`crates/farhelm-helm/src/sessions.rs`) gain an
  optional `expected_launch`, as an agent's Restart has. `replace_session_inner` compares it with the launch it has just
  read live from the host, before it creates anything, and refuses a difference with `Conflict` and a sentence that says
  that the session's settings changed and nothing was replaced. The app shows that sentence as it shows any refusal and
  does nothing special with it.
- `Sent` in `crates/gui/farhelm-gui/src/session_list/replace.rs` is `Copy` and a launch is not, so carry the expected
  launch beside it. Carry there too whether a permanent answer has just saved the setting. If the Replace is refused or
  fails after that, at the helm or in the app itself (`menu::refuse_for_host_change` in `send_as`, or a session that is
  busy again), the session's message ends with the same sentence about the setting. A host timeout is no failure here,
  because the Replace goes on, so its message stays as it is. Correct the docs of `send_as` and `replace_owner` and "The
  answer" in the module docs of `replace_yolo.rs`, which describe the old behavior. The guarded request keeps its mark
  that its settings were copied from the source (R-2ET33). The batch precondition of a marked Replace stays in what
  every answer sends (R-M429Y).
- This is between the app and its own helm. The messages to a host do not change.
- Not built: the check for a plain Replace that no question preceded, since no question showed any settings; and a
  message about a saved setting while the window neither lists the session nor has it open (accepted gap, R-WCVME).
- Binding rules: R-WCVME, R-QT4W7 and R-Y0FQK (changed), R-4NHYT, R-2ET33, R-W3WBW, R-GYPW2, R-V6G9Y, R-CYFE7, R-M429Y,
  R-M29V6, R-GR8HA, R-1QBY8, R-QK6P5, R-NDFEJ, R-YA7TT, R-MSM0D.
- Tests: in `lifecycle_tests.rs`, each approving answer sends nothing and leaves the note when the launch changed and
  when the host changed, and the permanent one writes no setting; with the row gone, nothing is sent and no setting is
  written; a change between the setting's write and the launch leaves the longer note; a helm refusal after the setting
  was saved says both, and so does a permanent answer whose Replace is held back by a host change; if the row leaves the
  list while the setting is being saved, nothing is sent, and the longer note shows once the row is back; with the
  source open and hidden by a filter, the header shows the longer note; a permanent answer whose Replace answers with
  the host timeout keeps the plain timeout message; Cancel after a change leaves no note; a marked Replace still sends
  its batch precondition; an unchanged session sends its launch. In `sessions_tests.rs`, a differing live launch is
  refused with nothing created and the original kept, and an equal one goes through.
- Uncertain: that a launch which went through the helm's cache as JSON compares equal to the one read live. Pin it with
  a test for an agent launch and a command launch. If an unset and a default field differ, fix the comparison, not the
  stored launch.

### PR 7: automatic selection skips sessions being deleted

- `SessionList::settle` in `crates/gui/farhelm-gui/src/session_list.rs` hands `selection::settle` the listed sessions.
  Leave out of that list the ones that may not be chosen automatically, except the selected one. The functions in
  `selection.rs` then need no change: a listed session that is open stays open, also while it is being deleted.
  `kept_empty` in the same function must read the reduced list too: a launch in flight, nothing selected, and no session
  that may be chosen automatically. Otherwise a launch the user moved on from would open by itself while only sessions
  being deleted are listed (R-PZA4M). An ordinary Delete still in flight does not reduce the list, so the choice after
  it still follows.
- Two kinds of row are left out. The first is a row whose environment is being deleted or waits for Retry
  (`Environment::of(row, collections)` and its `deleting()`).
- The second is a session whose Delete the helm answered with its host timeout. Keep those keys in a per-window-session
  set beside `DeletedHere` in `crates/gui/farhelm-gui/src/session_list/delete.rs`, recorded the way
  `record_deleted_here` records. A timeout adds the key; any other answer to a later Delete removes it. Record both an
  ordinary Delete (`delete::start`) and an environment session's (`environment_delete::settle`).
- If a timed-out Delete fails later, the row stays and automatic selection keeps skipping it until another Delete gets
  an answer or the window's session with its helm is reset. That is harmless, since a click still opens it.
- Update the module docs in `selection.rs` that say something is always open while the list has rows, and those that say
  a launch is held back only over an empty list, with the comment at `kept_empty`.
- The docs that quote R-Y9ZAR as "never opens a session that is still being deleted" (`selection.rs`, `menu_tests.rs`,
  `bulk_tests.rs`) now say that automatic selection waits until every admitted Delete has settled and skips the sessions
  being deleted that R-6B2BH names. Check its other citations in the app for the same words. The comment on
  `an_idle_window_sends_the_helm_nothing` in `main_view_tests.rs`, that a listed session is always opened at startup,
  gets the same exception.
- Not built: a wait for the timed-out Delete, or a change to the visit history.
- Binding rules: R-6B2BH and R-Y9ZAR (changed), R-17JBZ, R-DEXZZ, R-P529B, R-FK99M, R-K4AJW, R-GBEB2, R-269TH, R-4S0RT,
  R-WPQ75, R-PZA4M.
- Tests: the open session and the last visited one are deleted together, the first answers and the second times out, and
  the listing without the first opens a third; the same with a session whose environment is being deleted and no Delete
  from this window; with only such sessions left nothing opens, and a click opens one; in that state a launch the user
  moved on from adds its row and opens nothing; a second Delete of the timed-out session that is refused makes it
  eligible again, and a late failure of the first does not; a window reset makes it eligible again; an open session
  whose environment is being deleted stays open.

### PR 8: New group without the sessions that are gone

- `Subject::NewGroup` in `crates/gui/farhelm-gui/src/session_list/rename.rs` keeps the list it was opened with. Compute
  the remaining sessions once when the dialog opens and again in `RenameEditor::pushed`, which already runs on every
  change in the store, leaving out those for which `session::listing_proves_gone` says yes. `command`, `unavailable` and
  the dialog's line read that result. A filtered or cut list does not count here, so a session missing only from such a
  list stays in. A session once proven gone stays left out while the dialog is open; a later failed, cut or filtered
  list does not bring it back.
- `command` sends only the rest. `unavailable` is true when none is left, which turns Create off.
- The dialog's body gets a line: "1 of the 3 sessions is no longer available and will be left out.", or, with none left,
  "None of these sessions is available any more. You can copy the name or cancel." The line goes into the dialog's
  existing body, which R-NNG26 has to allow.
- The helm's `create_group` still refuses the whole request over one missing session. A session that goes in the moment
  between the check and the request still gives today's error, and a later try leaves it out once the list shows it
  gone. While a filter is on or the list is cut, nothing is proven and the error stays until the filter is cleared. The
  outcome accepts that limit ("the current list proves gone").
- The marks are still cleared when the request starts, as R-EG5RF and its test say.
- The doc of `unavailable` in `rename.rs` says "New group creation validates its targets." It becomes: "New group is
  unavailable once every session it was opened for is proven gone (R-YF39B)."
- Not built: naming the missing session in the helm's error.
- Binding rules: R-YF39B and R-NNG26 (changed), R-EQEC0, R-EG5RF, R-269TH, R-83Z5B, R-GFF08, R-PTEYX, R-PC5WR.
- Tests in `groups_tests.rs`: one of three marked sessions goes while the dialog is open, the line shows and the request
  names two; all go and Create is off; a filtered or cut list leaves nothing out, and the helm's refusal shows; a
  session proven gone stays left out after a filtered, a cut and a failed list; a session replaced meanwhile is left
  out.

### PR 9: one name for a session's own sandbox

- Add one helper to `crates/gui/farhelm-gui/src/session_list/environment.rs` that returns the host's label for a session
  row: the environment's label (`Environment::label`, "dev sandbox") if it has one, otherwise the host name the helm
  sent. The label ignores the environment's own alias, as the sidebar's does, so an aliased sandbox now shows its recipe
  label in these three places instead of its alias.
- Use it in `quick_switcher.rs` (`result_row` draws it, `ranked` searches it), in `outcome.rs` (`wait_line`) and in
  `rename.rs` (`session_context`). `ranked` also still searches the host name the helm sent, which for an environment is
  its alias or, without one, its generated resource name. Without any name, `wait_line` says "this host" and
  `session_context` leaves out the host and its colon.
- Leave the sidebar's `meta_line` alone. It already uses `Environment::label`, and for other hosts it falls back to a
  shorter name than the helm's.
- The label is raw host text. Each caller keeps escaping it and builds its sentence as a host sentence (R-07RYQ,
  R-7KPFS, R-N9C6S).
- The label comes from the host registry the store holds, which R-Q7T27 and R-GKGJR have to say.
- Correct the comment on `ranked` and "Matching" in the module docs of `quick_switcher.rs`, which list what matching
  reads.
- The exact resource name stays where it identifies the resource (R-3YMM2): details, Delete and Suspend confirmations,
  diagnostics.
- Not built: any change to the name of the user's own machine. `local-host-named-two-ways.md` belongs to
  `launcher-environments-explain`.
- Binding rules: R-5Z8ZW, R-6HPXC, R-Q7T27 and R-GKGJR (changed), R-9V9W1, R-G5AX6, R-3YMM2, R-SD8RV, R-Y12FT, R-Z5PDW,
  R-KBCWJ, R-HT9A2, R-4WWSV, R-BN9KY.
- Tests: for a session in its own sandbox and one in its own container, the switcher's row, the waiting line and
  Rename's context line show the sidebar's label; typing "dev sandbox" finds the session, and so does the generated
  name, without marks and ranked with host and directory matches; a sandbox with an alias shows its recipe label and is
  found by the label and by the alias, the alias without marks; a session on an ordinary host reads as before.
  `an_environment_sessions_host_mark_names_its_provider` has the fixture.

PRs 3, 6, 8 and 9 change words users see, so the user-facing text review at the end of the plan covers them. Every PR
adds a `fixed` changelog fragment; PR 1's says that only Farhelm's log changed.

## PR stack

| # | Bookmark                 | Findings                                                             | Rough size | Rule files edited                                                                                                                                                                                                                  |
| - | ------------------------ | -------------------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-escaped-logs`        | `late-refusal-log-keeps-line-breaks`, `session-ids-logged-unescaped` | 45         | none                                                                                                                                                                                                                               |
| 2 | `02-replace-source-gone` | `replace-says-deleted-source-still-exists`                           | 40         | `crates/farhelm-helm/src/sessions/CONTRACT.md`, `crates/farhelm-helm/src/sessions/INTERNALS.md`, `CONTRACT/sessions-lifecycle.md`, `crates/farhelm-helm/src/notices/CONTRACT.md`                                                   |
| 3 | `03-late-stop-notice`    | `late-stop-drops-unclosed-tab-notice`                                | 100        | `crates/farhelm-helm/src/notices/CONTRACT.md`, `CONTRACT/sessions-lifecycle.md`, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, manifests of `crates/farhelm-helm/src/notices` and `crates/gui/farhelm-gui/src/layers` |
| 4 | `04-tunnels-close`       | `tunnel-port-survives-lost-session-delete`                           | 140        | `crates/farhelm-helm/src/sessions/CONTRACT.md`, `crates/farhelm-helm/src/sessions/INTERNALS.md`, `CONTRACT/open-url-and-tunnels.md`, manifests of `crates/farhelm-helm` and `crates/farhelm-helm/src/environment`                  |
| 5 | `05-recent-setups`       | `agent-creates-evict-recent-setups`                                  | 80         | `crates/farhelm-helm/src/launches/INTERNALS.md`                                                                                                                                                                                    |
| 6 | `06-replace-as-asked`    | `replace-yolo-answer-launches-changed-settings`                      | 150        | `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `crates/farhelm-helm/src/sessions/INTERNALS.md`, `CONTRACT/launch-agent-options.md`, `spec-lore/HISTORY.md`                                                                 |
| 7 | `07-automatic-pick`      | `automatic-pick-opens-session-being-deleted`                         | 90         | `CONTRACT/session-view.md`, `CONTRACT/session-list.md`                                                                                                                                                                             |
| 8 | `08-new-group`           | `new-group-dead-end-when-session-gone`                               | 90         | `CONTRACT/session-list.md`, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`                                                                                                                                                 |
| 9 | `09-sandbox-names`       | `environment-sessions-show-internal-resource-name`                   | 90         | `CONTRACT/desktop-chrome-and-ui.md`, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`                                                                                                                                        |

## Dependencies

None.

`deletes-finish-or-say-why` has landed. Its PR 9 built the notice field, the writer and the "own wait expired" signal
that PR 3 extends, and it changed the same rules (R-068V0, R-T383X, R-FYHV7). PR 2 also corrects one sentence, comment
and test that it left about a Replace whose source is gone, and a text it left in R-5ET5A.

Shared text and code, with no order needed. Start from the text then on main, add only this plan's change and keep the
other plan's words:

- `launch-answers-tell-the-truth`, PR 5, adds a sentence to R-WBB7X about the helm's marker for a failure reported after
  the replacement exists, and touches `finish_replacement`. An original that is already gone is no failure, so it gets
  no marker.
- `bulk-actions-cover-what-you-see` also edits the naming dialog in `rename.rs` (a "Not saved" line) and has a host-name
  helper for its own targets.
- `menus-act-on-what-you-chose` has landed. It changed what menu actions act on, not the dialogs changed here.
- `trust-stays-with-its-machine` has landed and marks the guarded request as copied from the source.
  `tab-closes-ask-and-report` adds to where a row's question can be shown, and a message when a Replace finds the
  session busy. Neither changes what an answer checks.
- `session-pane-cards-offer-help`, PR 6, rewords "the source leaves the listing" in R-WCVME, because a filter alone does
  not remove the open session (R-4J40Y). The check here reads the session's current entry, so both hold; keep that
  plan's words for this trigger. It also moves where a row's question shows.
- `always-ask-before-hidden-loss` has landed and added a question before Replace. PR 6 changes only what the answers to
  the later YOLO question check and send.
- `containers-leave-nothing-behind` closes the tunnels of a host whose leftovers it removes, through the existing
  whole-host close.
- `host-uninstall-is-complete` gives the provisioning service access to the tunnels and adds a clause of its own to
  R-C5RDQ's summary. PR 4 gives both forms of that text.
- `host-commands-do-not-wait` makes `do_stop_session` record a Stop before the answer, and bounds the browser opener in
  `tunnels.rs`. Neither touches the late notice or the watcher.
- `launcher-environments-explain`, PR 1, adds a sentence to R-Y0FQK's detail and one to R-W3WBW's, and a check to
  `Owner` in `yolo_question.rs`. PR 6 gives both forms of R-Y0FQK's text and keeps that check. Its PR 9 gives other
  hosts one shared name in the switcher, Rename and the waiting line. Whichever lands second makes one helper of the
  two: the environment's label if there is one, otherwise the shared name. Both plans also edit R-Q7T27 and R-GKGJR, and
  PR 9 gives both forms of those texts.
- `launcher-lists-stay-steady`, PR 4, also searches the shown folder and edits another sentence of R-6HPXC's detail. PR
  9 gives both forms of it.
- `status-follows-the-agent`, PR 9, changes when the open session is marked seen, in the same function as PR 7 here, and
  not which session opens.
- `rules-sessions-and-launching` states when a Replace refuses in words that hold before and after R-QT4W7's change.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/replies-match-session-changes`: after claiming the plan, find its directory with
`cargo xtask records path plan/replies-match-session-changes`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/replies-match-session-changes/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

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
`farhelm-plan-replies-match-session-changes-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-RJVZX, R-GZX6D: session IDs and peer text cannot inject or disguise log lines, and only the diagnostic copy changes.
- R-BN9KY: text from a host stays untrusted in notices, notes and logs.
- R-R73TB: the code says why the supervisor's not-found may count as success.
- R-KT45S: a host's answers affect only that host's sessions and tunnels.
- R-0GZCQ: what this plan refuses or leaves out says so.
- R-4NHYT: the app acts on an answer's status and markers, never on the helm's words.
- R-DRQ71: the expected launch stays one specific check, not a general protocol.
- R-S6GA7: work the helm accepted goes on when the client or the deadline goes.
- R-FHFW5, R-FZD2N, R-FG7RX, R-APG16, R-43TD4, R-1WES3, R-58387, R-JW1F1: what Replace does and copies, Replace with's
  identical contract and keys, Replace's veto and its own notice.
- R-399SH, R-M429Y, R-E517W, R-T6SEX, R-4B1FS, R-5939G, R-6DWQA: Replace's run guard and batch precondition survive
  every YOLO answer.
- R-SQ92G: in an environment, an original already gone counts as success and a sealed environment refuses the create.
- R-2PHC8, R-MSM0D: Replace's guards on the original stay as they are.
- R-JEEEJ: Stop and the others still answer within 20 seconds and carry on.
- R-5ZTSZ, R-1N89H: partial cleanup stays visible and is not rolled back.
- R-8SEYK, R-F4FQM: Stop and suspend keeps its own markers and its own bound.
- R-JGQCF, R-B6ZV0, R-94YRK, R-CBH9A, R-Y0HXW, R-B2QVC, R-WC0FH, R-EJ80N, R-E1ZBH: what Stop asks, guards, refuses and
  ends does not change.
- R-VZZNA, R-D3VHJ, R-86HKJ, R-TD4PH, R-B6P9Y: the relay's callers of the shared handlers, and how the helm records a
  mutation and forgets a deleted session.
- R-YNYEV, R-5HNEH: what `Sealed` and `NotFound` mean when a supervisor answers.
- R-FN8KY, R-CP3RF, R-3SVK0, R-BBMQG: Delete's notices keep their behavior beside Stop's.
- R-809DX, R-JHPB3, R-GFYXA, R-DEVQF: marks act on exact IDs, and a newer notice is a new row.
- R-GSDNM, R-91YA1, R-Q48J6, R-BBQ36, R-J9MZ8: a read notice is quiet and can be cleared, and removing a host removes
  its notices.
- R-MGMZY, R-5T0NE, R-R77B1, R-3575J, R-Z9MHP, R-T4580, R-KND66, R-H0WDZ: late environment Deletes and Stop and suspend
  keep their reporting, and a late seal belongs to the listing.
- R-PSNSB, R-8K2DW: a disconnect fails new connections and does not close the tunnel, with or without an installation
  identity.
- R-CP674, R-YC0FY, R-VDBMV, R-9HWHF, R-7TRZ7: which refresh counts, that a refused list proves nothing, that a host's
  status is read whole, and that polling raises an event only on a change.
- R-SGXW9, R-AJBAY, R-14Z7Z, R-056D0: the pill and its closes keep working, and no tunnel URL reaches the log.
- R-Z0J91, R-YMWAA, R-6VNWV: turning consent off still closes every tunnel.
- R-DRTZS: the tunnel gate comes before the cache-write locks, so nothing waits for the gate while it holds one.
- R-3FF5Q: closing a tunnel wakes the fleet feed.
- R-269TH, R-83Z5B, R-G9MQX, R-MYHGM: only a complete, unfiltered list proves a session gone, except that the selection
  may also act on R-269TH's evidence about the open session.
- R-0S4WZ, R-DA72H: only the user's own selections become recent setups, once their create succeeds.
- R-5QZ93: recent history is bounded and belongs to one installation.
- R-V97RC: later creates inside an environment record no history.
- R-S3MJX, R-SDCQG, R-FB2G4, R-BE3BQ, R-4G3AJ, R-MBK41: a recorded repository comes only from admission, a checkout
  setup never turns into a plain folder, and folder suggestions keep their own bound.
- R-VBKH2, R-2BTA1, R-V8Z0H, R-P31HZ: a repeated or late old create is still recognized and refused.
- R-A5HE0: setups for new environments keep their own bound.
- R-M29V6, R-GR8HA, R-W7PNN, R-2GRVD, R-2ET33: the guarded answer keeps its request, and a rename may still carry over.
- R-M97AP, R-48FS7, R-85PA5, R-R6TZG: the new notice in the bell uses the existing surface and style and reaches
  assistive technology.
- R-V4P1S, R-51X61, R-WNTDZ: a late result moves no focus and opens nothing, and focus stays put when Create turns off.
- R-V6G9Y, R-F8ZQN, R-KJ5VF: the question's answers, their order and their focus stay, and are the same in the row and
  the header.
- R-W3WBW, R-GYPW2: a permanent answer saves the setting first, and a failed save starts nothing.
- R-CYFE7, R-DT3YT, R-2TZ5M, R-MSEN9, R-G9KB0: an answer acts on what the question showed.
- R-1QBY8, R-NDFEJ, R-YA7TT: a YOLO launch needs explicit confirmation where the host asks for it.
- R-QK6P5, R-JRBR8: Replace copies the stored launch and its trust choice exactly.
- R-0X06T, R-CPW3S: Replace carries the group and the pin.
- R-4J40Y, R-3WZXD: the open session stays in the window's store while a filter hides its row.
- R-0762X, R-X9EF2: a Replace still waits for a change to its own host.
- R-9BG71, R-SBZ3E: the guard the user saw still holds when the original is removed.
- R-17JBZ, R-C6Q1P: the pane stays blank while sessions exist but none is open.
- R-DEXZZ, R-NJQ00: the user can still open a session that is being deleted.
- R-P529B, R-9DAVH, R-19PR4: an environment Delete's timeout stays routine.
- R-H800G, R-J76YW: the window keeps no copy of pushed state, and its memory ends at a reset.
- R-FK99M, R-K4AJW, R-GBEB2, R-M95F6, R-TBQ1Z: history, preferences and an empty list behave as before.
- R-4S0RT: sessions of an environment being deleted stay listed, with their actions off.
- R-WPQ75, R-H7K1G, R-T99SW, R-PZA4M: Replace and launches open a session only as they do today; a launch the user moved
  on from opens nothing, also while only sessions being deleted are listed.
- R-EQEC0, R-EG5RF, R-Q4DVY, R-87FAP, R-JB2D0, R-YRP81, R-7VQSH, R-KBJZH: one request creates the group, and marks clear
  and bulk failures show as they do today.
- R-GFF08, R-PTEYX, R-PC5WR: the helm still refuses bad group names, only displayed marks are targets, and an open
  naming dialog keeps the list's hold.
- R-HT9A2, R-SPGRC, R-W077Z: Rename keeps its layout, draft and proof of absence.
- R-Z5PDW, R-KBCWJ, R-SXMET, R-S1SXV, R-7W7CZ, R-VGB46: what the switcher searches and shows, and its order.
- R-4WWSV, R-SD8RV, R-Y12FT: what a wait shows, and what an alias does elsewhere.
- R-07RYQ, R-7KPFS, R-N9C6S: host text stays typed, escaped and in host sentences.
- R-9V9W1, R-G5AX6, R-3YMM2: the label for a session's own sandbox or container, and where the exact name stays.
- R-48XTJ: no provider branch in shared code.
- R-7NVTN: no start-up sweep; the watcher's first pass looks only at tunnels in memory.
- R-7J8AC, R-14F9Q, R-FZ8NX, R-5CAC5: stored data stays readable, with no destructive migration.

### Must change

**R-WBB7X**, `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 2. Follows from the outcome.

- Current summary: "If Delete fails after Replace creates, name both sessions by ID. A refused or unsent Delete leaves
  both. After a lost or unclear reply, say the replacement exists and the original must be checked before another Delete
  or retry. Never roll back creation or claim success."
- Proposed summary: "If Delete fails after Replace creates, name both sessions by ID. A refused or unsent Delete leaves
  both. After a lost or unclear reply, say the replacement exists and the original must be checked before another Delete
  or retry. Never roll back creation or claim success. A supervisor's answer that the original no longer exists is no
  failure: Replace succeeds."
- Current detail: "Beyond R-5ET5A (the reply names both sessions; whether the source is still there depends on how the
  removal failed): an explicit supervisor refusal, or a delete that never reached the wire, is definite: the source was
  not removed, and the reply names both ids and says both sessions still exist. A delete that reached the wire and then
  lost its answer (the connection dying after the frame was sent, or any other post-send ending the client cannot
  interpret) is not definite, since the supervisor may have completed it: the reply says the replacement exists and the
  source's fate is unknown and must be checked before deleting it again or retrying. Neither shape rolls the create back
  (killing an agent the caller just asked for) or claims success (hiding a session or an uncertainty the caller needs to
  see)."
- Proposed detail: "Beyond R-5ET5A (the reply names both sessions; whether the source is still there depends on how the
  removal failed): an explicit supervisor refusal other than not-found, or a delete that never reached the wire, is
  definite: the source was not removed, and the reply names both ids and says both sessions still exist. A delete that
  reached the wire and then lost its answer (the connection dying after the frame was sent, or any other post-send
  ending the client cannot interpret) is not definite, since the supervisor may have completed it: the reply says the
  replacement exists and the source's fate is unknown and must be checked before deleting it again or retrying. Neither
  shape rolls the create back (killing an agent the caller just asked for) or claims success (hiding a session or an
  uncertainty the caller needs to see). The supervisor's own not-found answer means that the source went by another
  route, on any kind of host. Nothing is left to remove, so Replace succeeds and forgets the source."
- The new test joins `enforced_by`.

**R-JA8WQ**, `crates/farhelm-helm/src/sessions/INTERNALS.md`, PR 2. Follows from the outcome.

- Current summary: "In a session-owned environment, Replace accepts the supervisor's `NotFound` on source removal and
  reports `Sealed` on create as “being deleted”."
- Proposed summary: "Replace accepts the supervisor's `NotFound` on source removal (on every host, R-WBB7X) and, in a
  session-owned environment, reports `Sealed` on create as “being deleted”."
- The detail stays.

**R-5ET5A**, `CONTRACT/sessions-lifecycle.md`, PR 2. Follows from the outcome. "Current" is what
`deletes-finish-or-say-why` left on main.

- Current summary: "Replace creates before it deletes, so a failed create leaves the source untouched; if the following
  removal fails, the reply (past the reply deadline, the notice in the notices bell) names both sessions and the user
  resolves it by hand (accepted gap in detail)."
- Proposed summary: "Replace creates before it deletes, so a failed create leaves the source untouched; if the following
  removal fails, the reply (past the reply deadline, the notice in the notices bell) names both sessions and the user
  resolves it by hand (accepted gap in detail). A source already gone by then counts as removed."
- Current detail, first paragraph: "Replace, plain or with an override, runs the create before the delete. If the create
  succeeds and the removal that follows fails, the reply names both sessions. Past the reply deadline, the notice in the
  notices bell names them instead (R-CP3RF)."
- Proposed detail, first paragraph: "Replace, plain or with an override, runs the create before the delete. If the
  create succeeds and the removal that follows fails, the reply names both sessions. Past the reply deadline, the notice
  in the notices bell names them instead (R-CP3RF). If the host answers that the source no longer exists, there is
  nothing left to remove and Replace succeeds, on every kind of host."
- The second paragraph of the detail ("Accepted gap: whether the source is still there after a failed removal …") stays.
  The new test joins `enforced_by`.

**R-068V0**, `crates/farhelm-helm/src/notices/CONTRACT.md`, PR 2 for one sentence of the detail and PR 3 for the rest.
Named by the outcome. "Current" is what `deletes-finish-or-say-why` left on main. The title becomes "Late Delete,
Replace and Stop notices".

- Current summary: "Once the helm's reply deadline for a Delete or Replace has passed, a late cleanup notice, or the
  reason the operation failed or could not be confirmed, is saved under the host and session and wakes the notices feed
  (a whole-environment Delete follows R-3575J); a timely client reply adds nothing to the notice history (an agent
  Delete's notice is still saved even when its reply is timely: R-3SVK0)."
- Proposed summary: "Once the helm's reply deadline for a Delete or Replace has passed, a late cleanup notice, or the
  reason the operation failed or could not be confirmed, is saved under the host and session and wakes the notices feed
  (a whole-environment Delete follows R-3575J). So is the notice of a late plain Stop from the app about tabs it could
  not close. A timely client reply adds nothing to the notice history (an agent Delete's notice is still saved even when
  its reply is timely: R-3SVK0)."
- Current detail: "Beyond R-CP3RF (a timed-out Delete's or Replace's checkout notice, or the reason it failed or could
  not be confirmed, reaches the bell once the operation ends): if the helm's reply deadline expires, it saves any late
  cleanup notice, or the reason a late Delete or Replace failed or could not be confirmed, under the host and the
  session's ID and wakes the notices feed after committing it. This includes Replace's source Delete and the Delete of
  one session in an environment; a whole-environment Delete follows R-3575J. A failed or unconfirmed one names the
  session and is marked as such: unconfirmed when the request was sent, or may have been, and no usable answer came. It
  never hides a later cleanup notice. A newer one for the same session and action replaces it as a new row, so that
  marking the old one read cannot hide the new one (as in R-809DX). A late Delete's answer that the session no longer
  exists adds nothing; a Replace that fails because its source is gone is saved like any other failure. A timely client
  reply, a failure included, carries its own text and adds nothing to this history; an agent Delete saves its Delete
  notice there even when its reply is timely (R-3SVK0)."
- PR 2 changes one sentence of the detail. Current: "a Replace that fails because its source is gone is saved like any
  other failure." Proposed: "a Replace that fails because its source was already gone before the replacement was created
  is saved like any other failure (one gone by the time it is removed is no failure: R-WBB7X)."
- Proposed detail after both PRs: "Beyond R-CP3RF (a timed-out Delete's or Replace's checkout notice, or the reason it
  failed or could not be confirmed, reaches the bell once the operation ends): if the helm's reply deadline expires, it
  saves any late cleanup notice, or the reason a late Delete or Replace failed or could not be confirmed, under the host
  and the session's ID and wakes the notices feed after committing it. This includes Replace's source Delete and the
  Delete of one session in an environment; a whole-environment Delete follows R-3575J. A failed or unconfirmed one names
  the session and is marked as such: unconfirmed when the request was sent, or may have been, and no usable answer came.
  It never hides a later cleanup notice. A newer one for the same session and action replaces it as a new row, so that
  marking the old one read cannot hide the new one (as in R-809DX). A late Delete's answer that the session no longer
  exists adds nothing; a Replace that fails because its source was already gone before the replacement was created is
  saved like any other failure (one gone by the time it is removed is no failure: R-WBB7X). A timely client reply, a
  failure included, carries its own text and adds nothing to this history; an agent Delete saves its Delete notice there
  even when its reply is timely (R-3SVK0)." A new paragraph follows: "A late plain Stop from the app, a bulk Stop's
  included, saves its notice of tabs it could not close the same way (R-PHXYW), with Stop as its action, so it never
  replaces or hides a Delete's or Replace's notice for the same session. A late Stop that closed every tab adds nothing.
  Stop and suspend (R-KND66) and an agent's Stop add nothing here."
- The Stop test joins `enforced_by`.

**R-T383X**, same file, PR 3. Follows from the outcome. The heading becomes "Read resolves a late operation's notice".
"Current" is what `deletes-finish-or-say-why` left on main.

- Current summary: "Marking a late Delete's notice read also resolves it, as it does for a late Delete or Replace that
  failed or could not be confirmed."
- Proposed summary: "Marking a late Delete's notice read also resolves it, as it does for a late Delete or Replace that
  failed or could not be confirmed, and for a late plain Stop's notice."
- Current detail: "A late Delete or Replace notice has no later condition to resolve it, even when its outcome could not
  be confirmed: a cleanup notice that still arrives (R-5T0NE) is a notice of its own and resolves nothing; the read mark
  is what resolves it."
- Proposed detail: "A late Delete or Replace notice has no later condition to resolve it, even when its outcome could
  not be confirmed: a cleanup notice that still arrives (R-5T0NE) is a notice of its own and resolves nothing; the read
  mark is what resolves it. The same holds for a late plain Stop's notice, since the helm does not follow the tabs it
  names."

**R-PHXYW**, `CONTRACT/sessions-lifecycle.md`, PR 3. Follows from the outcome.

- Current summary: "A tab that cannot be closed does not stop Stop from closing the others; the reply names the failed
  tabs and the client shows that notice."
- Proposed summary: "A tab that cannot be closed does not stop Stop from closing the others; the reply names the failed
  tabs and the client shows that notice, or, if a plain Stop in the app had already timed out, the rail's notices bell
  does."
- Current detail: empty.
- Proposed detail: "The notice in the bell appears once the Stop ends, and names the host and the session as well as the
  tabs. Reading it marks it resolved, so that it can be cleared from the history. This covers the app's plain Stop, for
  one session or several. An agent's Stop answers the agent. Stop and suspend follows R-KND66 instead and puts no such
  notice in the bell."
- The Stop test joins `enforced_by`.

**R-FYHV7**, same file, PR 3. Follows from the outcome. "Current" is what `deletes-finish-or-say-why` left on main.

- Current summary: "Lifecycle actions and their results survive switching sessions; a failure or partial result shows on
  the source row and at the top when reopened (past the reply deadline, the failure or cleanup notice of a Replace or of
  one session's Delete shows in the notices bell instead)."
- Proposed summary: "Lifecycle actions and their results survive switching sessions; a failure or partial result shows
  on the source row and at the top when reopened (past the reply deadline, the failure or cleanup notice of a Replace or
  of one session's Delete, and a plain Stop's notice of tabs it could not close, show in the notices bell instead)."
- Current detail: "Switching to another session does not cancel or lose a lifecycle action or its result. When the
  Delete of one session or a Replace ends after the helm's reply deadline, its failure or cleanup notice appears in the
  notices bell instead (R-CP3RF). The row keeps the message that the operation is still running until the session's next
  operation, a window reset, or the row goes. The Delete of a session in an environment leaves no such message on the
  row (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-P529B)."
- Proposed detail: "Switching to another session does not cancel or lose a lifecycle action or its result. When the
  Delete of one session or a Replace ends after the helm's reply deadline, its failure or cleanup notice appears in the
  notices bell instead (R-CP3RF), and so does the notice of a plain Stop that could not close every tab (R-PHXYW). The
  row keeps the message that the operation is still running until the session's next operation, a window reset, or the
  row goes. The Delete of a session in an environment leaves no such message on the row
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-P529B)."

**R-R9KTJ**, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 3. Follows from the outcome. The summary
stays.

- Current detail: "Beyond R-PHXYW (a tab that cannot be closed does not stop the others, and the reply names it): Stop
  includes dead-but-unreaped tabs, attempts the other tabs after one tab's close fails, and returns the unresolved
  cleanup in `SessionStopped.notice`. The GUI shows that notice through its ordinary per-session action result."
- Proposed detail: "Beyond R-PHXYW (a tab that cannot be closed does not stop the others, and the reply names it): Stop
  includes dead-but-unreaped tabs, attempts the other tabs after one tab's close fails, and returns the unresolved
  cleanup in `SessionStopped.notice`. The GUI shows that notice through its ordinary per-session action result, or, for
  a plain Stop in the app whose reply had already timed out, in the notices bell (R-PHXYW)."

**R-05VEM**, `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 4. Follows from the outcome.

- Current summary: "Successful session deletion or replacement closes its tunnel listeners and relays (failed deletion
  keeps them); shutdown closes them before host connections."
- Proposed summary: "Successful session deletion or replacement closes its tunnel listeners and relays (failed deletion
  keeps them), also when the answer comes late or only a complete session list from the host shows the session gone.
  Shutdown closes them before host connections."
- Current detail: "Closing covers the old session's listeners and admitted relays. Weak application references keep an
  idle listener from retaining the helm."
- Proposed detail: "Closing covers the old session's listeners and admitted relays. Weak application references keep an
  idle listener from retaining the helm. A lost Delete answer closes nothing by itself. The tunnels close once a
  complete list from the host no longer holds the session, whoever deleted it. A list cut at its cap, a failed or
  discarded refresh, a disconnected host, and a host that has reconnected but not yet delivered a complete list prove
  nothing and keep them. After the user adopts a new installation, its first complete list closes the old installation's
  tunnels the same way."
- The new tests join `enforced_by`.

**R-C5RDQ**, `CONTRACT/open-url-and-tunnels.md`, PR 4. Follows from the outcome. The detail stays empty.

- Current summary: "A tunnel lives only in helm memory until the session is deleted, Farhelm quits or the user closes
  it; agent stop and restart keep it, and reopening the same session and target reuses it."
- Proposed summary: "A tunnel lives only in helm memory until the session is deleted, its host's complete session list
  no longer holds it, Farhelm quits or the user closes it; agent stop and restart keep it, and reopening the same
  session and target reuses it."
- If `host-uninstall-is-complete` landed first, the proposed summary is: "A tunnel lives only in helm memory until the
  session is deleted, its host's complete session list no longer holds it, its host is removed or uninstalled, Farhelm
  quits or the user closes it; agent stop and restart keep it, and reopening the same session and target reuses it."
- The lost-answer test joins `enforced_by`.

**R-N6T5H**, `crates/farhelm-helm/src/sessions/INTERNALS.md`, PR 4. Follows from the outcome. The summary stays.

- Current detail: "Deletion cleanup here means successful deletion's. The native opener may block in the OS."
- Proposed detail: "Deletion cleanup here means that of a successful deletion, and of a session that a late answer or
  its host's complete list shows gone (R-05VEM), which is checked again under the gate. Nothing waits for the gate while
  it holds a host's cache-write lock, as a refresh does while it commits its list: a configuration import holds the gate
  while it waits for those locks (R-DRTZS). The native opener may block in the OS."

**R-6AHDZ**, `crates/farhelm-helm/src/launches/INTERNALS.md`, PR 5. Named by the outcome. The title becomes "The create
window and the recent launches".

- Current summary: "Composer history is one 100-record unique-create window per host installation; each accepted session
  ID enters it once, agent or command launch, and suggestions are projections of the surviving rows."
- Proposed summary: "Per host installation, composer history keeps the user's newest 100 own agent launches, which the
  recent setups are grouped from (R-SDCQG), and one window of the newest 100 creates, agent or command launch, which
  each accepted session ID enters once and which recognizes repeats; a kept launch's row in it stays past those 100."
- Current detail: "The window is per host installation and holds 100 records. Agent-launch suggestions are projections
  of the surviving admission rows, so 100 later command launches evict an earlier agent-launch setup and remove its
  frequency weight."
- Proposed detail: "Only the user's own agent launches count toward recent setups (R-0S4WZ), and on one installation
  only newer ones of those push an older one out and remove its frequency weight. Command launches and sessions that
  agents start use up the window and never such a launch. A launch's admission row stays as long as the launch does,
  because it holds a fresh checkout's repository (R-S3MJX). Such a row does not move the point before which a repeated
  create is refused. Recent folders have a bound of their own, which every create that records a folder counts against.
  Setups for new environments are bounded separately (R-A5HE0)."
- `enforced_by` names the renamed test.

**R-WCVME**, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 6. Named by the outcome. It decides what consent
to a YOLO launch covers (security-critical, approvals). The decision "Fix all" settles the behavior and "Leave it
unsaid" the accepted gap. The maintainer approved the wording on 2026-12-25. Stricter than today.

- Current summary: "If, before the YOLO answer, the source leaves the listing, moves to another host or its saved launch
  changes, the desktop sends no guarded Replace and records the note asking the user to choose Replace again."
- Proposed summary: "If, before a one-time, permanent or guarded answer to Replace's YOLO question, the source leaves
  the listing, moves to another host or its saved launch changes, the desktop sends no Replace and records the note
  asking the user to choose Replace again; a permanent answer checks this before it saves the host setting (accepted gap
  for a source that is no longer listed in detail)."
- Current detail: empty.
- Proposed detail: "A permanent answer checks again after the host has saved the setting. Because the listing can lag
  behind the host, the one-time and the permanent answer also send the launch that the question showed, and the helm
  refuses the Replace, with nothing created, if the session's launch on the host differs
  (`crates/farhelm-helm/src/sessions/INTERNALS.md`, R-QT4W7). If a permanent answer saved the setting and the Replace is
  then refused or fails, in this check, in the app (such as for a host change in flight) or at the helm, the session's
  message also says that the host now starts YOLO sessions without asking. A Replace whose reply timed out goes on: its
  message stays as it is, and a later failure in the notices bell does not mention the setting. Accepted gap: while the
  window neither lists the session nor has it open, that message is not shown, and only the host's settings show the
  saved change."
- The new tests join `enforced_by`.

**R-QT4W7**, `crates/farhelm-helm/src/sessions/INTERNALS.md`, PR 6. The outcome's decision "Fix all" and its full shape
settle it; it is the helm's half of R-WCVME. The maintainer approved the wording on 2026-12-25. Stricter than today.

- Current summary: "Replace reads the source live, copies its launch via `mode_from_source` and uses one
  `(claim, client)` for create and delete. For a direct Error whose agent is not shown ended, the live read must confirm
  the displayed failed run before creation, including on a YOLO answer. The same guard goes to the source Delete."
- Proposed summary: "Replace reads the source live, copies its launch via `mode_from_source` and uses one
  `(claim, client)` for create and delete. For a direct Error whose agent is not shown ended, the live read must confirm
  the displayed failed run before creation, including on a YOLO answer. The same guard goes to the source Delete. If the
  request names the launch that a YOLO question showed, the live read must match it before creation."
- Proposed addition to the detail, as a new paragraph before "The run can still change during creation.", with the rest
  of the detail unchanged: "The answers to Replace's YOLO question that approve the copied launch send that launch as
  `expected_launch` (R-WCVME). If the live source's launch differs, the helm refuses with `Conflict` and creates
  nothing. A request without it, such as a Replace that no question preceded, copies whatever the live read finds."
- The new test joins `enforced_by`.

**R-Y0FQK**, `CONTRACT/launch-agent-options.md`, PR 6. The outcome's decision "Fix all" settles it, and the maintainer's
"Leave it unsaid" the last sentence of the detail; it is the product rule behind R-WCVME. The maintainer approved the
wording on 2026-12-25. Stricter than today.

- Current summary: "If the launch changed before a YOLO answer could start it, nothing starts and the launcher says why
  (wording depends on whether the setting was saved)."
- Proposed summary: "If the launch changed before a YOLO answer could start it, nothing starts and the launcher, or for
  plain Replace the session, says why (wording depends on whether the setting was saved; a source that is no longer
  listed in detail)."
- Current detail: "Before the host setting is written, the launcher writes nothing and gives the reason the launch
  cannot go ahead. Once the host has saved the setting, it says that the host now starts YOLO sessions without asking,
  beside any newer question or refusal, until the next edit or launch."
- Proposed detail: "Before the host setting is written, the launcher writes nothing and gives the reason the launch
  cannot go ahead. Once the host has saved the setting, it says that the host now starts YOLO sessions without asking,
  beside any newer question or refusal, until the next edit or launch. An answer to plain Replace's question that starts
  a session covers only the launch and host that the question showed, and the reason appears on the session while
  Farhelm still shows it (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-WCVME). Accepted gap: while the
  window neither lists the session nor has it open, no message says that the setting was saved (R-WCVME)."
- If `launcher-environments-explain` landed first, the proposed detail is: "Before the host setting is written, the
  launcher writes nothing and gives the reason the launch cannot go ahead. Once the host has saved the setting, it says
  that the host now starts YOLO sessions without asking, beside any newer question or refusal, until the next edit or
  launch. If saving the setting failed after an edit took the question away, the launcher gives that reason in the same
  place and for as long. An answer to plain Replace's question that starts a session covers only the launch and host
  that the question showed, and the reason appears on the session while Farhelm still shows it
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-WCVME). Accepted gap: while the window neither lists the
  session nor has it open, no message says that the setting was saved (R-WCVME)."
- The new tests join `enforced_by`.

**R-6B2BH**, `CONTRACT/session-view.md`, PR 7. Named by the outcome.

- Current summary: "Automatic selection picks the first listed session in the shared visit history (excluding one just
  removed), else the newest-created listed session (details in detail)."
- Proposed summary: "Automatic selection picks the first listed session in the shared visit history (excluding one just
  removed), else the newest-created listed session, skipping sessions this window knows are being deleted (which ones in
  detail)."
- Current detail: "Beyond R-0D2WF (the list preferences every client shares, which also carry the visit history): a
  freshly loaded client and a client whose open session disappears use the same choice. It is the first currently listed
  session in the helm's shared visit history, excluding the session just removed, else the newest-created listed
  session. While the history is empty, the retained last selection counts as one visit under those same rules (R-FK99M).
  A filter or the listing's cap narrows the candidates; exited sessions and sessions on disconnected hosts still count."
- Proposed detail: "Beyond R-0D2WF (the list preferences every client shares, which also carry the visit history): a
  freshly loaded client and a client whose open session disappears use the same choice. It is the first currently listed
  session in the helm's shared visit history, excluding the session just removed, else the newest-created listed
  session. While the history is empty, the retained last selection counts as one visit under those same rules (R-FK99M).
  A filter or the listing's cap narrows the candidates; exited sessions and sessions on disconnected hosts still count.
  A session does not count while its environment is being deleted or that deletion waits for Retry, nor after a Delete
  from this window timed out, since that Delete may still finish; a later Delete that gets any answer other than a
  timeout makes it count again, and so does a window reset (R-J76YW), which forgets the timeout. If no other session is
  left, none is opened. This limits only the automatic choice: an open session stays open, and the user can open any
  listed one."
- The new tests join `enforced_by`.

**R-Y9ZAR**, `CONTRACT/session-list.md`, PR 7. Follows from the outcome. The detail stays.

- Current summary: "Automatic selection after Delete waits for every admitted Delete to settle and never opens a session
  being deleted; pending Stops do not delay it."
- Proposed summary: "Automatic selection after Delete waits for every admitted Delete to settle and skips the sessions
  being deleted that R-6B2BH names; pending Stops do not delay it."
- The timed-out-Delete test joins `enforced_by`.

**R-YF39B**, `CONTRACT/session-list.md`, PR 8. Follows from the outcome.

- Current summary: "Row and marked-rows menus share a Move to group submenu; New group… names and creates one group of
  the targeted sessions, placed last."
- Proposed summary: "Row and marked-rows menus share a Move to group submenu; New group… names and creates one group of
  the targeted sessions, placed last, leaving out those the session list proves gone and saying so."
- Current detail: "**New group…** opens a naming dialog and creates one group containing the targeted sessions (the
  row's session, or the marked sessions). New groups go at the end of the group order."
- Proposed detail: "**New group…** opens a naming dialog and creates one group containing the targeted sessions (the
  row's session, or the marked sessions). New groups go at the end of the group order. If a complete, unfiltered session
  list shows, when the dialog opens or while it is open, that some of them are gone, the dialog says how many and Create
  leaves them out, also when a later list is filtered, cut or unreadable; if none is left, Create is unavailable. Only a
  complete, unfiltered list counts here, also for the open session: the exception that R-269TH makes for it belongs to
  the selection, not to this dialog. If a session is gone without that proof, the helm creates nothing and the dialog
  shows its refusal."
- The new tests join `enforced_by`.

**R-NNG26**, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, PR 8. Follows from the outcome ("say so in the
dialog"). The title becomes "A naming dialog's body is only for an escaped title, unavailability, left-out sessions or a
refusal". The detail stays.

- Current summary: "A naming dialog's body appears only for an escaped current title (when escaping changes it),
  unavailability, or a refusal, and scrolls that content."
- Proposed summary: "A naming dialog's body appears only for an escaped current title (when escaping changes it),
  unavailability, sessions that New group will leave out (R-YF39B), or a refusal, and scrolls that content."

**R-5Z8ZW**, `CONTRACT/desktop-chrome-and-ui.md`, PR 9. Follows from the outcome, which leaves the generated name's
search to the planner.

- Current summary: "Matching characters are marked at the first word-start occurrence, else the first unbroken one, else
  the leftmost scattered characters."
- Proposed summary: "Matching characters in the values a row shows are marked at the first word-start occurrence, else
  the first unbroken one, else the leftmost scattered characters."
- Current detail: "Characters are marked in each matching value."
- Proposed detail: "Characters are marked in each matching value that the row shows. A session in its own sandbox or
  container that is found only by the name its label replaces (R-6HPXC) has no marks, because the row shows the
  environment's label instead (R-9V9W1, R-G5AX6)."
- The new test joins `enforced_by`.

**R-6HPXC**, same file, PR 9. Follows from the outcome. The summary stays.

- Current detail: "Title matches come before matches only in host name or directory. Within each of those groups,
  sessions where the typed text appears unbroken at a word start come first, then those where it appears unbroken
  anywhere, then those where its characters are scattered. A word start is the start of the value, or right after a
  character that is not a letter or digit; camelCase does not start a word. In the second group the better of host name
  and directory counts. Most recent activity comes first among equally good matches. With nothing typed, sessions appear
  in most-recent-activity order."
- Proposed detail: "Title matches come before matches only in host name or directory. For a session in its own sandbox
  or container, both the label that the row shows and the name that label replaces (the environment's alias, else its
  generated resource name) count as the host name. Within each of those groups, sessions where the typed text appears
  unbroken at a word start come first, then those where it appears unbroken anywhere, then those where its characters
  are scattered. A word start is the start of the value, or right after a character that is not a letter or digit;
  camelCase does not start a word. In the second group the best of the host name (either one) and the directory counts.
  Most recent activity comes first among equally good matches. With nothing typed, sessions appear in
  most-recent-activity order."
- `launcher-lists-stay-steady` changes "the better of host name and directory counts" to "the best of host name, full
  directory and directory as shown, with the home folder as `~` (R-KBCWJ), counts". If it landed first, keep that
  sentence and add only the new one about sandboxes and containers, with "host name" covering both names.
- The new tests join `enforced_by`.

**R-Q7T27**, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`, PR 9. Follows from the outcome.

- Current summary: "Session Rename reads its context line from the current store row and draws it in the header's detail
  slot."
- Proposed summary: "Session Rename reads its context line from the current store row, with the label of a session's own
  sandbox or container taken from the host registry, and draws it in the header's detail slot."
- Current detail: "Beyond R-HT9A2: Session Rename reads its context line (agent, host, directory, status) from the
  current store row and draws it in the control header's detail slot."
- Proposed detail: "Beyond R-HT9A2: Session Rename reads its context line (agent, host, directory, status) from the
  current store row and draws it in the control header's detail slot. For a session in its own sandbox or container, the
  registry the store holds supplies the label shown as the host (R-9V9W1, R-G5AX6)."
- If `launcher-environments-explain` landed first, the proposed summary is: "Session Rename reads its context line from
  the current store row, with the host's display name, or the label of a session's own sandbox or container, completed
  from the host registry, and draws it in the header's detail slot.", and the proposed detail is: "Beyond R-HT9A2:
  Session Rename reads its context line (agent, host, directory, status) from the current store row and draws it in the
  control header's detail slot. The registry says whether the host is the local one, which decides its display name
  (R-TNNA4, R-Y12FT). For a session in its own sandbox or container, it supplies the label shown as the host instead
  (R-9V9W1, R-G5AX6)."
- The new test of Rename's context line joins `enforced_by`.

**R-GKGJR**, same file, PR 9. Follows from the outcome. The title becomes "What the quick switcher takes from the
registry".

- Current summary: "The quick switcher draws host marks from the registry the store holds, while keeping its own session
  listing."
- Proposed summary: "The quick switcher takes host marks, and the label it draws and searches for a session's own
  sandbox or container, from the registry the store holds, while keeping its own session listing."
- Current detail: "Beyond R-KBCWJ and R-SXMET: The quick switcher (`quick_switcher.rs`) draws each session's host mark
  from the host registry the GUI store holds as pushed, while keeping its own session listing (its one read per
  opening)."
- Proposed detail: "Beyond R-KBCWJ and R-SXMET: The quick switcher (`quick_switcher.rs`) draws each session's host mark
  from the host registry the GUI store holds as pushed, while keeping its own session listing (its one read per
  opening). The label of a session's own sandbox or container comes from the same registry (R-9V9W1, R-G5AX6); the name
  that label replaces, which stays searchable (R-6HPXC), comes from the listing."
- If `launcher-environments-explain` landed first, the proposed summary is: "The quick switcher takes host marks,
  whether a host is the local one for the name it draws and searches, and the label of a session's own sandbox or
  container, from the registry the store holds, while keeping its own session listing.", and the detail is that plan's
  text followed by the same new sentence.
- The test that finds a session by "dev sandbox" joins `enforced_by`.

**Manifests.** PR 3 adds `"R-PHXYW"` to `implements_rules` of `crates/farhelm-helm/src/notices/CONTRACT.md` (beside
`"R-5ET5A"`) and of `crates/gui/farhelm-gui/src/layers/CONTRACT.md`: they save and title the late Stop notice.
`crates/farhelm-proto/src/gui_api` already implements `sessions-lifecycle`, and none of its rules describes the notice's
or the request's fields, so its text stays. PR 4 adds `"R-C5RDQ"` to `implements_rules` of
`crates/farhelm-helm/CONTRACT.md`, which owns the serving loop, and of
`crates/farhelm-helm/src/environment/CONTRACT.md`, which owns `sessions/sandbox.rs`.

**History** (R-SMCM7, R-4DGJ9). PR 6 adds a dated entry to `spec-lore/HISTORY.md`, "Destructive consent", which already
holds the entry on Replace with's YOLO question (R-2PHC8, R-MSEN9): "- 2026-12-24 (R-WCVME, R-QT4W7, R-Y0FQK): the
maintainer decided that an answer to Replace's YOLO question covers only the launch and host that the question showed,
for the one-time and the permanent answer as well as the guarded one. The helm checks the launch again before it creates
anything. If the host setting was saved and the window neither lists the session nor has it open, no message says so
(accepted gap, decided on 2026-12-25). Sources: triage outcome `replace-yolo-answer-launches-changed-settings.md`, 'Fix
all', and the question asked with plan `replies-match-session-changes`, 'Leave it unsaid'."

### Concerns

- R-3BX7G (supervisor wire): no. The expected launch travels between the app and its own helm, and the late Stop notice
  uses the text the supervisor already sends.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes. A saved notice gains one more action inside a field that is optional already, and
  recent setups are kept by another count, in the same tables. No schema changes. A build older than this change cannot
  read a saved Stop notice; downgrades are not supported (R-14F9Q). Contracts:
  `crates/farhelm-helm/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/settings-and-preferences.md`.
- R-QMPWJ (running sessions): no. Nothing a running agent or terminal needs changes.
- R-C5698 (installer and updater layout): no.
- Does it change what an older or newer component sees? Yes: the saved notice's action and the optional field in
  Replace's request. The app and its helm ship together, and a helm that does not know the field would ignore it.
  Contract: `crates/farhelm-proto/src/gui_api/CONTRACT.md`. No snapshot fixture pins either shape, as far as the plan's
  reading shows; the executor confirms it.
- Does it change what survives a restart? Yes: the late Stop notice is saved, and more recent setups survive. The set of
  timed-out Deletes and the tunnels live only in memory, as before. Contract: `CONTRACT/durability-and-upgrades.md`.
- Does it change the installer's or updater's layout, the Mac bundle or the release site? No.
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal? No.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? It narrows a trust
  decision: a YOLO approval for Replace covers only what its question showed. It adds none. Contracts:
  `CONTRACT/launch-agent-options.md`, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`.
- Does it add a per-harness or per-provider branch outside the named places? No. PR 2 removes a branch on session-owned
  hosts.

## Release note

No release note needed.
