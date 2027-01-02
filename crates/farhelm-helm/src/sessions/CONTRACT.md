+++
summary = "Session routes and per-session byte paths: owner routing with uniform refusal, create (managed checkouts, one-time initial prompt), Restart with, Replace, Delete, best-effort recording of mutation results, browse-directory; the terminal WebSocket relay, attachment uploads, file stat/download/save/open, and desktop loopback tunnel listeners with consent."
depends = ["crates/farhelm-common","crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/approvals","crates/farhelm-helm/src/client","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/store","crates/farhelm-helm/src/ui_channel","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/ntfy"]
wire_depends = ["crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep"]
implements = ["session-creation","sessions-lifecycle","sessions-restart","sessions-delete","destructive-consent","checkouts","terminal-core","attachments","file-links","open-url-and-tunnels","session-identity","host-operation-waits","session-list","notifications-notices","session-view","environments-sandbox-sessions","session-status-row","helm-connection","direct-agents","notifications-alerts","harness-codex","harness-claude","harness-cursor","harness-grok","agent-integration","launcher-flow","launch-agent-options","environments-containers","agent-cli-core","agent-cli-launch","agent-cli-environments","agent-cli-approvals","durability-and-upgrades","security"]
implements_rules = ["R-H3RQE","R-XTWEW","R-655AB","R-S3KCS","R-SD8RV","R-9AFPY","R-JWFRY","R-NEN0F","R-1TMAS","R-W9PAV","R-PEVNX","R-H4WEE","R-9BKQW","R-Z6GFB","R-A2RY0","R-WJ1HG"]
mixed = ["crates/farhelm-helm/src/sessions"]

[[owns]]
path = "crates/farhelm-helm/src/downloads.rs"
tag = "move"
reason = "(from session_io) file stat, download, save and open"

[[owns]]
path = "crates/farhelm-helm/src/sessions_tests.rs"
tag = "move"
reason = "session route tests (14k lines); belongs in src/sessions/"

[[owns]]
path = "crates/farhelm-helm/src/sessions.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/terminal.rs"
tag = "move"
reason = "(from session_io) terminal WebSocket relay"

[[owns]]
path = "crates/farhelm-helm/src/tunnels.rs"
tag = "move"
reason = "(from session_io) desktop loopback tunnel listeners with session lifetime"

[[owns]]
path = "crates/farhelm-helm/src/uploads.rs"
tag = "move"
reason = "(from session_io) attachment upload relay"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the helm's session HTTP surface (lifecycle, Replace, files, terminal relay, tunnels) is about fifty consumer rules; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "56 rule summaries come to 11.4 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# The helm's session routes

What callers of the helm's per-session HTTP routes and byte paths may rely on: the GUI and the desktop app, the
`farhelm` CLI, and agent requests the helm turns into session operations. The routes are in
`crates/farhelm-helm/src/sessions.rs`, with the terminal relay, file transfers and tunnels in their own files beside it.
The merged list and the viewer marks are the session list module's.

## Summary

**Waiting on the host**

- R-JEEEJ: Rename, ordinary Delete, plain Stop, Restart, Replace, ordinary create, New terminal, closing a terminal tab
  and a live permission change wait at most 20 s for the host, then reply 504 with `HelmMarker::HostReplyBound` while
  the helm keeps waiting. An ordinary create, Replace's included, whose answer is lost or unusable after it was sent
  gets 504 without the marker. That request has ended, though a session may still start. A sent Restart with a lost or
  unusable answer before the bound gets 500 with `HelmMarker::RestartUnconfirmed`.
- R-06PFW: The launcher's host reads (Browse, its folder check, checkout preview) stop waiting at the same bound and
  drop the read; the host's own operation may run on.
- R-C5P91: Require a bounded `InspectResumeGoal` reply before resuming Codex (Farhelm). For agent requests, authorize
  the command before inspection. Active or unknown needs separate explicit consent. At dispatch check every reply, even
  inactive, against the connection, thread and applicable proposed and stored launches (bindings in detail). The
  supervisor rechecks capture, launch and goal before stopping and before resuming. Bulk Restart requires a fresh
  inactive result at the session's turn. Otherwise skip it and point to individual Restart.
- R-KG1D7: Trash routes are bounded the same way: a listing drops its read; a delete replies the host timed out while
  cleanup runs on (late answers in detail).
- R-Z7VB7: The helm bounds its wait for a trash delete at the same 20 seconds as other host commands, and supervisors of
  its protocol answer once folders are moved aside.

**Routing**

- R-85V5V: An operation on a session whose host is in any non-connected state is refused with the state named and
  nothing queued (except session detail, R-SCV1R).
- R-RQXKQ: Create takes the target host in the body (default: the local row) and refuses a non-connected host as a
  precondition failure.
- R-SCV1R: Session detail of a non-connected host is served stale from the cache; a reachable host's detail is always
  fetched live.

**Recording results**

- R-86HKJ: Every mutation whose result changes what the helm has recorded records it before answering: create seeds,
  Restart and Rename store the newest known launch. From an older launch of a different agent keep only the session's
  recency maxima and a Rename's title. Rename updates the title, keeps the same agent's status loss (R-PR742) and
  same-run warnings, and requests an immediate check with retries (R-611TM). Withhold disputed launch defaults
  (R-YXP5M). Stop turns a recorded live status into Exited and removes the closed tabs only for the agent its reply
  identifies. Opening or closing a tab stores the changed tab list, a live permission change adds only the warnings its
  reply proves, delete forgets the row. On overlap keep same-run warnings, withhold conflicting positive evidence and
  request a fresh listing (ordering and deferred fields in detail).
- R-TD4PH: Recording a mutation's result is best effort and can never fail the mutation.
- R-NH71F: Another entry's equal session suffix cannot refuse or redirect a create; output is qualified with the
  operation's own claim.

**Create, Restart, Stop, Delete and trash**

- R-Y7NHS: Before routing Restart with, the helm composes the choices against its catalog or checks a command launch.
  Invalid choices get a 400. A missing custom agent registration alone gets a 404 marked `RestartRegistrationMissing`.
  Neither refusal reaches the supervisor.
- R-33B77: The final create dispatch reads hook-setup consent from the resolved launch kind; Restart sends both choices
  and the supervisor uses only the session's own kind's.
- R-F2SRF: An agent-requested fresh checkout keeps the trust choice shown on its approval card through dispatch and any
  environment startup. Revocation can still refuse Claude (Farhelm) (R-MGFDA).
- R-MGFDA: Claude (Farhelm) requires a local or ordinary SSH host running Linux x86-64 or macOS on Apple silicon.
  Require current enablement and Claude folder trust before approval, before stopping a session and before launch,
  including retries, Restart and Replace. Never upgrade a card. Require the current destination hello and read both
  switches together. Distinguish unreadable settings from disabled ones. Check the retained launch before a recovery
  card and again before recovery.
