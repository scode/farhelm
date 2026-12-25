# The launcher says 'Not launched.' when the host connection drops after the launch was sent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user presses Launch and the connection to the host drops before the host answers. Farhelm says 'Not launched.', or,
if the user moved on, that the session didn't start. The host may already be starting the session with the prompt.
Pressing Launch again once the host is back starts a second agent on the same prompt in the same folder.

## Details

Bucket: `high`. A dropped host link is ordinary (sleep, a network change), and the message steers the user into a
duplicate agent in the same folder. Nothing is deleted.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-sessions-4/f4`, `gui-launcher-launch-1/l2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: None accepts it. R-VQ08N and R-DEQC2 (CONTRACT/session-creation.md) and R-8BYNK
(CONTRACT/helm-connection.md) accept a duplicate only around a lost connection to the helm, not to a host. R-Q8HQG says
a refused helm launch starts 'Not launched.', but a lost answer is not a refusal.

Location: `crates/gui/farhelm-gui/src/launcher/launch.rs:865`

`crates/farhelm-helm/src/client.rs:3065` turns a connection lost after the frame was queued into
`SupervisorTransportError::SentUnanswered`, whose doc (412-417) says the supervisor may have performed the request.
`do_create_session` passes it on unchanged (`sessions.rs:2049-2375`). `error_kind` (`crates/farhelm-helm/src/lib.rs`,
about 1780-1828) has no case for it, so it is Internal and `http_error` (1885-1943) answers a plain 500 with no marker.
The launcher keeps its uncertain treatment only for a 504 (`launcher/launch.rs:864-866`), so this 500 gets the 'Not
launched.' lead (`launcher/view.rs:3132-3151`) and `Notice::LaunchNotStarted` (`notices.rs:71`). SentWrongReply takes
the same path. The supervisor does carry on: `handle_create_session`
(`crates/farhelm-supervisor/src/service/handlers.rs:266-471`) runs an admitted create on its own task, so that losing
the connection abandons the wait 'without interrupting a launch'. The app sends no key (R-B403W), so the second Launch
is a new create. Against the spec: R-QH0VN (`launcher/launch/INTERNALS.md`) says a refusal without the
definitely-unaccepted marker 'is not treated as settled', and its summary 'never treat uncertain/partial attempts as
settled'; RefusedLaunch's own doc says claiming failure 'would invite launching the same draft again while the first
create may still start a session'. The agent path already separates this case as an unknown outcome
(`crates/farhelm-helm/src/agent_requests.rs:1118`).

Verify by following those lines.

Fix: give the helm's reply a lost-answer marker (or answer 504 for post-send transport losses) and have the launcher
treat it as it treats the timeout.

A related defect: when Replace with created its session and only the source's removal failed, the same launcher branch
also says "Not launched.". There the helm knows the session exists; here the outcome is unknown, and New and Clone are
affected too. One launcher change could cover both.

The same classification applies to `EARLIER_SETUP_REFUSED`: if the host row also changed installation while the create
was out, this 500 reads "The previous launch was refused before the host changed.", which is just as definite. For
Replace with, the reply can also mean that the create ran and the source was not removed.

Tests: `a_timed_out_create_comes_back_without_not_launched` and `a_create_the_host_never_accepted_is_not_launched`
(`launch_tests.rs`) cover the 504 and the marker. No launcher test answers with an unmarked reply whose outcome is
unknown. A test can answer the create with a 500 carrying the `SentUnanswered` text and read the alert and the notice.

Confidence: confirmed from source for the message; whether the host finished the launch depends on when the link
dropped. Not observed in execution.

Possible cover: R-VQ08N and R-DEQC2 (`CONTRACT/session-creation.md`) accept a duplicate only 'around a lost connection
to the helm', not to a host; R-Q8HQG says a refused helm launch starts 'Not launched.', but a lost answer is not a
refusal.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds Restart with, which has the
same fault and which the planned fix does not reach. `do_restart_session_named`
(`crates/farhelm-helm/src/sessions.rs:3732-3770`) passes the client's `SentUnanswered` error on unchanged. If the link
drops while a Restart with is out, the launcher says "Restart error. the supervisor connection closed after the request
was sent", or, if the user moved on, the banner says that the session didn't start. The host may already have stopped
the agent and started it with the new settings. The plan `launch-answers-tell-the-truth`, PR 5, changes only the create
dispatch, which serves New, Clone, checkouts and Replace.

The harm is smaller than for a launch. Once the restarted session's new settings have been listed, a second press is
refused because the settings changed. When only a conversation was entered, it restarts the agent again. The fix is the
same: answer this error as an unknown outcome and tell the user to look at the session once the host is back. Read from
source, not run.

The review also found when this happens. On a link that dies silently, the helm's 20-second answer comes first and is
worded correctly. The false statement needs the connection to end within those 20 seconds, for example an SSH reset or a
host whose Farhelm is being replaced by an update.
