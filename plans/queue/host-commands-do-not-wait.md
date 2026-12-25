# One slow host or command does not hold up others

A slow or silent host, a browser that hangs, a slow uplink or one oversized request no longer blocks or breaks what is
around it. The app also stops calling something finished, refused or healthy when it doesn't know that.

## Goal

- Changing the host or status filter above the session list updates the list at once, also while another command waits
  for a slow host. (PR 8)
- While Farhelm checks a host, plans its Update or Uninstall, or while Settings lists or deletes sandboxes and
  containers or tests a Tensorlake key, commands for other hosts go ahead. Actions that start a session (Launch, Clone,
  Restart, Replace and their "with" forms) stay unavailable, with the reason shown, until the host change is finished,
  as today. (PR 9)
- Update all and Always update still plan every host, also with more hosts than Farhelm checks at a time, and Always
  update never cancels its own updates by saving the preference first. (PR 9)
- A host whose refresh was discarded keeps the result shown before it. It isn't shown as healthy without a listing. (PR
  3)
- A deletion of a sandbox or container that takes longer than Farhelm's wait is not reported as refused. The question
  closes and the host's row shows that it is being deleted. Retry on a failed deletion behaves the same. (PR 6)
- Opening a tunnel with a browser that doesn't start holds up nothing for more than 10 seconds. The message says that
  the tunnel is open. (PR 2)
- When the Stop of a running session, a new tab or a closed tab is answered, the session list already shows the result.
  (PR 7)
- An upload that arrives in many short pieces completes. (PR 5)
- A session opens over a slow uplink that is busy with an upload, as long as its first data arrives within 30 seconds.
  (PR 4)
- A request too large to send to a host is refused with that reason. The host's connection and the other requests on it
  carry on. (PR 1)

## Outcomes

- `oversized-checkout-launch-drops-host-connection.md`, `fix code`, PR 1. Check the frame's size before registering any
  request, and return an ordinary "too large" refusal. That covers every request type. (The entry's alternative, the 64
  KiB check on every create, is not used.)
- `tunnel-open-holds-command-lane.md`, `fix code`, PR 2. Put a time limit on the wait for the opener. (The entry's
  alternative, replying once the tunnel listens and reporting an opener failure separately, is not used.)
- `trailing-discarded-refresh-sets-refresh-health-ok.md`, `fix code`, PR 3. When a refresh is discarded, keep the health
  that was published before it instead of reporting success.
- `upload-starves-session-attach-on-slow-uplink.md`, `fix code`, PR 4. Give the wait for an attachment's first message
  its own, longer bound, up to the 30-second watchdog, and keep 5 seconds between later messages. (The entry names a
  fuller shape, a message from the helm that the attach was answered. It is not used.)
- `upload-short-frames-overflow-receive-queue.md`, `fix code`, PR 5. Limit the receiver's queue by bytes, as tunnels do,
  or merge small pieces. Add a test with a held write and many short pieces. Fixing the receiving side also covers older
  helms.
- `slow-machine-deletion-reported-as-refused.md`, `fix code`, PR 6. On this answer, close the question and let the
  host's row show the deletion's progress. Do the same for Retry on a failed deletion. (The entry's alternative, keeping
  the question open with the words that the deletion is still running, is not used.)
- `stop-and-tab-replies-beat-list.md`, `fix code`, PR 7. Record the stopped session and the changed tab list before
  answering. (The entry also names waiting for a refresh, and narrowing the rules. Neither is used.)
- `filter-change-waits-for-slow-commands.md`, `fix spec+code` (R-RQCY2, R-17MA0, R-1Y0Y3), PR 8. Give list queries their
  own order: run each as soon as the previous query is answered, beside other commands. The app and its helm match
  replies by position, so both sides change together. The rule states the behavior. (The entry's cheaper shape, showing
  that the list is loading, is not used.)
- `slow-host-check-stalls-other-actions.md`, `fix code`, PR 9. Send host planning requests outside the shared order,
  keeping order per host and for the settings they depend on. Handle the four ordering hazards that the finding lists.
  Narrow the `TODO.md` entry in the same change. (The entry's alternatives, pushing the plan later or an order per host
  in the helm, are not used.)

None of these entries states a size gate, so the line counts are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- "Should one slow, failed or oversized thing be kept from breaking or blocking everything around it?" Answer: "Fix
  all". It covers the findings of PRs 1, 2, 4, 5, 8 and 9. Whatever is done to be faster falls back to the slower way
  when it fails.
- "Should every message that says something untrue, or gives advice that can't work, be corrected?" Answer: "Fix them
  all", each with the smallest correction that makes it true. It covers PRs 3 and 6.
- "Should what's on screen catch up once the situation it describes is over?" Answer: "Fix them all". It covers PR 7.

### By the planner

- **PR 1 checks at the one place where requests are registered**, so that no request type can be forgotten.
- **PR 2 waits 10 seconds for the browser.** A normal start is much shorter, and the app gives up on a reply after 30.
  Reporting a late failure separately would need a new way to push messages.
- **PR 3 adds no extra refresh.** A pending change already retries at once, and otherwise the 30-second poll follows.
- **PR 4 uses the watchdog's period as the first bound**, so there is no new setting. The cost: an attachment that was
  accepted but stays silent is retried after 30 seconds, not 5.
- **PR 5 reuses the tunnels' byte-limited inbox.** It already counts bytes, merges short pieces and tracks credit.
- **PR 6 treats a plain SSH host's late Remove differently.** That host shows no "deleting" state, so its row keeps
  Farhelm's own words that the removal carries on.
- **PR 7 edits the recorded row with only what the reply proves.** Waiting for a new listing would add a round trip to
  every Stop, and a listing can fail. The exit code and the note that the user stopped the session come with the next
  listing. So does everything about a session shown as Error or as unknown: only the supervisor's evidence may call its
  agent ended (R-CF6Z6, R-PR742), because that status weakens Delete's question.
- **PR 8 answers a query as it arrives.** It is quick work inside the helm, so no third lane or second queue is needed.
- **PR 9 moves Probe, Update and Uninstall, both the plan and its confirmation.** The lane belongs to the kind of work,
  and a confirmation is answered promptly anyway. Remove, Setup's own steps, Adopt and Take over stay in order.
- **PR 9 doesn't reserve the preferences while Always update waits.** All preferences share one key, so slow hosts would
  block every other save. The choice number that exists already decides which choice is the newest.
- **PR 9 has at most four hosts waiting for a first planning answer per Update all.** The helm plans four hosts at a
  time, and the wait for a free place counts against its 20 seconds. With all sent at once, hosts at the end of the list
  could time out without having been checked. Starting the 20 seconds only when a place is free would run past the app's
  30-second limit.

## Implementation outline

All nine findings were compared with the code at main `5c3c604e9` by reading, and all still hold. Nothing was run. App
paths are relative to `crates/gui/farhelm-gui/src/`, helm paths to `crates/farhelm-helm/src/`, supervisor paths to
`crates/farhelm-supervisor/src/`. No PR changes the protocol version. New tests are added to the `enforced_by` of the
rule they pin.