- R-B2QVC: Plain HTTP Stop refuses ineligible session-owned hosts with 409 after routing checks (R-WC0FH). All three
  Stop routes default to protecting tabs and allowing agent stop, and reject ended-agent plus failed-run together.
  Grouped Stop and suspend checks every request before the first Stop. Desktop sends explicit tab, exit and work guards
  and pins failed runs on non-ended direct Errors.
- R-HHW48: The ordinary Delete of one session rejects `force_damaged_records=true` beside any liveness flag,
  `failed_run` or environment-Delete flag with 400 before routing or denying approvals. Only this route turns a timely
  `DeleteNeedsUnconditional` or `DeleteNeedsForce` reply into an override marker, and only for stronger consent.
- R-CJASV: The session Delete reply includes `archived: true` only when its last-reference teardown moved a checkout.
  For a Delete that leaves the host in place, the app gets `notice_id` exactly when the cleanup notice was saved, and
  `notice_paths` whenever the supervisor listed a left-behind folder path within R-068V0's limits, saved or not. A
  sealed Delete gives the app neither field. An agent gets neither field, though the notice text can name the folders.
  Other replies keep their JSON shapes.
- R-P28Q5: The helm routes each trash request to one connected supervisor after checking host incarnation, and keeps no
  archive listing cache.
- R-58387: A managed-checkout create retried under a known intent key reconciles its original snapshot before reading
  current configuration or compiling the launch, except for agent retry checks and R-MGFDA (detail). Other keyed creates
  are judged by what they resolve to now (R-WS66A).
- R-Z29RZ: The helm's fresh-create request identity is `github_create_request_v2`, so a lost-reply fresh-checkout retry
  across the launch-kinds upgrade is refused as a different request.

**Replace and Replace with**

- R-FG7RX: If Replace's create returns the source row itself (an idempotency replay), the route refuses with `Conflict`
  before any bookkeeping.
- R-WBB7X: If Delete fails after Replace creates, say that the new session started and tell the user what to do about
  the original, in words that hold on its row, in the launcher and in the notices bell. Log both full session IDs and
  show neither in the app. An agent's reply names both. A refused or unsent Delete leaves both. After a lost or unclear
  reply, say that the original's removal is unconfirmed. Tell the user to delete it only if it is still listed once the
  host is connected. Never roll back creation or claim success. A supervisor's answer that the original no longer exists
  is no failure: Replace succeeds. A failure the helm reports after the replacement exists, a failed copy of the
  source's group, pin or mute included, carries the helm-only marker saying so; a host timeout does not (R-JEEEJ).
- R-APG16: A Replace's reply to the app carries its source Delete's notice, shown wherever that Delete's result is, with
  `delete_notice_id` when that notice was saved in the notices bell and `delete_notice_paths` whenever that Delete
  listed a left-behind folder path within R-068V0's limits, saved or not. An agent's reply carries only the notice's
  text (R-CJASV).
- R-43TD4: Replace with uses the replace endpoint's optional `with` (a whole `CreateReq`, resolved like a create body);
  absent, it is exactly plain Replace. An agent's Replace uses the same operation with the already resolved launch its
  card showed (R-6CE4M).
- R-P845M: A `with.github_checkout` is refused with `InvalidRequest` before routing.
- R-ENS24: A `with.host` other than the source's host (per the route's claim), or a stale `with.expected_incarnation`,
  is refused with `Conflict` before create or delete runs.
- R-VG5KV: A `with.cwd` not textually identical to the source's live `cwd` is refused with `Conflict`; no path
  normalization.
- R-1WES3: If a caller sends `intent_key` both on the replace body and inside `with`, they must agree; differing keys
  are refused with 400.
- R-2ET33: The helm compiles the guarded replacement with the destination's workspace trust policy and records no launch
  history or remembered default from it, since its settings come from a listed session.

**Browse**

- R-EF62Q: Browsing is one authenticated, incarnation-guarded request the helm routes to the chosen supervisor, which
  returns only a sorted, bounded listing of immediate child directories with any skipped-name warning (R-4KYS3). Neither
  the helm nor the client reads the target filesystem.
- R-A280D: `POST /api/browse-directory` with `membership_only` returns only the canonical cwd from the supervisor
  membership check, skipping listing and folder-history refinement.
- R-9K7JW: Both browse modes check the supplied connection incarnation before dispatch and pass the supervisor's refusal
  words back through the ordinary HTTP error path.

**The terminal relay**

- R-4DZA6: The helm relays one grid or direct-agent message per data frame unchanged and in order, reading of an input
  message only its kind and mouse fields (R-QFDQ8), admitting outbound frames to 1 MiB, 4,096 frames and 16 MiB per
  attachment; client messages over 64 KiB end the attachment. When the attach reply names an agent instance, the helm
  sends that ID before any replay.
- R-9Z1BY: The helm, not the client, pauses the supervisor: `PauseOutput` at 2 MiB or 512 queued messages,
  `ResumeOutput` at 1.5 MiB and 384; client pause and resume are ignored.
- R-G31KT: A paused grid or direct-agent stream is sent nothing, history included, until resumed, then what it owes;
  pausing costs screen frames, never output or the agent's events (refusals of the viewer's own input are bounded:
  R-1RGP7), and a direct-agent viewer the pause leaves more than the runtime's backlog behind is detached to reattach
  for a fresh snapshot (R-ZE9PQ).
- R-M6373: The helm reports a tab attach refused as `NotFound` as `tab_closed`; the agent terminal's `NotFound` stays
  `other`.

**Session files**

- R-PAHYP: The helm exposes authenticated `POST /api/sessions/{id}/files/stat` and `/files/download`; the GPUI app calls
  them as plain HTTP, never UI channel commands.
- R-5ZBG8: Stat, download and attachments use session-owner routing behind the device-credential layer and answer no
  preflight.
- R-Y217D: An upload refused by the helm's upload route before its whole body has arrived still delivers the refusal,
  with its status, words and not-published mark, whatever the upload's size. The helm answers at once and discards the
  rest until the body ends or a minute passes without a byte, keeping neither the upload open on the host nor the host
  awake. The client stops sending once it has the answer.
- R-6D2GZ: Stat returns the host display name with the resolved path, size and typed status.
- R-2G1PC: A relayed download reopens the file independently and streams an octet body with no opening Content-Length
  promise.
- R-ESSR9: A `save_to_downloads` request stages in the desktop's Downloads filesystem, privately where that filesystem
  has file permissions, and publishes only after successful EOF. Once the host has opened the file, the helm answers 200
  with a stream of events. Only the last event says whether the file was saved. An error waits for a cleanup attempt and
  uses the ordinary refusal's status and words (R-CMWST).
