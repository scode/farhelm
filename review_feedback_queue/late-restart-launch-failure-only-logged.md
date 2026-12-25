# A Launch, Restart, Stop or Rename that fails after 20 seconds never tells the user

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a host is slow, or its connection has died without either side noticing, Farhelm stops waiting after 20 seconds. It
says that the host did not answer, that the request is still being carried out, and that the session list will show its
result. If the request then fails, nothing in the app says so. A user who pressed Stop believes the agent was stopped
while it is still working. A user who pressed Launch waits for a session that will never appear. A user who pressed
Restart sees an ended session with no reason and no advice to try again. Opening or closing a terminal tab goes the same
way.

An ordinary way to get there is a laptop that changed networks: Farhelm still shows the remote host as connected for up
to about 45 seconds, and everything pressed in that time ends like this.

## Details

`within_host_reply_bound` (`crates/farhelm-helm/src/sessions.rs:3969-3981`) writes the message with the promise about
the session list. `await_host_reply` (4021-4050) answers 504 after `HOST_REPLY_BOUND` (20 seconds, 3961) and passes the
unfinished task to `log_late_failure` (4058-4082), which writes a warning to the helm's log and drops everything else.
Its users include create (1800-1810), Stop (3246), Restart (3543), Rename (3856) and both terminal tab routes
(5483-5546, with their own words: "the host did not answer in time and the request to open the tab is still being
carried out").

Routes to a late failure, read from source and not run:

- A dead SSH link. `crates/farhelm-helm/src/ssh.rs:131-132` sets a 15 second keepalive with three misses, so a dead link
  takes about 45 seconds to be noticed. The request then ends unanswered, 25 seconds after the app stopped listening.
- A Restart in the chat view. The deadline for the new process to start is itself 20 seconds
  (`crates/farhelm-supervisor/src/hosts/spawn.rs:72`) and begins only after the old agent was stopped, so a start that
  reaches that deadline always reports too late.
- A launch on a loaded host that ends in a refusal, such as a missing folder. There is no row that could carry the
  failure. If the user had moved on from the launcher, the notice "Starting the session timed out, so it may still come
  up" (`crates/gui/farhelm-gui/src/notices.rs:87-91`) is never corrected.

A fix keeps the late outcome where the user can see it: on the session for Restart, Stop, Rename and tabs, and as a
notice for a launch. "The host never answered, so it is not known whether this happened" is one of the outcomes to show.
The code already has two late routes to the user to follow: a late Delete's checkout notice
(`retain_late_checkout_notice`, 4299-4319) and the tagged Resume of an environment (3998-4000). Until then, the message
should not promise that the list shows the result.

Confidence: confirmed from source. The timing on a dead link is computed from the SSH options and was not observed.
Suggested bucket: high, because sleep, network changes and loaded hosts are ordinary and a false belief that an agent
was stopped matters. One could argue for other because a responsive host answers well within 20 seconds.

What may cover parts of this: `late-delete-replace-failure-only-logged.md` holds the same loss for Delete and Replace,
and the plan `deletes-finish-or-say-why.md` schedules it while stating that a notice for Stop, Restart or Rename is not
built. `late-stop-drops-unclosed-tab-notice.md` holds the lost list of tabs a late Stop could not close. R-JEEEJ
specifies the bounded reply and that work continues, and does not accept a lost failure. R-0GZCQ requires every failed
operation to surface a concrete error and does not list these among its exceptions. The lasting red line after a late
success is recorded in `timed-out-action-line-never-settles.md`. This came from the whole-product user-experience
review.

A new session whose terminal could not be started leaves nothing behind, because the supervisor removes its row (the
`FailedStart::Terminal` arm in `crates/farhelm-supervisor/src/service/core.rs:12663`). The session list that the user
was told to watch then has nothing to show. A failure after a managed checkout was allocated, or one whose cleanup could
not be confirmed, does keep a row. The comment on `HOST_REPLY_BOUND`, which says that the pushed list still shows what
happened, is untrue for a create that is rolled back.

Clone and Restart with take the same path and need the same notice. Setting the limit for starting a terminal well below
20 seconds would let most of these failures answer in time. At the least, the answer should not promise that the list
will show a result. The line that stays on the session after a timeout is recorded in
`timed-out-action-line-never-settles.md`.