### PR 1: a request that is too large

`request_with_receiver` (`client.rs`) registers the request in `pending` and then queues a frame of any size. The writer
fails on an oversized frame and the whole connection ends. Build the frame first. If `exceeds_max_len()` says so, return
a `SupervisorError::helm` with `ErrorKind::InvalidRequest` before a writer slot is reserved or anything is registered.
The words say that the request is too large to send to the host and that nothing was sent. `agent_response_frame` in the
same file is the model.

Test: an oversized request is refused, `pending` is empty, and the next request on that connection is answered.

Rules: R-34SJ0, R-069ZK, R-R73TB, R-CMWST, R-MBTTZ, R-8K281, R-HPPNW, R-0GZCQ.

### PR 2: the browser opener

`open_from` (`tunnels.rs`) awaits `spawn_blocking(opener)` without a limit. Put a `tokio::time::timeout` of 10 seconds
around it. On expiry return a `refusal` with `ErrorKind::Timeout`: the browser hasn't opened the page within 10 seconds,
the tunnel is open, and the page may still appear. The listener stays, as after an opener failure, and the opener runs
on. `open_agent_url` uses the same function, and R-WD0ER already has a timeout there. Correct the comment that says Open
returns only after the opener accepted. Links that don't go through a tunnel (`open_url` in `browser.rs`) are not in the
outcome and stay as they are.

Test: with a blocked opener (pattern: `revocation_closes_while_native_opener_is_blocked`) and a paused clock that the
test advances itself (it stands still while a blocking task runs), the reply comes at the limit and the tunnel is still
listed.

Rules: R-FECK4, R-JC44E, R-17MA0, R-MBRDM, R-WD0ER, R-56C4C, R-14Z7Z, R-N6T5H.

### PR 3: a discarded refresh

`refresh_once` (`manager.rs`) returns `RefreshHealth::Ok` with `discarded: true`, and `serve` publishes that health. In
`serve`, keep the health published last, starting with `Pending`. After a discarded refresh whose result is `Ok`,
publish that one again. A discarded step that reports `Failed` still publishes the failure. Retry pacing and
`observe_listing` keep using the step's own result.

Correct the docs of `RefreshHealth`: `Pending` means that no refresh of this connection has been kept yet, and `Ok` that
the last refresh the helm kept drained cleanly. In the discard branch of `refresh_once`, say that the result drives
retry pacing and is not published (R-7TRZ7).

This corrects three readers without touching them: `seen_mark_time` (`session_mute.rs`), automatic idle suspension
(`healthy` in `environment/auto_suspend.rs`) and the Suspend question's check (`session_list/environment.rs` in the
app).

Tests: a new `a_discarded_refresh_keeps_the_published_health`, set up like
`a_pending_hint_survives_a_discarded_refresh`: after a discarded refresh, `Pending` stays `Pending`, `Failed` stays
`Failed` and `Ok` stays `Ok`. A discarded refresh that meets a sealed supervisor on an ordinary host publishes `Failed`.
A mark-read during that time records no time, as in `mark_read_on_an_unreachable_host_records_no_mark_time`.

Rules: R-7TRZ7, R-E3168, R-0QQ0X, R-ZYMSN, R-S6QD9, R-5PHKR, R-AM9XZ, R-4EN7D, R-G5W07.

### PR 4: the first message of an attachment

`serve` in `crates/farhelm-helm-client/src/terminal.rs` starts `catch_up` with `replay_idle` (5 seconds). Start it with
the watchdog's period. Once the caller takes the first message, the existing line sets `replay_idle` again. Terminals
and agents in the Farhelm interface share this code, so both get the longer bound. Update the module docs on the
catch-up's bound and the docs of `ChannelConfig::replay_idle`.

Tests, for a terminal and for an agent in the Farhelm interface: a first message that arrives after several
`replay_idle` periods attaches; silence between later messages still ends the catch-up after `replay_idle`, and the
attachment stays live, as `a_replay_that_goes_quiet_partway_ends_its_catch_up_on_what_arrived` pins for terminals.
`a_reattach_that_sends_no_grid_message_climbs_the_ladder` sets a short watchdog.

Rules: R-FCWQN, R-2N1JJ, R-FSQB0, R-R9RPJ, R-GTBE3, R-48NJ4, R-MSPRF, R-NVPBC.

### PR 5: uploads in short pieces

- `UploadRoute` gets an `Arc<TcpRelayState>` (`crates/farhelm-proto/src/tcp_relay.rs`) as its inbox.
  `service/connection.rs` pushes upload frames into it, not into the channel of 129 entries. Its check for an oversized
  frame stays.
- `handle_commit_upload` (`service/handlers.rs`) marks the inbox's end, then sends the commit. That channel now carries
  only the commit.
- `upload_transfer` (`service/uploads.rs`) reads the inbox until its end, then takes the commit. After each write,
  `written` gives the cumulative acknowledgement. Data beyond the credit window fails the upload with today's upload
  message, not the relay's text about TCP. Abort, deadline and `answer_queued_commits` stay.
- `UPLOAD_CHUNK_QUEUE` stays for the connection's bulk queue. Add `crates/farhelm-proto/src/gui_api` and
  `crates/terminal-host` to the `depends` of the service's manifest, which `handlers.rs` already uses. Update the module
  docs of `tcp_relay.rs`, which name tunnels as the only user.
- Not built: a minimum piece size, or changes to the sender.

Tests: with the first write held, more than 129 short pieces within 4 MiB and then a commit publish the whole file. Data
beyond the window still ends the upload. Unit tests that fill `commands_tx` to its capacity adapt.
`acks_are_cumulative_and_never_precede_the_write_they_claim` keeps passing.

Add to `spec-lore/crates/farhelm-helm/src/client/HISTORY.md` that each upload's receiving queue left R-WNJAK, because
129 frames ended uploads whose sender filled its window with short ones.

Rules: R-WNJAK, R-YQ1ZW, R-30A29, R-YX8B6, R-HPH6N, R-61HN9, R-69QAJ, R-ZMAJE, R-PG6P2, R-YRG4X, R-EDBS2, R-8QVF2.

### PR 6: a deletion that takes long

- `submit` (`hosts/remove.rs`): when the refusal's status is `CARRIES_ON`, settle the question with `attempt.succeeded`.
  If the removal deletes a machine, also forget the store's record, as `hosts/lifecycle.rs` does for Suspend and Resume:
  the pushed `Deleting` state shows the progress. For a plain SSH host keep the record, which the row shows with the
  helm's words, as for a removal without a question.
- `send` (`hosts/remedies.rs`): for `Remedy::DeleteAgain` with that status, forget the record and open no dialog.
- Update the module docs of `hosts/remove.rs`, which describe the old behavior, and the docs of `CARRIES_ON`
  (`session_list/environment.rs`), which list its users.
- Not built: a new state or message.