- R-SH24Q: Saves never overwrite a file that was there before them, and a save's contents appear whole: `report.pdf`,
  `report (1).pdf`, and so on, keeping the final extension. Without hard links, or on a Mac drive that keeps the
  download mark in a separate file, the name first appears as an empty file (detail, with one accepted gap).
- R-KE4A4: A failed or cancelled save cleans its staging directory and publishes no partial file.
- R-4AXJE: A helm given no Downloads directory refuses save mode; there is no server flag or fallback.
- R-B22TF: The desktop injects a file opener: macOS `open` with the path as one argument, Linux GIO without waiting;
  neither uses a shell.
- R-20RCH: An `open: true` download must also request `save_to_downloads` and have that capability, or it is refused
  before routing.
- R-WS0GA: After saving, the helm opens only if the final extension is on the shared list (case-insensitive); NULL means
  the default, empty opens nothing, malformed fails closed.
- R-NQW57: A successful save always reports its path, with `opened` and any `open_error`; opening never turns a save
  into a failure.
- R-JVN9Q: Stat includes `can_open` only when the helm has a native opener, judged from the same list.
- R-31V1J: Opening is an authenticated desktop-helm capability any device-credential holder may request; no Downloads
  directory means no capability.

**Tunnels**

- R-05VEM: Successful session deletion or replacement closes its tunnel listeners and relays (failed deletion keeps
  them), also when the answer comes late or only a complete session list from the host shows the session gone. Shutdown
  closes them before host connections.
- R-6VNWV: Tunnel consent is `preferences.tunnel_consent` (nullable); only true authorizes publishing a tunnel.
- R-YMWAA: Revoking consent (false or null) closes all tunnel listeners and relays before replying, in an owned task; a
  failed database write keeps prior consent and resources.
- R-056D0: No tunnel URL or opener diagnostic is logged; the tunnel listener has no authentication beyond its loopback
  bind.
- R-GR4N4: An agent's tunnel approval carries its requesting host and connection; the manager requires them to match the
  listener's exact owner and client snapshot.