Tests: turn `a_deletion_the_helm_answers_at_its_bound_shows_in_the_question` around as
`a_deletion_the_helm_answers_at_its_bound_closes_the_question`, and
`retry_on_a_failed_deletion_deletes_again_and_a_late_answer_is_a_refusal` as
`retry_on_a_failed_deletion_deletes_again_and_a_late_answer_carries_on`. Any other refusal still stays in the question.
A plain host's late Remove closes the question and shows the words under the row.

Uncertain, for a plain SSH host only: whether the row puts words in front of the record that would make it read as a
failure. If so, leave them out for this status.

Rules: R-TRBNN, R-HH78C, R-9DAVH, R-19PR4, R-A7P8K, R-0Z07M, R-ZSN74, R-GYPW2, R-PT006, R-KJ5VF, R-HJR7J, R-S0XCJ,
R-09A25, R-0GZCQ.

### PR 7: Stop and tabs are recorded before the answer

- Add one method to the manager beside `remember_session` (`manager.rs`) that takes the claim, the session's ID and an
  edit of its `SessionInfo`. It shares that function's body: under the host's cache lock, check the claim, read the
  recorded row, edit it, write it, advance the seed epoch and raise the event. Without a row it does nothing. A failure
  is logged and never fails the action.
- `do_stop_session` (`sessions.rs`): a session with a live status becomes `Exited` without an exit code. Any other
  status stays, `Unknown` and a failed direct agent's `Error` included. The tab list is emptied only when the reply
  carries no notice about tabs that remain. Stop and suspend and an approved agent Stop use the same function.
- `open_tab` adds the returned tab if it is missing; `close_tab` removes the closed one.
- Give the manifest of the helm's `sessions` module R-1TMAS and R-W9PAV under `implements_rules`: it now decides which
  tabs are listed. An unconfirmed close removes nothing.
- A listing that started earlier is then discarded and fetched again, as after a Rename (R-7TRZ7).

- Not built: waiting for a refresh, a protocol change, or a change to the app's close buttons. The closed tab is gone
  from the strip before the reply. Only if recording failed does its button stay until the next listing, and a second
  press is then refused.

Tests: with a supervisor whose next listing is held, the changed row is pushed before the reply for Stop, open tab and
close tab. A Stop with a notice keeps the tabs. A Stop of a failed direct agent and of an `Unknown` session leaves the
recorded status. A write that fails still answers with success.

Rules: R-86HKJ, R-TD4PH, R-E2H8W, R-6XCCZ, R-898GY, R-C8Q6V, R-7TRZ7, R-ZKTPS, R-CF6Z6, R-PR742, R-B6P9Y, R-CP674,
R-3FF5Q, R-R9KTJ, R-PHXYW.

### PR 8: the session query's own order

- `Lane::for_path` (`crates/farhelm-proto/src/ui_channel.rs`) returns `Unordered` for `SESSION_QUERY_PATH`, whatever the
  caller asks for. App and helm are one build, so both sides change together.
- In the helm's `run` (`ui_channel.rs`), the arm that receives commands applies a query at once (`set_session_query`)
  and finishes it before it receives the next command. Queries therefore keep their order. The backlog limit is still
  checked first, and changes are still sent before the reply. Remove the query's case from the loop over ordered
  commands.
- The client (`crates/farhelm-helm-client/src/channel.rs`) then matches the reply by its ID and counts its time from
  sending. The app's filter code needs no change: `for_path` decides the lane. Its `Choice::settle` relies on replies in
  query order, and that stays.
- Correct the comments that call the query ordered: the docs of `SESSION_QUERY_PATH` and `for_path`, and the module docs
  of the helm's `ui_channel.rs` and the client's `channel.rs`. Give the manifests of `gui_api` and of the helm's
  `ui_channel` R-AHFM9 and R-1QVQG under `implements_rules`. Record the superseded order (a filter change waited for
  every slow command before it) in `spec-lore/crates/farhelm-proto/src/gui_api/HISTORY.md`, a new file.

Tests: a query is answered, with its list change, while an ordered save is held. Two queries are answered in order.
Change `unordered_work_answers_with_its_changes_while_ordered_commands_stay_fifo` and the parity check in the fake
client, which expect the old order.

Rules: R-RQCY2, R-17MA0, R-1Y0Y3, R-GZH60, R-6XCCZ, R-EJKGK, R-28GD0, R-5SWCC, R-YYTPX, R-24ZQS, R-MGP5E, R-1QVQG,
R-AHFM9, R-J5VZS.

### PR 9: host planning beside other commands

`Work::lane` (`operations.rs`) returns `Unordered` for `Probe`, `UpdateHost` and `UninstallHost`, for the plan and its
confirmation. The host's own key still allows one of them at a time. The four hazards:

- **Many hosts at once.** `start_all` (`hosts/update.rs`) starts four and holds the keys of the others with
  `Operations::hold`, so that their rows read as updating. When a planning request gets its first answer of any kind, a
  sign-in question included, release and start the next, if it is still listed. `plan` (`hosts/setup_sign_in.rs`) gets a
  callback for that.
- **Always update saves the preference.** `always_update` (`hosts/status.rs`) takes its number with `State::choose` at
  the press, saves only after the last plan has its first answer, and at once if no plan is out. It holds no key
  meanwhile. If the switch in Settings was pressed since, it saves nothing. A second Always update during the wait only
  replaces the number; it doesn't save early. If another save has the key at that moment, it fails as today, with Try
  again.
- **Re-run of a Tensorlake setup** (`hosts/setup.rs`, `hosts/add/tensorlake.rs`). Hold the host's key with
  `Work::Probe`, send the ordered account read, and send the probe when it is answered. The helm reads the "without
  asking" setting during the probe, so a key or setting whose save is still out at the press is then respected. Add
  offers Continue only after its own read, so it needs nothing.
- **Lists in Settings.** `settings/choices.rs` gets an unordered variant of `read_route`.
  - `settings/containers.rs`: listing and deleting go unordered. Each listing gets a new number and only the newest one
    is applied. Refresh does nothing while a listing is out, and keeps the focus.
  - `settings/tensorlake_sandboxes.rs`: the same for listing and deleting. An older answer changes the cleanup note only
    while the current listing is still out. If the key changed during a Delete, read again once it answers, but only
    while a key is saved.
  - `settings/tensorlake_key.rs`: Test goes unordered. The shared `TensorlakeAccount` records that a Test is out, so
    that Save, Clear and Test in both key forms are busy while a Test, Save or Clear from either form is out (R-6Z0H7).
    Otherwise a Test could report on a key that has already been replaced.

`SshKey::create` stays ordered: it waits only for a local program, and its reply replaces the account settings. Correct
the comments that rely on the order: in the helm `environment/podman.rs`, `sessions.rs`, `sessions/sandbox.rs`,
`rest_harness.rs` and `tensorlake/api.rs`, in the app `hosts/setup.rs`, `hosts/add/tensorlake.rs`,
`settings/tensorlake_sandboxes.rs`, `settings/tensorlake_key.rs` and their tests. Under `implements_rules`, give the
manifest of `store` R-AHFM9, R-1QVQG and R-09A25, and those of `settings`, `settings/containers` and
`settings/tensorlake` R-AHFM9. Under `depends`, give `settings/containers` the GUI's `store` and `settings/tensorlake`
the `settings/credentials` module, unless they are there by then. In `TODO.md`, narrow "A slow host still delays ordered
desktop actions" to what remains: launcher reads and Launch, Rename, Restart, Replace, tabs and tunnels, the other host
management, including Delete sandbox or container from the Hosts panel, the list's sort order and the saves in Settings.

Not built: an order per host inside the helm, plans pushed later, more planning places.

Tests: `each_work_kind_uses_its_declared_channel_lane` gets the three kinds. With a held check of one host, a Rename on
another is answered. Update all with six hosts has four requests out and sends the fifth after the first answer, also
when that answer is a sign-in question. Always update saves after the last first answer; meanwhile another preference
saves, and a press of the switch drops the waiting save (extend
`always_update_requests_the_hosts_then_saves_and_a_failed_save_waits_for_try_again`, and have
`always_update_asks_for_the_displayed_hosts_and_the_preference` answer the plan first). While a Test from one key form
is out, Save and Clear in the other send nothing, and they work again once it answers. Re-run sends its probe after the
account read. An older sandbox or container list never replaces a newer one. A Delete that straddles a key change is
followed by a new read, and by none after a Clear: `a_delete_answered_after_the_key_changed_leaves_the_new_list_alone`
becomes `a_delete_answered_after_the_key_changed_only_rereads_the_new_list`.

Rules: R-AHFM9, R-09A25, R-WWEPC, R-67TBP, R-YYTPX, R-FECK4, R-JC44E, R-0762X, R-E34X2, R-7XK88, R-7VQSH, R-7P3DR,
R-4NQ49, R-Q69SB, R-WG0C4, R-J2DFA, R-3Z04J, R-NR1D5, R-8WHZV, R-B0TBS, R-PCV5R, R-XTSRJ, R-VCJH0, R-NNKM3, R-PW287,
R-DHQA5, R-6Z0H7, R-FN7TM.

## PR stack

| # | Bookmark                    | Findings                                            | Size | Rule files                                                                                                                                                                                                                   |
| - | --------------------------- | --------------------------------------------------- | ---- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `oversized-request-refused` | `oversized-checkout-launch-drops-host-connection`   | 35   | `crates/farhelm-helm/src/client/CONTRACT.md`                                                                                                                                                                                 |
| 2 | `opener-time-limit`         | `tunnel-open-holds-command-lane`                    | 40   | `crates/SHARED/agent-relay.md`                                                                                                                                                                                               |
| 3 | `discarded-refresh-health`  | `trailing-discarded-refresh-sets-refresh-health-ok` | 60   | `crates/farhelm-helm/src/manager/INTERNALS.md`                                                                                                                                                                               |
| 4 | `first-message-bound`       | `upload-starves-session-attach-on-slow-uplink`      | 50   | `crates/farhelm-helm-client/INTERNALS.md`                                                                                                                                                                                    |
| 5 | `upload-inbox-by-bytes`     | `upload-short-frames-overflow-receive-queue`        | 130  | `crates/farhelm-helm/src/client/INTERNALS.md`, `crates/farhelm-supervisor/src/service/INTERNALS.md`                                                                                                                          |
| 6 | `late-deletion-not-refused` | `slow-machine-deletion-reported-as-refused`         | 60   | `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `CONTRACT/environments-containers.md`                                                                                                                                       |
| 7 | `record-stop-and-tabs`      | `stop-and-tab-replies-beat-list`                    | 100  | `crates/farhelm-helm/src/sessions/CONTRACT.md` with its manifest                                                                                                                                                             |
| 8 | `query-own-order`           | `filter-change-waits-for-slow-commands`             | 150  | `crates/farhelm-proto/src/gui_api/CONTRACT.md` with its manifest, `crates/farhelm-helm-client/INTERNALS.md`, manifest of `crates/farhelm-helm/src/ui_channel/CONTRACT.md`                                                    |
| 9 | `host-planning-unordered`   | `slow-host-check-stalls-other-actions`              | 280  | `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, `crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md`, manifests of `crates/gui/farhelm-gui/src/store`, `settings`, `settings/containers` and `settings/tensorlake` |

Sizes are lines with tests, without the bookkeeping. PRs 1 and 2 are small but change unrelated code, so they stay
apart.

## Dependencies

None.

Shared text or code only, no need to wait. The executor starts from what is on main and keeps the other plan's words:

- `containers-leave-nothing-behind.md`: `settings/containers.rs` and `hosts/remove.rs`. Its Forget requests use the
  unordered lane under the host's key, as PR 9 does for planning. Its line that everything else keeps its lane describes
  that plan alone.