- R-VZT7S: The native route (a Cmd-click in a terminal or a directly integrated agent's transcript, or Tunnel and open
  in a transcript label's menu) is the user's direct selection and has no agent-origin restriction.

## Rules

### R-JEEEJ: The host reply bound

The bound is `HOST_REPLY_BOUND` in `crates/farhelm-helm/src/sessions.rs`. A caller watching for a reply, as the GUI's
watchdog does, must wait longer than that. A create that was never sent does not get this status. A new environment's
launch reports through its run instead (R-0NTQR).

Only the helm's own deadline sets `HelmMarker::HostReplyBound`, never a supervisor's timeout. The message says the helm
is still waiting for the host's answer and points to Notifications for late problems (R-W9SPS). A live permission change
points to Permissions instead, since the session shows the outcome there, and only logs a late failure. A create whose
answer was lost has ended, a Replace's included, and carries no such marker, so the app can tell the two apart
(R-WCVME). An environment session's Delete, a whole-environment Delete, Suspend and Resume answer at the same bound
without this marker (R-6EA17, R-BN33Z). Stop and suspend has its own (R-F4FQM).

For Restart, only loss of a usable answer to the mutating request before the bound gets `RestartUnconfirmed` with
Internal. A failed preliminary read gets no such marker. An explicit supervisor timeout is a definite failure.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::lifecycle_routes_answer_504_when_the_host_never_answers,
test:crates/farhelm-helm/src/sessions_tests.rs::only_a_dispatched_restart_without_a_usable_reply_is_unconfirmed,
test:crates/farhelm-helm/src/sessions_tests.rs::an_unsent_restart_and_a_bare_transport_error_have_no_restart_marker,
test:crates/farhelm-helm/src/ui_channel_tests.rs::launcher_routes_answer_within_the_bound_when_the_host_never_answers,
test:crates/farhelm-helm/src/ui_channel_tests.rs::stalled_tab_requests_reply_before_the_ui_watchdog,
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands,
test:crates/farhelm-helm/src/agent_requests.rs::a_whole_environment_delete_answers_at_the_bound_and_carries_on,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_answers_at_the_reply_bound_and_suspends_after,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_waiting_for_a_create_answers_at_the_reply_bound_and_finishes_after,
test:crates/farhelm-helm/src/sessions_tests.rs::a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows,
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::timely_session_problems_stay_in_the_reply,
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_reply_bound_answers_a_slow_host_with_a_timeout_and_keeps_the_work,
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_that_lost_its_answer_may_still_start,
test:crates/farhelm-helm/src/sessions_tests.rs::only_a_create_that_was_sent_may_still_start,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::container_launch_uncertainty_requires_both_a_lost_create_and_failed_cleanup,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_or_replace_failure_reaches_the_feed

### R-06PFW: Launcher host reads are bounded

The read is dropped since nothing is left to finish. The host's own operation may still run as long as the product's
slow-host rules allow.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::launcher_routes_answer_within_the_bound_when_the_host_never_answers

### R-C5P91: Inspecting a goal before resume

`POST /api/inspect-resume-goal` is a cancellable read. It takes the named create request (also for Replace with) or the
full session reference and Restart request (including Restart with). Resolve the launch edits and workspace trust as for
dispatch. Agent requests use the same supervisor read after command authorization and before asking about the goal
(R-Q6W9B).

Wait at most `HOST_REPLY_BOUND` for `InspectResumeGoal` (R-06PFW). The supervisor can identify a captured root but
report its goal as unknown. That needs the same explicit consent as an active goal, even with Skip session confirmations
on. Without an inspection reply there's no verified target to ask about. Refuse the attempt.

`ResumeGoalInspection` binds the thread ID, goal state (including the active goal's fingerprint), proposed launch and,
for Restart, stored launch to the host row, entry UUID, installation identity and connection incarnation. Require the
result back even for an inactive goal. Check it against the route, launch and any named selector at dispatch. Never take
a command to run from the inspection. Launch admission, including the YOLO check, still applies. The supervisor rechecks
the capture, launch and goal before stopping or resuming.

For marked Restart/Replace inspect each such Restart at its turn. An active or unknown goal or a failed read leaves the
session out, with a message pointing to Restart on that session alone. Never substitute Replace (R-CH7N8).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_goal_answer_cannot_follow_a_retarget_or_an_edit,
test:crates/farhelm-helm/src/sessions_tests.rs::a_bulk_restart_needs_a_positive_inactive_reading, review

### R-KG1D7: Trash routes are bounded

The bound stands in place of an accepted form for trash deletion. A late answer that accepted a checkout advances the
host's Trash epoch, so the Trash button and dialog read the host again. A listing still queued behind such a cleanup
when the bound passes says that, not that the host timed out. A supervisor of the helm's protocol moves the selected
folders aside and answers without waiting for their removal, so only a hung host meets the bound.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows,
test:crates/farhelm-helm/src/sessions_tests.rs::a_trash_listing_on_a_host_that_never_answers_replies_at_the_bound,
review

### R-Z7VB7: The trash delete's wait

The helm bounds its wait for a trash delete's answer as it does for other host commands: at most 20 seconds (R-JEEEJ,
`HOST_REPLY_BOUND`). It only talks to supervisors of its own protocol, and those answer once the folders are moved
aside.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows,
review

### R-85V5V: Non-connected hosts refuse uniformly

Beyond R-5Z5D9 (an operation on a session whose host is not connected is refused): unreachable is not special-cased; a
version-skewed, identity-mismatched, duplicate or retired host refuses identically. Session detail is the one exception
(R-SCV1R).

Why: a caller that handled four of six states would silently mishandle the rest.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::every_non_connected_state_refuses_a_session_operation_naming_itself,
test:crates/farhelm-helm/src/sessions_tests.rs::a_stop_refused_on_a_down_host_is_not_delivered_when_it_returns

### R-RQXKQ: The create target

The local default is the tail of the product's own creation default. The helm checks the connection named by both the
initial request and its retry against the routed claim, for Create, Replace with and Restart with (R-ZAP3G).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_defaults_to_the_local_host_and_honors_an_explicit_one,
test:crates/farhelm-helm/src/sessions_tests.rs::creating_on_a_non_connected_host_is_refused_with_no_session

### R-SCV1R: Stale detail

Beyond R-08DR0 (a stale session's metadata stays available beside the card naming the cause): the cached detail is
marked stale. The cache exists for the stale list, not as a general serving layer.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_stale_sessions_detail_is_served_from_the_cache_and_marked_stale

### R-86HKJ: Mutations record before answering

Stop updates only a row for the agent in the reply (R-NBMWX). Clear only that agent's blocked mark, independently of the
cached row. A replacement can report before the listing catches up.

Stop and opening or closing a tab get no `SessionInfo` back, so the helm edits its recorded row with only what the reply
proves. The rest waits for the next listing, among it the exit code, the stop annotation (R-ZKTPS), the tabs when Stop's
reply carries a cleanup notice, and any status that was not live. An Error keeps its `agent_ended` (R-CF6Z6) and an
Unknown stays (R-PR742), because an ended status weakens Delete's question. Until then a stopped session reads as an
exit with an unknown code. A permission change's reply can be older than a listing, so it never makes the recorded
evidence safer. The next listing can. A listing or another mutation can also overtake a create, Rename or Restart.
Record the mutation without losing warnings for the same run, including terminal screen observations. Use the launch
number even before the first mode reading. Discard an older launch's settings and permission evidence. Keep a Rename's
title and both recency maxima (R-TA3J8) regardless of launch order. Those belong to the session. Keep authoritative loss
with its own flags (R-PR742) regardless of launch order only for the same agent. A permission reply may advance direct
evidence before the corresponding command arrives. Its generation orders warnings independently of launch settings. A
terminal observation never establishes direct permission evidence. Missing or conflicting evidence cannot establish
Guarded.

If older records disagree about the launch and cannot be ordered, mark the launch disputed in either cache and request a
fresh listing. Keep the highest known launch number with the dispute. A replay may see different settings before and
after an aborted Restart with at the same number. An unnumbered cached launch can also disagree with restored backup
settings (R-6BT3F). Withhold disputed defaults (R-YXP5M) until the check or a later confirmed launch resolves them. Keep
status loss separately (R-PR742). Check promptly after recording Rename and retry unsuccessful checks (R-611TM).

Why: the merged list and owner lookup are served from those records; a mutation that recorded nothing would leave the
list contradicting the answer the caller just got.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_session_created_here_is_routable_before_any_refresh,
test:crates/farhelm-helm/src/sessions_tests.rs::a_session_created_on_an_identity_less_host_is_routable_at_once,
test:crates/farhelm-helm/src/sessions_tests.rs::stop_and_tab_changes_are_listed_before_their_replies,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_open_after_disconnect_lists_the_tab_and_advances_its_number,
test:crates/farhelm-helm/src/sessions_tests.rs::a_stop_records_only_what_its_reply_proves,
test:crates/farhelm-helm/src/sessions_tests.rs::stop_reply_leaves_the_replacement_running_and_blocked,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_permission_reply_survives_an_older_refresh,
test:crates/farhelm-helm/src/manager.rs::a_late_rename_keeps_newer_permission_warnings,
test:crates/farhelm-helm/src/session_cache.rs::rename_keeps_launch_warnings_separate_from_observations,
test:crates/farhelm-helm/src/session_cache.rs::a_numbered_restart_resolves_older_launch_disagreements,
test:crates/farhelm-helm/src/session_cache.rs::rename_requires_matching_direct_evidence_and_keeps_each_warning,
test:crates/farhelm-helm/src/sessions_tests.rs::rename_keeps_permission_warnings_from_either_side_until_restart,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_rename_keeps_the_launch_from_restart_with,
test:crates/farhelm-helm/src/sessions_tests.rs::an_older_rename_can_still_report_authoritative_loss, review

### R-TD4PH: Recording is best effort

Why: the operation succeeded, and reporting a success as a failure is the one outcome the product's creation contract
rules out.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_succeeds_even_when_clearing_the_seen_row_fails,
test:crates/farhelm-helm/src/sessions_tests.rs::a_stop_that_cannot_be_recorded_still_succeeds, review

### R-NH71F: Creates are qualified by their own claim

Output is always qualified with the operation's own immutable claim, including on identity-less and
reply-then-disconnect paths.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_create_with_another_entries_suffix_returns_its_own_prefix

### R-Y7NHS: Restart with is resolved at the helm

The REST body names one of `with` (choices) or `with_command`. Attached-session relay calls omit it.

If the registration disappeared after the launcher checked it, the marker lets the launcher offer the same Settings
button for the submitted ID (R-H4WEE, R-9BKQW). Another 404, even one with the same message from the supervisor, says
nothing about the helm's catalog.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::restart_with_an_invalid_selection_is_a_400_and_never_reaches_the_supervisor,
test:crates/farhelm-helm/src/sessions_tests.rs::restart_with_a_command_launch_forwards_it_and_refuses_bad_shapes,
test:crates/farhelm-helm/src/sessions_tests.rs::restart_with_marks_only_a_missing_custom_registration

### R-33B77: Hook-setup consent on create and Restart

The create dispatch reads the setting for the resolved launch kind, including starts from a retained launch, an agent
request, or a new environment. On Restart and Restart with the helm sends both choices; the supervisor uses the one for
the session's own agent kind under its lifecycle claim. An existing session thus uses current consent when it starts
again, even if its cached launch is unreadable.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::hook_setup_consent_reaches_creates_restarts_and_replacements

### R-F2SRF: The approved trust choice is kept

The workspace-trust choice of the selected launch, as shown on the approval card, is carried unchanged from the card
through dispatch, including any environment startup before the create runs. Later re-reads (of Settings, for example)
must not replace it. A refusal under R-MGFDA leaves the approved selection unchanged.

enforced_by: review

### R-MGFDA: Claude consent at dispatch

Require the destination supervisor's current hello to report platform support before approval and again before launch.
The helm's own platform and an earlier connection cannot establish support. The supervisor still checks at launch.

Reject recipes before provisioning, including when the caller is an agent. A persistent sandbox is still a sandbox. Read
both switches together so two successive saves cannot appear to grant both when neither snapshot did. Distinguish an
unreadable policy from a disabled switch. Check before stopping an existing session. Revocation leaves running sessions
and reattachment alone. For an agent's pending checkout, check the retained launch before a wrapper card and recheck
current policy before recovery. The template may now name a different agent.

enforced_by: test:crates/farhelm-helm/src/launches.rs::claude_admission_rechecks_both_switches,
test:crates/farhelm-helm/src/agent_requests.rs::claude_restart_requires_destination_support_before_approval,
test:crates/farhelm-helm/src/sessions_tests.rs::claude_restart_binds_the_saved_launch_and_checks_current_consent,
test:crates/farhelm-helm/src/agent_requests.rs::checkout_recovery_rechecks_claude_trust_after_wrapper_approval, review

### R-B2QVC: Stop's guards at the HTTP edge

The plain Stop route checks the registered host against R-WC0FH. Routing refusals take precedence, including 404 for an
unknown session and the state-specific 409 for a disconnected host (R-85V5V). Ordinary hosts, standalone sandboxes and
Podman containers keep plain Stop. The check leaves `do_stop_session` and `farhelm agent stop` unchanged.

Plain Stop allows a missing body. Single-session Stop and suspend takes a JSON Stop request. Grouped Stop and suspend
(`POST /api/hosts/{id}/stop-and-suspend`) requires a `SessionStopRequest` for each target (R-RTG00). In all three cases
the default allows stopping the agent and protects open tabs. Requiring both an ended agent and a failed run is invalid.
In a group, one such request refuses the whole group before the first Stop (R-H0WDZ).

The desktop app sends all three flags explicitly. The helm forwards each session's `refuse_if_working` unchanged to the
supervisor (R-399SH), even when the user agreed to close tabs. An omitted work check defaults to false. An approved
agent Stop already has permission to stop work.

A direct Error whose listing does not show `agent_ended` also sends `failed_run` (R-399SH). One whose listing shows it
sends `refuse_if_agent_running: true` and no `failed_run`, as for any ended agent. `SessionStopOutcome` carries an
optional notice and is an empty object when cleanup was complete.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::stop_session_happy_path_returns_200_with_empty_object_body,
test:crates/farhelm-helm/src/sessions_tests.rs::plain_http_stop_refuses_only_the_session_owned_sandbox,
test:crates/farhelm-helm/src/sessions_tests.rs::plain_stop_routing_refusals_precede_the_sandbox_policy,
test:crates/farhelm-helm/src/sessions_tests.rs::plain_stop_requires_a_known_provider_on_a_session_owned_host,
test:crates/farhelm-helm/src/sessions_tests.rs::stop_session_forwards_tab_guard_and_cleanup_notice,
test:crates/farhelm-helm/src/sessions_tests.rs::stop_forwards_the_failed_run_and_the_tab_guard_together,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_checks_every_target_before_stopping_any,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_continues_after_failure_and_reports_each_result

### R-HHW48: When Delete can ask for stronger consent

The 400 comes before routing and before pending approvals are denied. A forced Delete takes the same teardown path as
any other (R-D3VHJ). The unconditional marker is left out when the request was already unconditional, forced included,
and the force marker when it was already forced. Only a refusal answered within the reply bound (R-JEEEJ) carries a
marker. A later one reaches the notices bell without it (R-068V0), and the next Delete can ask again. Replace, an
agent's Delete and environment Delete never force and never carry a marker. They answer 409, or a plain conflict for an
agent. An environment session's refusal points at deleting the whole environment.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mixed_force_delete_leaves_approvals_alone_before_routing,
test:crates/farhelm-helm/src/sessions_tests.rs::standalone_delete_only_offers_stronger_consent,
test:crates/farhelm-helm/src/sessions_tests.rs::environment_delete_points_to_hosts_instead_of_offering_force,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_reports_override_refusals_as_conflicts,
test:crates/farhelm-helm/src/agent_requests.rs::a_guarded_environment_delete_is_refused_before_anything_is_asked,
test:crates/farhelm-helm/src/sessions_tests.rs::replace_and_stop_never_offer_a_delete_override,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_or_replace_failure_reaches_the_feed

### R-CJASV: Additive facts on the Delete reply

Bare successes keep their existing JSON shape. A cleanup notice that could not be saved is sent without `notice_id` but
still with its `notice_paths` (R-TD4PH). An agent's Delete reply never carries the ID or `notice_paths`, although it
uses the same type; the notice's own words name the folders. The app uses the ID to mark the saved notice read when the
user dismisses the inline one (R-74JV4).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_happy_path_returns_200_with_the_archive_fact,
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_passes_the_supervisors_notice_to_the_caller,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_preserves_the_card_guard_and_checkout_notice

### R-P28Q5: Trash routing

The incarnation checked is the observed host incarnation, before dispatch.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::checkout_trash_routes_pass_host_results_and_fence_stale_deletion

### R-58387: Managed-checkout retries reconcile their original snapshot

Beyond R-M0BRM (configuration changes affect new attempts, not an accepted attempt or its retries): a managed-checkout
create's known key is looked up before anything that could have changed since the first attempt, so current settings can
neither refuse nor reshape a retry of an accepted create except for the following checks. R-MGFDA can refuse a Claude
(Farhelm) start without changing the original checkout snapshot. An agent's request must first still resolve (R-WAKXR)
and today's launch pass the YOLO rule (R-ND66R), and an interrupted attempt's original launch is checked again before it
goes on (R-811C1). Any other keyed create compiles its launch from what the request resolves to now before the
supervisor sees the key, so its retry can be refused (R-9XRNS, R-WS66A, R-WAKXR).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::fresh_rest_reconciliation_precedes_mutable_resolution_and_binds_installation,
review

### R-Z29RZ: The fresh-create request identity

The identity moved to version 2 with launch kinds (protocol 39). A reservation made before then holds a version 1
identity, so a retry crossing the upgrade never matches it and is refused rather than launched twice.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_command_launch_request_identity_is_pinned, review

### R-FG7RX: Replace refuses its own source back

The create half carries the same idempotency-replay veto the agent Clone path (`clone_for_agent`) gives its own create.
A same-host replace with no overrides can reconstruct the source's own creation fingerprint, so a caller reusing the
source's key would otherwise receive the source row back as the "replacement" and then delete the session it was just
handed.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_reply_that_replays_the_source_id_is_refused_before_any_delete

### R-WBB7X: A delete failing after Replace's create

Under R-5ET5A the reply says that the new session started and what is known of the original. An explicit supervisor
refusal other than not-found, or a delete that never reached the wire, means the original was not removed. The reply
says so, gives the reason and tells the user to delete the original.

If the delete reached the wire but the client got no usable answer, the supervisor may have completed it. The reply says
that the new session started and that the removal is unconfirmed. It tells the user to delete the original only if it is
still listed once the host is connected. An answer the client cannot interpret can leave the connection up, so the words
do not claim that contact was lost.

Both messages call the source the original, older session and never "this session", because they also show in the
launcher and in the notices bell. In the app they show no session ID. The helm logs both full IDs. An agent's reply
names both.

Neither outcome rolls the create back (killing an agent the caller just asked for) or claims success (hiding a session
or an uncertainty the caller needs to see). The supervisor's own not-found answer means that the source went by another
route, on any kind of host. Nothing is left to remove, so Replace succeeds and forgets the source. The replacement keeps
the source's group, pin and mute all the same (R-GBQAC).

The marker comes from the helm's own typed error, never from a supervisor's words (R-K9Q1A). The reply bound covers the
create and the removal together, so a slow removal can end the wait after the replacement exists: that reply is the
ordinary host timeout, and a missing marker is no proof that there is no replacement.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_delete_failure_after_a_successful_create_explains_cleanup_and_leaves_both_rows,
test:crates/farhelm-helm/src/sessions_tests.rs::partial_replace_messages_identify_the_original_without_ids,
test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_reports_partial_outcomes,
test:crates/farhelm-helm/src/sessions_tests.rs::late_replace_reports_unconfirmed_removal_without_ids,
test:crates/farhelm-helm/src/sessions_tests.rs::a_delete_lost_after_the_supervisor_applied_it_reports_an_unknown_outcome,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_that_could_not_copy_the_viewer_state_says_the_replacement_exists,
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_refusal_leaves_the_source_listed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_whose_original_is_gone_by_its_removal_succeeds, review

### R-APG16: Replace carries the Delete's notice

Beyond R-74JV4: the replacement starts in the source's folder and normally keeps the checkout referenced, but the notice
is the Delete's own answer. It is saved, and its ID omitted when saving fails, as for a Delete (R-CJASV). An agent's
reply carries only the notice's text (R-CJASV).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_reply_carries_the_source_deletes_notice,
test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_keeps_the_guard_and_saves_only_relevant_notices, review

### R-43TD4: Replace with reuses the replace endpoint

Beyond R-FZD2N (Replace with creates then deletes the source under exactly Replace's contract): `ReplaceReq`'s `with`
field is the type an ordinary create's body decodes into, not a second route or a second override type. When present,
its title, dimensions and mode selector are resolved exactly as an ordinary create's body is (including that body's own
mutual-exclusivity refusals) and used in place of the source's live row; when absent, behavior is byte-for-byte
unqualified Replace.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_override_keeps_the_source_folder_and_removes_the_source,
test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_keeps_the_guard_and_saves_only_relevant_notices,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_body_shape_problem_is_refused_before_routing

### R-P845M: No new managed checkout on Replace with

Why: a replacement never starts in a new managed checkout.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_body_naming_a_managed_checkout_is_refused_before_routing

### R-ENS24: Replace with stays on the source's host

The comparison uses the claim the route's owner lookup resolved for the source, not a fresh registry read. It is the
same refusal shape an ordinary create gets for a stale incarnation, applied to `with`'s own `expected_incarnation` too.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_body_naming_another_host_is_refused_before_anything_is_created,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_stale_incarnation_is_refused_before_anything_is_created

### R-VG5KV: Replace with keeps the folder

The comparison is textual because both desktop callers send the listed `cwd` verbatim.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_body_naming_another_folder_is_refused_before_anything_is_created

### R-1WES3: One intent key per Replace

`with` carries its own `intent_key` because it is built from the identical create-body function. Two different keys for
one intended create are refused rather than silently resolved by picking one.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_mismatched_intent_key_is_refused_as_a_bad_request

### R-2ET33: The guarded replacement

The guarded answer of plain Replace's YOLO question sends a Replace-with body marked as copied from the source; the helm
compiles that new launch with the destination's workspace trust policy. Like a plain Replace it records no launch
history and no remembered default, because the settings, a wrapper included, are what the owning host listed and not a
selection the user made (R-0S4WZ).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::replace_with_normalizes_workspace_trust_before_create_and_delete,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_settings_copied_from_the_source_remembers_nothing, review

### R-EF62Q: Browsing happens on the target host

R-BMT37 is the product promise. The request is `BrowseDirectory`, guarded by the connection incarnation it was prepared
against, and the reply `DirectoryListing`. The supervisor expands `~` from its own recorded home, canonicalizes the
requested directory, and returns the immediate child directories, sorted and bounded, with the parent, whether the
listing was cut and any skipped-name warning (R-4KYS3).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::browse_directory_routes_to_the_named_host_and_preserves_its_reply,
test:crates/farhelm-helm/src/sessions_tests.rs::a_browse_prepared_against_a_replaced_connection_reaches_no_supervisor,
test:crates/farhelm-supervisor/src/service/core.rs::directory_browse_expands_home_and_bounds_immediate_children, review

### R-A280D: Membership-only browse

The flag defaults to false. With it the helm uses the existing supervisor membership check and returns empty listing
fields: a target-side existence check without enumerating children. Ordinary Browse keeps its listing and refinement.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::folder_checks_do_not_list_or_refine_history

### R-9K7JW: Browse refusals

The GUI's folder check matches those refusal words.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_browse_prepared_against_a_replaced_connection_reaches_no_supervisor,
test:crates/farhelm-helm/src/sessions_tests.rs::browse_directory_routes_to_the_named_host_and_preserves_its_reply,
test:crates/farhelm-helm/src/sessions_tests.rs::folder_checks_do_not_list_or_refine_history

### R-4DZA6: Terminal relay bounds

On either stream, if the supervisor's attach reply (R-NBMWX) gives an agent instance ID, the helm sends it in one
`agent_instance` text control on `/term` before forwarding even the data that beat the reply to the helm. The first
agent and shell tabs have no such control. The session list can lag the stream, so it cannot supply this ID.

An attachment carries one message per data frame in each direction. One row of the widest grid with its links can run to
hundreds of KiB, hence the 1 MiB frame bound. The helm forwards each client message as one data frame, in the order the
client sent them, and ends the attachment on a message over the 64 KiB input bound rather than forward it.

The relay forwards every message whole and unchanged in both directions, and never withholds one. It reads nothing of
the outbound messages. Of each input message it reads only the message's kind and, for mouse input, its mouse fields, to
tell whether the user's hand produced it (R-QFDQ8); it never reads what the user typed or pasted.

Why: input the user produced clears the session's blocked mark and withdraws its held alerts (R-1CJ8X), and the relay is
where the helm sees that input.

A directly integrated agent's terminal streams direct-agent messages instead of grid messages (`?stream=direct_agent` on
the `/term` WebSocket, part `direct-agents`), over the same WebSocket with the same lease, bounds and flow control. Of
each direct-agent input message the relay reads only its `t` tag, never the prompt, answer or setting it carries.

enforced_by: test:crates/farhelm-helm/src/terminal.rs::a_grid_stream_is_relayed_unread_in_both_directions,
test:crates/farhelm-helm/src/terminal.rs::data_that_beat_the_attach_reply_reaches_the_browser_first,
test:crates/farhelm-helm/src/attention.rs::every_direct_agent_input_variant_has_a_known_tag,
test:crates/farhelm-helm/src/terminal.rs::term_ws_selector_and_lease_reach_the_attach_frame,
test:crates/farhelm-helm/src/terminal.rs::a_direct_agent_attachments_prompt_clears_the_blocked_mark,
test:crates/farhelm-helm/src/terminal.rs::an_oversized_grid_input_message_ends_the_attachment,
test:crates/farhelm-helm/src/client.rs::a_grid_stream_is_paused_and_bounded_by_its_reply

### R-9Z1BY: The helm owns stream flow control

The client sends no pause or resume, and the helm reads its supervisor connection without waiting on any one terminal. A
direct-agent stream is paused and resumed the same way.

Why: without it, a client slower than the supervisor's link would fill its attachment's queue at the first large
catch-up (a full scrollback can be thousands of messages) and be detached as stalled.

enforced_by: test:crates/farhelm-helm/src/terminal.rs::a_slow_browser_pauses_and_resumes_its_grid_stream,
test:crates/farhelm-helm/src/terminal.rs::a_browser_pause_or_resume_never_touches_a_grid_streams_flow

### R-G31KT: Pausing costs frames, never output

A direct-agent stream's events wait in the viewer's backlog at the supervisor while the stream is paused. A pause that
outlasts that backlog ends the viewer's stream, and the helm client attaches again, catching up from a fresh snapshot
rather than the events it missed (`crates/farhelm-supervisor/src/direct_agent`, R-ZE9PQ).

enforced_by: test:crates/farhelm-helm/src/terminal.rs::a_slow_browser_pauses_and_resumes_its_grid_stream, review

### R-M6373: A closed tab's refusal

A tab's `NotFound` describes current state, not a passing condition: the supervisor looks the tab up among its live
tabs, and a session or host that cannot be found has taken its tabs with it. The agent terminal's `NotFound` reason is
the supervisor's account of the session, such as a reboot and what restart would do.

enforced_by:
test:crates/farhelm-helm/src/terminal.rs::term_ws_with_unknown_tab_id_surfaces_the_supervisors_not_found_error, review

### R-PAHYP: The file routes

Both take a JSON body with a `path` field and go through the helm client.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::stat_routes_and_returns_fresh_host_evidence, review

### R-5ZBG8: File route routing and authentication

The device-credential layer is `api_router` in `crates/farhelm-helm/src/lib.rs`.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::auth_and_native_capability_are_enforced_before_dispatch, review

### R-Y217D: Refused uploads still deliver their reason

Closing a connection that still has unread bytes can cost the client the answer. So the helm answers at once and goes on
discarding the body until the client ends it or sends nothing for a minute, and the client stops sending once it has the
answer, so a large file isn't read to its end. The client's half is in `crates/farhelm-helm-client/src/transfers.rs`. A
refusal from a layer in front of the route (the credential check, the loopback guard) is not covered and can still read
as a lost connection.

enforced_by: test:crates/farhelm-helm/src/uploads.rs::a_quiet_client_ends_the_upload_drain,
test:crates/farhelm-helm/src/uploads.rs::large_upload_refusals_reach_loopback_before_and_during_transfer,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_refused_large_upload_keeps_the_reason_and_stops_sending,
test:crates/farhelm-helm-client/tests/real_helm.rs::transfers_reach_the_helms_routes_with_the_device_credential, review

### R-6D2GZ: What stat returns

The path, size and status are the protocol's.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::stat_routes_and_returns_fresh_host_evidence

### R-2G1PC: The download body

The body has an encoded basename attachment disposition. A file may change within the cap, and a later stream failure
invalidates the whole body.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::browser_body_streams_to_eof_with_attachment_name,
test:crates/farhelm-helm/src/downloads.rs::failed_browser_body_is_not_successful_eof

### R-ESSR9: Saving into Downloads

The desktop supplies its platform Downloads directory to the embedded helm. A refusal before the stream starts is an
ordinary HTTP error. After that the body is newline-delimited `DownloadProgressEvent` JSON (`application/x-ndjson`). It
carries progress, one `publishing` event once the whole file has arrived, and exactly one outcome. That is `saved`, with
the destination path and any opening outcome (R-NQW57), or `error`, sent only after the helm has tried to remove what it
staged (R-KE4A4), with the status and words an ordinary refusal would have had (R-CMWST). A body that ends without
either did not report a save. The total is the size the host reported on opening and may prove wrong, since the file can
change while it is read (R-2G1PC).

Accepted gap: dropping the request once publication has begun does not stop it. The complete file stays in Downloads and
nothing reports it.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::desktop_save_uses_unique_names_and_cleans_a_failed_transfer,
test:crates/farhelm-helm/src/downloads.rs::progress_reports_the_latest_count_after_one_tenth_of_a_second,
test:crates/farhelm-helm/src/downloads.rs::supervisor_unauthorized_is_a_gateway_error_before_or_after_headers,
test:crates/farhelm-helm/src/downloads.rs::write_failure_removes_staging_before_reporting_error,
test:crates/farhelm-helm/src/downloads.rs::publication_finishes_after_the_body_is_dropped, review

### R-SH24Q: Unique save names

Beyond R-M10FN (saves go into Downloads under a unique name). Where the Downloads filesystem refuses hard links, or on a
Mac keeps the download mark in a separate file (R-4NRBB), the save creates the free name as an empty file, going on to
the next name if it is taken, and renames the complete file over it. Quit never falls between those steps, nor before
the check of the mark that follows on such a Mac drive and the removal if it fails. Accepted gap: a file that another
program puts at that name meanwhile is replaced, or removed if the rename, marking the name as downloaded or that check
fails.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::numbered_names_keep_the_existing_convention,
test:crates/farhelm-helm/src/downloads.rs::long_numbered_names_publish_without_overwriting_the_original,
test:crates/farhelm-helm/src/downloads.rs::quit_never_falls_between_reservation_and_rename,
test:crates/farhelm-helm/src/downloads.rs::quit_waits_for_removal_when_the_download_mark_cannot_be_verified,
test:crates/farhelm-common/src/files.rs::skipping_links_still_skips_taken_names_and_cleans_up,
test:crates/farhelm-common/src/files.rs::publishing_on_any_drive_works_without_hard_links

### R-KE4A4: No partial saves

Beyond R-M10FN (no partial file after a failure or interruption, except a crash or force-quit).

enforced_by: test:crates/farhelm-helm/src/downloads.rs::desktop_save_uses_unique_names_and_cleans_a_failed_transfer,
test:crates/farhelm-helm/src/downloads.rs::cancelled_desktop_save_removes_staging_and_aborts_the_host

### R-4AXJE: No Downloads directory, no save mode

The desktop app gives none only when the platform reports none; tests may give none.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::auth_and_native_capability_are_enforced_before_dispatch

### R-B22TF: The injected file opener

The opener comes alongside the Downloads directory. GIO dispatches the file URI without waiting for the default app to
exit. Neither path uses a shell or the hardened `webbrowser` opener.

enforced_by: review

### R-20RCH: Open requires a native save

The refusal comes before routing or transferring anything.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::open_is_refused_before_transfer_without_native_save_and_opener

### R-WS0GA: Which saved files open

Beyond R-E25N5 (the shared list of extensions to open, its default, and the final-extension rule): the helm reads the
shared preference row after publication and compares ASCII case-insensitively. A NULL choice uses the shared default
(md, txt, json, png, jpg, jpeg, gif, webp, bmp and avif); an empty choice opens nothing; malformed stored text fails
closed. The saved file must keep the requested file's final extension.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::only_listed_final_extensions_may_open

### R-NQW57: Opening never fails a save

Beyond R-EDXZZ (an opening failure leaves the save successful and says why it was not opened): `open_error` is present
on refusal or dispatch failure.

enforced_by:
test:crates/farhelm-helm/src/downloads.rs::native_open_uses_only_published_allowlisted_save_and_preserves_failures

### R-JVN9Q: The open hint

enforced_by: test:crates/farhelm-helm/src/downloads.rs::stat_exposes_open_hint_only_with_native_capability

### R-31V1J: Who may open

The device credential is the gate, as for a native save, rather than an extra origin gate.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::auth_and_native_capability_are_enforced_before_dispatch, review

### R-05VEM: Tunnels follow the session

Closing covers the old session's listeners and admitted relays. Weak application references keep an idle listener from
retaining the helm. A lost Delete answer closes nothing by itself. The tunnels close once a complete list from the host
no longer holds the session, whoever deleted it. A list cut at its cap, a failed or discarded refresh, a disconnected
host, and a host that has reconnected but not yet delivered a complete list prove nothing and keep them. After the user
adopts a new installation, its first complete list closes the old installation's tunnels the same way.

enforced_by: test:crates/farhelm-helm/src/tunnels.rs::failed_delete_preserves_and_successful_delete_closes_active_relay,
test:crates/farhelm-helm/src/tunnels.rs::replacement_closes_old_tunnel_after_the_new_session_exists,
test:crates/farhelm-helm/src/tunnels.rs::busy_port_reuse_scoped_close_and_shutdown_release_ports,
test:crates/farhelm-helm/src/tunnels.rs::a_lost_delete_answer_closes_the_tunnel_at_the_next_complete_list,
test:crates/farhelm-helm/src/tunnels.rs::a_session_deleted_elsewhere_ends_its_tunnel_and_active_relay,
test:crates/farhelm-helm/src/tunnels.rs::a_cut_or_failed_list_or_a_disconnect_keeps_the_tunnel,
test:crates/farhelm-helm/src/tunnels.rs::a_create_past_the_cap_keeps_the_tunnel_of_the_session_it_pushes_out,
test:crates/farhelm-helm/src/tunnels.rs::a_returned_host_without_an_identity_proves_nothing_before_a_complete_list,
test:crates/farhelm-helm/src/tunnels.rs::a_first_identity_keeps_the_tunnel_of_a_listed_session,
test:crates/farhelm-helm/src/tunnels.rs::an_adopted_installations_first_list_closes_the_old_ones_tunnel,
test:crates/farhelm-helm/src/tunnels.rs::an_older_list_keeps_the_tunnel_of_a_session_created_meanwhile,
test:crates/farhelm-helm/src/tunnels.rs::stopping_and_restarting_the_agent_keeps_the_tunnel,
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands,
review

### R-6VNWV: Tunnel consent

Beyond R-Z0J91 (tunnel consent is a shared helm preference, off until accepted): false and null do not authorize.

enforced_by: test:crates/farhelm-helm/src/store.rs::tunnel_consent_sparse_patch_persists_and_clears,
test:crates/farhelm-helm/src/store.rs::schema_55_tunnel_consent_is_disabled_on_upgrade_and_rewind_safe, review

### R-YMWAA: Revoking consent

Beyond R-Z0J91 (Settings can turn consent off, closing existing tunnels): the write and its close tail run in an owned
task, so HTTP cancellation cannot persist a revocation without the cleanup.

enforced_by: test:crates/farhelm-helm/src/tunnels.rs::failed_consent_write_preserves_authorization_and_active_stream,
test:crates/farhelm-helm/src/tunnels.rs::cancelled_consent_handler_still_commits_and_closes_active_relay,
test:crates/farhelm-helm/src/tunnels.rs::opener_failure_retains_listener_and_revocation_closes_it

### R-056D0: Tunnel logging and authentication

Beyond R-4BWD2 (the tunnel listener has no authentication, accepted): no tunnel URL or opener diagnostic reaches the
log.

enforced_by: review

### R-GR4N4: Agent tunnel approvals are bound to their owner

A preceding approval lookup cannot authorize a different owner found after adoption or reconnect.

enforced_by:
test:crates/farhelm-helm/src/tunnels.rs::agent_origin_cannot_follow_session_reassignment_while_waiting_for_admission,
test:crates/farhelm-helm/src/tunnels.rs::agent_origin_cannot_follow_a_reconnect_while_waiting_for_admission

### R-VZT7S: The user's own tunnel request

enforced_by: review