- `direct-history-survives-restart.md`: gives agents in the Farhelm interface a first-message bound of 60 seconds. PR 4
  raises the bound for them and for terminals to 30. Whichever lands second leaves terminals at 30 and those agents at
  60, and makes every rule say so: PR 4's new rule, and where that plan writes a terminal's bound as 5 s, R-FCWQN
  (`crates/farhelm-helm-client/CONTRACT.md`) and R-48NJ4 (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`).
- `hosts-reconnect-with-reasons.md`: `crates/farhelm-helm-client/src/terminal.rs`, `service/handlers.rs` and Update all.
  Its three-second wait before a terminal's first message fits within PR 4's bound; its comment there names the old five
  seconds.
- `sandbox-setup-recovers.md` and `replaced-key-keeps-sandboxes.md`: the sandbox and container lists and the key form in
  Settings. The second also adds a sentence to R-TRBNN; PR 6 keeps it.
- `tab-closes-ask-and-report.md`: closing a tab. A refused close records nothing, so its messages work in either order.
- `host-updates-land-safely.md`, `launch-answers-tell-the-truth.md`, `deletes-finish-or-say-why.md`,
  `files-arrive-whole.md` and `warn-sessions-end-at-logout.md` touch some of the same files.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/host-commands-do-not-wait`: after claiming the plan, find its directory with
`cargo xtask records path plan/host-commands-do-not-wait`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/host-commands-do-not-wait/<nn>-<short-name>`. Never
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
`farhelm-plan-host-commands-do-not-wait-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-YYTPX, R-24ZQS, R-MGP5E: independent commands start on arrival; one backlog limit; an unordered command's time
  counts from sending.
- R-1QVQG, R-AHFM9, R-J5VZS: list changes come before the reply they belong to; one host's wait does not hold another's
  commands.
- R-FECK4, R-JC44E: every reply that waits for something outside the helm has a bound below the app's watchdog.
- R-09A25, R-7VQSH: one piece of work per host key, and a held row reads as busy.
- R-WWEPC, R-67TBP, R-4NQ49, R-Q69SB, R-WG0C4: four planning places; Update all is each host's ordinary Update.
- R-0762X, R-E34X2, R-7XK88, R-7P3DR: the Settings lists and the key form; Refresh keeps the focus.
- R-E3168, R-0QQ0X, R-ZYMSN, R-S6QD9, R-5PHKR: what refresh health means and who reads it.
- R-TD4PH, R-E2H8W, R-6XCCZ, R-898GY, R-C8Q6V: recording is best effort, and the list agrees with the answer.
- R-9DAVH, R-19PR4, R-AJ1SR, R-7MKHY, R-A7P8K, R-0Z07M, R-ZSN74, R-8ZHNE, R-EQYJ5: the deletion's progress on the row; a
  late failure shows there only for a machine already known to be sealed, and otherwise only in the log.
- R-GYPW2, R-PT006, R-VMEW7, R-DK175, R-KJ5VF, R-HJR7J, R-S0XCJ: questions whose answer can fail, and focus.
- R-J2DFA, R-3Z04J, R-NR1D5, R-4EZSC, R-5QYXT, R-8WHZV, R-CZJE4: Always update's save is an ordinary preference save
  that a newer choice supersedes; only a save that is out holds Settings open.
- R-XTSRJ, R-X9EF2, R-7G71N, R-X1ZRS, R-KNYCP, R-0JGEP, R-7PNC1: launches and host changes exclude each other, held
  hosts included; only a sign-in hold lets Remove pass.
- R-39HEM, R-NNKM3, R-VCJH0, R-WXT75, R-1JVBZ, R-X5NMP, R-320WH, R-MBSGY: which updates start by themselves, and that
  planning answers within 20 seconds.
- R-PW287, R-F21VA, R-2BNDN, R-DHQA5, R-A3C6M, R-E9DEE, R-C7RGH, R-31RCP, R-DRTZS: a Tensorlake check uses the saved key
  and setting, and creates an SSH key once.
- R-6Z0H7, R-KB023, R-PWD01, R-9YM7E, R-A80CF, R-ZJPRB, R-J1A8Q, R-R2Y93, R-VB603, R-ZY79T, R-DNXMR, R-TV9YX: what the
  sandbox and container lists keep and when they are read.
- R-CF6Z6, R-PR742, R-8F034, R-399SH, R-ZKTPS, R-A2A3P, R-X79PX: Stop's record never invents an ended status.
- R-B6P9Y, R-CP674, R-3FF5Q, R-1QASV, R-H0WDZ: a record is bound to its claim, raises the event, and is the same for
  every kind of Stop.
- R-YDVED, R-Z8SP5, R-F9MX6, R-KGT1P, R-W9PAV, R-R9KTJ, R-PHXYW, R-CBH9A: tab order, close buttons and tabs that stay
  after a Stop.
- R-GZH60, R-5SWCC, R-EJKGK, R-KT5XZ, R-28GD0, R-4J40Y, R-59V36: launches after template saves; what the session query
  replaces.
- R-AM9XZ, R-4EN7D, R-G5W07: only a healthy, complete listing lets idle time count.
- R-PG6P2, R-A7FSF, R-YRG4X, R-EDBS2, R-8QVF2, R-632BV, R-EH4TX, R-254X4: the connection's reader never waits; upload
  failures are visible and nothing partial is published.
- R-MSPRF, R-NVPBC, R-6TMK4, R-GRV1B, R-HTCR3, R-F6GJV, R-QX3VH: which stream ends are retried.
- R-CMWST, R-MBTTZ, R-8K281, R-HPPNW: a request that was never sent is refused plainly.
- R-14Z7Z, R-N6T5H: where a failed open shows; the tunnel gate never covers the opener.
- R-S6GA7, R-YDC47: accepted work goes on after its reply and through a reset.
- R-WBB7X, R-WFG7C, R-YFS7C: an unsent Delete leaves both sessions; create markers come from the helm's own reasoning.
- R-056D0, R-G4KWT, R-99F5K: no tunnel address in a log; where a failed open shows.
- R-611TM, R-9HWHF: a failed refresh retries as before, and the poll stays the backstop.
- R-VZZNA, R-9J13N, R-9G8S1, R-PFCSP, R-8SEYK, R-RSKP3, R-NDD3T, R-CZ0W6, R-KAMR0, R-PAD9D: what reads a stopped
  session's record.
- R-1TMAS, R-X6VMT, R-GWJA3: a confirmed close removes the tab, and nothing brings it back.
- R-N7GHQ, R-E830M, R-97RYH, R-2N7QS, R-KD04V: nothing waits on slow work; the app sets no deadline of its own; a reset
  covers what was held or waiting.
- R-V608W, R-9XYC5, R-FN7TM, R-NQXPW, R-XAR5F: the kind of work decides what it excludes; a superseded save reports
  nothing; how the lists show a read.
- R-48NJ4: a catch-up that goes quiet after its first message ends live.
- R-YWXPG, R-1WFYD: publication of uploads and the relays' own behavior stay.
- R-MQHGT, R-YG39B, R-8R68W, R-R4XDT, R-5PK8W, R-D9RM5, R-SJSYW, R-X4H7J, R-ZCG2R, R-198J4, R-QAZZH: plans, sign-ins,
  automatic updates and Uninstall's checks.
- R-YQ1ZW, R-30A29, R-YX8B6, R-HPH6N, R-61HN9, R-69QAJ, R-ZMAJE: upload credit, acknowledgements and publication.
- R-FCWQN, R-2N1JJ, R-FSQB0, R-R9RPJ, R-GTBE3: the reconnect ladder and the catch-up.
- R-34SJ0, R-069ZK, R-R73TB: frame size limits and what ends a connection.
- R-MBRDM, R-WD0ER: tunnels stay open after an opener failure; an agent's open command fails on a timeout.
- R-0GZCQ: messages say what is true.

### Must change

**R-17MA0**, `crates/farhelm-proto/src/gui_api/CONTRACT.md`, PR 8. Follows from the outcome ("Give list queries their
own order").

Current summary:

> Commands are ordered by default: each ordered command starts only after the preceding ordered command replies, so a
> launch cannot overtake its template save.

Proposed summary:

> Commands are ordered by default: each ordered command starts only after the preceding ordered command replies, so a
> launch cannot overtake its template save. The session query is outside this order (R-RQCY2).

Current detail:

> Beyond R-E2H8W (the helm receives the window's commands in the order the user gave them): the channel starts each
> ordered command after the preceding ordered command replies, whether done, refused or accepted.

Proposed detail:

> Beyond R-E2H8W (the helm receives the window's commands in the order the user gave them): the channel starts each
> ordered command after the preceding ordered command replies, whether done, refused or accepted. The session query has
> its own order (R-RQCY2), whatever lane the GUI asks for.

**R-RQCY2**, `crates/farhelm-proto/src/gui_api/CONTRACT.md`, PR 8. Follows from the outcome (same sentence).

Current summary:

> The session query always stays ordered (it changes the channel's projection); Suspend's host activity read uses the
> unordered lane.

Proposed summary:

> The session query waits only for the session query before it, never for another command, whatever lane the GUI names;
> Suspend's host activity read uses the unordered lane.

Current detail:

> Suspend's activity read reads the helm's session cache for that host.
>
> enforced_by: review

Proposed detail:

> The session query changes only the channel's own projection, and no other command reads that, so its one order is
> against other session queries: the helm answers each as it arrives, and their replies come in the order they were
> sent. The GUI relies on that order to tell which choice a reply serves. Suspend's activity read reads the helm's
> session cache for that host.
>
> enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::a_session_query_waits_only_for_the_query_before_it,
> review

**R-1Y0Y3**, `crates/farhelm-helm-client/INTERNALS.md`, PR 8. Follows from the outcome ("match replies by position, so
both sides change together").

Current summary:

> A reply must name the first pending ordered command or a pending unordered command; any other reply id breaks the
> channel.

Proposed summary:

> A reply must name the first pending ordered command or a pending unordered command (the session query counts as
> unordered here); any other reply id breaks the channel.

The detail has no text today, only its two tests, which stay. Proposed text above them:

> The session query counts as unordered for matching and for its watchdog clock (R-RQCY2, R-MGP5E).

**R-7TRZ7**, `crates/farhelm-helm/src/manager/INTERNALS.md`, PR 3. Follows from the outcome ("keep the health that was
published before it").

Current summary:

> A hint stays pending until a refresh that started after it completes; while one is pending, a refresh the helm
> discarded because one of its own seeded writes overtook it is retried as soon as the gap allows, not left to the poll.

Proposed summary:

> A hint stays pending until a refresh that started after it completes; while one is pending, a refresh the helm
> discarded because one of its own seeded writes overtook it is retried as soon as the gap allows, not left to the poll.
> A discarded refresh never publishes success of its own: one that succeeded leaves the host's published refresh result
> as it was, and one that failed publishes the failure.

The detail has no text, only its two tests, which stay. Proposed text above them:

> A discarded refresh is no evidence that the recorded list is current. A supervisor that reports itself sealed on a
> host that is not a disposable environment is a failure, also when the refresh is discarded. The seen mark's time
> (R-E3168), Suspend's question (R-0QQ0X) and idle suspension (R-4EN7D) read the published result.

Add `test:crates/farhelm-helm/src/manager.rs::a_discarded_refresh_keeps_the_published_health`.

**R-86HKJ**, `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 7. Follows from the outcome ("Record the stopped session
and the changed tab list before answering").

Current summary:

> Every mutation whose result changes what the helm has recorded records it before answering: create seeds, restart and
> rename store the fresh `SessionInfo`, delete forgets the row.

Proposed summary:

> Every mutation whose result changes what the helm has recorded records it before answering: create seeds, restart and
> rename store the fresh `SessionInfo`, Stop turns a recorded live status into Exited and removes the closed tabs,
> opening or closing a tab stores the changed tab list, delete forgets the row (what waits for the next listing in
> detail).

Current detail:

> This covers every mutation whose result changes what the helm has recorded.
>
> Why: the merged list and owner lookup are served from those records; a mutation that recorded nothing would leave the
> list contradicting the answer the caller just got.

Proposed detail:

> This covers every mutation whose result changes what the helm has recorded. Stop and opening or closing a tab get no
> `SessionInfo` back, so the helm edits its recorded row with only what the reply proves. The rest waits for the next
> listing, among it the exit code, the stop annotation (R-ZKTPS), the tabs when Stop's reply carries a cleanup notice,
> and any status that was not live. An Error keeps its `agent_ended` (R-CF6Z6) and an Unknown stays (R-PR742), because
> an ended status weakens Delete's question. Until then a stopped session reads as an exit with an unknown code.
>
> Why: the merged list and owner lookup are served from those records; a mutation that recorded nothing would leave the
> list contradicting the answer the caller just got.

The two tests and `review` in its `enforced_by` stay. Add
`test:crates/farhelm-helm/src/sessions_tests.rs::stop_and_tab_changes_are_listed_before_their_replies`.

**R-WNJAK**, `crates/farhelm-helm/src/client/INTERNALS.md`, PR 5. Follows from the outcome ("Limit the receiver's queue
by bytes, as tunnels do").

Current summary:

> The supervisor's bulk queue, each upload's receiving queue and the helm's download receiver hold `ceil(window / chunk)
>
> - 1` frames (129).

Proposed summary:

> The supervisor's bulk queue and the helm's download receiver hold `ceil(window / chunk) + 1` frames (129).

Current detail:

> The supervisor's bulk queue and each upload's receiving queue use `ceil(window / chunk) + 1`: 129 frames, about 4 MiB
> of full-sized payload. The helm's download receiver uses the same derivation.
>
> enforced_by: review

Proposed detail:

> The supervisor's bulk queue and the helm's download receiver use `ceil(window / chunk) + 1`: 129 frames, about 4 MiB
> of full-sized payload.
>
> enforced_by: review

**New rule**, `crates/farhelm-supervisor/src/service/INTERNALS.md`, under a new group "Uploads", PR 5. No current rule.
Follows from the same sentence; the part of R-WNJAK about uploads moves here, to the code it governs.

Proposed summary:

> An upload's receiving queue is bounded by bytes, one credit window, never by a number of frames.

Proposed detail:

> A sender may fill its window with short frames (R-YQ1ZW sets no minimum), so many frames are not misbehavior. Data
> beyond the window ends that upload alone, and the connection's reader never waits for the disk (R-PG6P2).
>
> enforced_by:
> test:crates/farhelm-supervisor/src/service/uploads.rs::short_pieces_within_the_window_never_overflow_the_queue, review

**New rule**, `crates/farhelm-helm/src/client/CONTRACT.md`, "The supervisor client", PR 1. No current rule. Follows from
the outcome ("Check the frame's size before registering any request, and return an ordinary 'too large' refusal").

Proposed summary:

> A request to a supervisor whose frame would exceed the frame ceiling (R-069ZK) is refused as an invalid request before
> anything is registered or sent; the host's connection and its other requests carry on.

Proposed detail:

> Why: the writer cannot send such a frame, and a writer failure ends the connection for every session on the host.
>
> enforced_by: test:crates/farhelm-helm/src/client.rs::an_oversized_request_is_refused_and_the_connection_carries_on

**R-56C4C**, `crates/SHARED/agent-relay.md`, PR 2. Follows from the outcome ("Put a time limit on the opener wait"). The
summary stays. In the detail, one sentence changes.

Current:

> `Timeout` also reports a mutation's connection lost after queueing (R-66SF7), the other outcome-unknown endings of the
> phase rule (R-MBTTZ), and the helm's own bound on an approved environment launch (R-GX2TV); each of those has its own
> rule.

Proposed:

> `Timeout` also reports a mutation's connection lost after queueing (R-66SF7), the other outcome-unknown endings of the
> phase rule (R-MBTTZ), the helm's own bound on an approved environment launch (R-GX2TV), and a browser opener that has
> not accepted a tunnel's page in time (R-WD0ER); each of those has its own rule.

**New rule**, `crates/farhelm-helm-client/INTERNALS.md`, beside R-MGP5E, PR 4. No current rule. Follows from the outcome
("Give the wait for an attachment's first message its own, longer bound").

Proposed summary:

> An attachment's first message may take as long as the watchdog's period; after it, five seconds of silence ends the
> catch-up.

Proposed detail:

> An attach waits behind upload data already sent to the host, so on a slow uplink its first message can be late
> although nothing is wrong. Accepted: an attach that was answered but never sends anything is retried only after that
> longer time.
>
> enforced_by: test:crates/farhelm-helm-client/src/terminal/tests/catch_up.rs::a_late_first_message_still_attaches,
> test:crates/farhelm-helm-client/src/terminal/tests/catch_up.rs::a_replay_that_goes_quiet_partway_ends_its_catch_up_on_what_arrived

**R-TRBNN**, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, PR 6. Follows from the outcome ("On this answer, close the
question and let the host's row show the deletion's progress"). `replaced-key-keeps-sandboxes.md` adds a sentence about
another refusal; either order works, and both additions stay.

Current summary:

> The host remove confirmation stays up through its request and shows the helm's refusal.

Proposed summary:

> The host remove confirmation stays up through its request and shows the helm's refusal; the helm's answer that the
> removal carries on is no refusal and closes it.

Current detail:

> The host remove confirmation is a fallible-answer question: it stays up through its request and shows the helm's
> refusal.

Proposed detail:

> The host remove confirmation is a fallible-answer question: it stays up through its request and shows the helm's
> refusal. When the helm answers at its reply bound that the removal carries on, the question closes, as R-GYPW2 allows
> for an answer that leaves the outcome open. The hosts list then shows a machine being deleted, and an SSH host's row
> keeps the helm's words. How a failure after that answer shows is R-A7P8K's.

Its test stays. Add
`test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_deletion_the_helm_answers_at_its_bound_closes_the_question`.

**R-HH78C**, `CONTRACT/environments-containers.md`, PR 6. Only the test's name in `enforced_by` follows its new name,
`retry_on_a_failed_deletion_deletes_again_and_a_late_answer_carries_on`.

**R-WG0C4**, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, PR 9. Follows from the outcome ("The finding lists four
ordering hazards to handle"). The summary stays.

Current detail:

> Beyond R-67TBP (Update all updates each available remote host, and each keeps its own result), each Update is the
> operation store's work under its host's key, so it goes on whatever view is open, and a failed plan or run cannot
> suppress another host's result.

Proposed detail:

> Beyond R-67TBP (Update all updates each available remote host, and each keeps its own result), each Update is the
> operation store's work under its host's key, so it goes on whatever view is open, and a failed plan or run cannot
> suppress another host's result.
>
> Update all has at most four planning requests waiting for their first answer and holds the other hosts' keys
> meanwhile, because the wait for one of the helm's four planning slots (R-WWEPC) counts against each request's reply
> bound: sent all at once, the last hosts could time out without having been checked. A sign-in question is a first
> answer, and the plan sent again after it (R-X5NMP) is not counted. Always update saves the preference only after each
> plan's first answer, because an automatic run started by the save could otherwise claim a host before the user's own
> request.

Its tests and `review` stay. Add `test:update/tests.rs::update_all_has_at_most_four_plans_without_a_first_answer` and
`test:status/tests.rs::always_update_saves_after_every_plans_first_answer`.

**R-B0TBS**, `crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md`, PR 9. Follows from the outcome (the fourth
hazard: "a Delete finished before the follow-up read").

Current summary:

> A Delete still out keeps the leftover-sandbox list busy; its answer never changes or rereads a new key's list.

Proposed summary:

> A Delete still out keeps the leftover-sandbox list busy; if the key changed meanwhile, its answer changes nothing in
> the new key's list and only has it read once more while a key is saved.

Current heading and detail:

> A Delete from a replaced key leaves the new list alone
>
> A Delete still out keeps the list busy until it answers, and its answer, refusal or success, neither changes the new
> key's list nor reads it again.

Proposed heading and detail:

> A Delete from a replaced key only rereads the new list
>
> A Delete still out keeps the list busy until it answers. If the key changed meanwhile, its answer, refusal or success,
> changes nothing in the new key's list and shows no words there. The list is then read once more if a key is saved.
>
> Why: the Delete and the list reads run beside each other, so the read that the key change started may have been
> answered before the Delete finished.
>
> enforced_by:
> test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_delete_answered_after_the_key_changed_only_rereads_the_new_list

**R-PCV5R**, same file, PR 9. Follows from R-B0TBS. The summary stays. In the detail's list, one entry changes.

Current:

> after every answer to a Delete asked under the current key;

Proposed:

> after every answer to a Delete, while a key is saved (R-B0TBS);

**Test lists only**, text unchanged. In `CONTRACT/host-operation-waits.md`, R-1QVQG gets PR 8's test that a query and
its list change are answered while an ordered save is held, and R-AHFM9 gets PR 9's test that a Rename on another host
is answered while one host's check is held.

New rules get their IDs from `scripts/spec-for new-id`.

### Concerns

- R-3BX7G (what another helm or supervisor sends or accepts): yes, PR 5 only. An updated supervisor accepts uploads in
  short pieces that it used to fail. No message, field or limit in the protocol changes. An older supervisor behaves as
  today.
- R-6D400 (running hosts, adoption, replay, snapshots): no.
- R-RDJKN (get.farhelm.io, farhelm.io, feedback): no.
- R-ZM4W8 (what survives a restart, stored data): no. PR 7 writes rows of the existing session cache in their existing
  format, and the next listing replaces them.
- R-QMPWJ (sessions from an older build): no.
- R-C5698 (installer, updater, release): no.
- Does an older or newer component see something else on the wire or in stored data? Only as for R-3BX7G. The app and
  its helm are one build, so PR 8 has no version to bridge.
- Does it survive a restart, and does a running session after an update still work? Yes. Nothing new is stored.
- Installer, updater, Mac bundle, release site? No.
- Command line that agents are taught, or what an agent sees in its terminal? Yes, PR 2: an agent's request to open a
  page through a tunnel fails after 10 seconds if the browser doesn't start, with a message that says so. PR 1: a
  request that is too large gets a reason, not a lost connection. PR 7: after a Stop, `farhelm agent sessions` lists the
  session as exited at once; its exit code and the note that it was stopped follow with the next listing.
- Outbound connection, credential flow, trust decision or destructive action? No new one. PR 6 changes only how a
  deletion that was already confirmed is reported. PR 9 keeps the Tensorlake key and setting that a check uses.
- A branch per agent or provider outside its place? No. PR 6 asks whether the removal deletes a machine, which the code
  already carries.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 0df157).
>
> ### What is done
>
> This plan makes one slow, silent or oversized thing stop breaking or blocking what is around it. For example, a slow
> host no longer holds up the filters above the session list. Checking, updating or uninstalling a host no longer holds
> up actions on other hosts, except starting, restarting or replacing a session, which stays unavailable meanwhile, as
> before. A browser that hangs while it opens a tunneled page holds up your other actions for at most 10 seconds.
> Farhelm also no longer calls a deletion refused or a stopped session running when it isn't. On 2026-12-24 you decided
> to fix all nine problems, and the plan follows that.
>
> All of it is built, in nine draft pull requests: [#6441](https://github.com/scode/farhelm/pull/6441/changes),
> [#6442](https://github.com/scode/farhelm/pull/6442/changes),
> [#6443](https://github.com/scode/farhelm/pull/6443/changes),
> [#6444](https://github.com/scode/farhelm/pull/6444/changes),
> [#6445](https://github.com/scode/farhelm/pull/6445/changes),
> [#6446](https://github.com/scode/farhelm/pull/6446/changes),
> [#6447](https://github.com/scode/farhelm/pull/6447/changes),
> [#6448](https://github.com/scode/farhelm/pull/6448/changes) and
> [#6449](https://github.com/scode/farhelm/pull/6449/changes). The tests of the changed parts pass, and the code reviews
> and the spec-compliance review are finished. The delivery report is written, except for the result of the review
> below.
>
> ### What is missing
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> This plan adds two sentences and moves one:
>
> - When you, or an agent, open a page through a tunnel and the browser hangs: "the default browser has not opened the
>   page within 10 seconds; the tunnel is open, and the page may still appear".
> - When something you start or send is too large for the connection to the host, for example a new checkout with one to
>   two megabytes of text in its options: "the request is too large to send to the host; nothing was sent".
> - When removing an SSH host takes longer than 20 seconds after you confirmed the question, its row now shows a
>   sentence that used to stand in the question, after "Couldn't remove this host:". The sentence itself is not new:
>   "removing the host did not finish within 20 seconds; the removal carries on, and the hosts list will show the
>   result". For a sandbox or container that text is gone, because its row shows the deletion.
>
> ### The question
>
> How should the wording review of these sentences be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `19e3583a7ce301d1b0999516f4fb3fa0f9ff84f8..69e2ae030ec784644154efe538812d28177327f4`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. The next
>    agent to take this plan applies the findings and delivers. This needs nothing from you while that machine is signed
>    in, and one sign-in to Antigravity otherwise.
> 2. **Accept the sentences as they are, for this plan only.** The next agent delivers the plan without the review, and
>    the report says so. The risk is a clumsy sentence in three rare cases, which can be changed later.
>
> If no machine is signed in and that can't change soon, take the second: the sentences are rarely seen, and they aren't
> worth holding back nine fixes. Two can be untrue in a narrow case: the tunnel may have been closed during the 10
> seconds, and an SSH host's row goes on saying that the removal carries on if it fails later. The report names both.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`19e3583a7ce3..69e2ae030ec7`, #6441 to #6449). Its findings follow in full. Treat them like the findings of a review
you ran yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the
review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Applying these findings needs no second wording review.
- The first and third findings correct the two sentences this plan named as untrue in a narrow case. The first settles
  its case. The third still says that the removal is in progress, which stays wrong on the row if the removal fails
  later. Leave that as the report describes it, since it needs more than words.
- The third finding says that the row shows the sentence alone, without "Couldn't remove this host:" before it. The plan
  says the opposite. Check in the app's code which is true, and correct the report, the changelog draft and any rule
  that has it wrong. Test the text as the row shows it.
- The second finding has no period at the end on purpose, because some callers add one. Test the composed text for a
  launch into a new checkout, for a failed new environment, and for a refusal shown alone.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/farhelm-helm/src/tunnels.rs:492` — Terminal and Antigravity (Farhelm) transcript tunnel notice
   (standalone alert in `crates/gui/farhelm-gui/src/terminal/tunnels.rs:667`) and `farhelm agent open-url` CLI stderr
   (`Error: <message>` after **Tunnel and open** is approved)
   - **Before**:
     `"the default browser has not opened the page within 10 seconds; the tunnel is open, and the page may still appear"`
   - **After**:
     `"The default browser didn't open the link within 10 seconds. Timing out doesn't close the tunnel, and the page may still appear."`
   - **Why**: Factual inaccuracy, lowercase standalone error, and semicolon-chained clauses
     (`.agents/user-facing-text-review.md` #3, #4, #6) — `state.tunnels.mutation` is released before the OS opener runs
     (`tunnels.rs:479`), so closing the tunnel, revoking consent in Settings, deleting/replacing the session, or
     removing the host during the 10-second wait makes `"the tunnel is open"` false when the timeout fires; also renders
     standalone in the tunnel alert with a lowercase lead and semicolon chain (no spec rule quotes this wording
     verbatim; relates to `R-WD0ER` and `R-FECK4`).

2. **Location**: `crates/farhelm-helm/src/client.rs:3120` — Session launcher (`Not launched. <message>`,
   `Restart error. <message>`, plus appended
   `". Nothing was created. Review the updated folder path and press Launch again."` or
   `". Environment <name> could not be removed: ..."`), session row/menu/header (standalone on Rename/Delete; prefixed
   `Stop: `, `Replace: `, `Restart: `, `Open tab: ` on other actions), tab close / checkout preview / Trash
   (standalone), and `farhelm agent` / `farhelm spawn` CLI stderr (`Error: <message>` or
   `Error: on host "<name>": <message>`)
   - **Before**: `"the request is too large to send to the host; nothing was sent"`
   - **After**: `"Farhelm didn't send this request because it's too large for the connection to the host"`
   - **Why**: Lowercase standalone and post-period text, semicolon-chained clauses, passive voice, and repeated
     `send`/`sent` (`.agents/user-facing-text-review.md` #3, #4) — appears standalone on Rename/Delete/tab close and
     after a period in `Not launched. <message>` / `Restart error. <message>`, while omitting a trailing period avoids
     `..` before callers that append `. Nothing was created...`
     (`crates/gui/farhelm-gui/src/launcher/view/checkout.rs:94`) or `. Environment ...`
     (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1390`) (no spec rule quotes this wording verbatim; relates
     to `(this plan's new rule)`).

3. **Location**: `crates/farhelm-helm/src/hosts.rs:1842` (surfaced onto the host row by
   `crates/gui/farhelm-gui/src/hosts/remove.rs:420-425` and `crates/gui/farhelm-gui/src/hosts.rs:1060-1071`) — Hosts
   panel SSH host row (`host-error-{id}`, standalone) and `Settings -> Containers -> Containers not on this helm`
   (`containers-delete-error`, standalone when deleting a leftover container that still has a host row)
   - **Before**:
     `"removing the host did not finish within {} seconds; the removal carries on, and the hosts list will show the result"`
   - **After**:
     `"Removing this host didn't finish within {} seconds. It's still in progress, and Hosts will show the result."`
   - **Why**: Lowercase standalone text, semicolon-chained clauses, stiff phrasing (`the removal carries on`), and UI
     name drift (`the hosts list` vs settled `Hosts`) (`.agents/user-facing-text-review.md` #1, #3, #4;
     `website/EDITORIAL_RULES.md`, "Vocabulary") — note that `"Couldn't remove this host:"` does not actually appear
     beside this string on the host row (`hosts/remove.rs:420-425` closes the confirmation dialog on 504 before
     `refused_line`, and `hosts.rs:1060-1071` renders `refusal.message` alone without a prefix), so the string now shows
     standalone on both surfaces (no spec rule quotes this wording verbatim; relates to `R-TRBNN`).
