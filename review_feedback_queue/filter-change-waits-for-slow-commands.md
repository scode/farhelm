# Choosing a host or status filter does nothing until earlier slow commands have answered

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user presses Restart or Replace on a session whose host is slow, then picks another host or a status such as
Waiting. The filter control changes at once, but the list keeps showing the old rows until the first request answers, up
to 20 seconds, and nothing says it is waiting. A session that starts waiting for the user in that time makes no sound.

## Details

Bucket: `high`. Choosing a filter can appear to do nothing for as long as a slow Restart, Replace or Launch takes, up to
20 s each, and a session that starts waiting meanwhile makes no sound. The reviewer suggested other. Those commands are
common, so the higher bucket is taken; how long they typically take was not measured.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-core-1/c1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: These rules specify that the session query stays ordered. Neither accepts the wait it
causes, and R-1QVQG and R-AHFM9 forbid it. R-J5VZS accepts silence when the view changes, not for the length of another
command. (crates/farhelm-proto/src/gui_api/CONTRACT.md R-RQCY2 and R-17MA0)

Location: `crates/farhelm-helm/src/ui_channel.rs:1035`

The helm runs PUT /ui/session-query only when no ordered command is in flight (`ui_channel.rs:1035-1048`), and
`Lane::for_path` (`crates/farhelm-proto/src/ui_channel.rs:129-135`) keeps the query ordered whatever the caller asks.
Restart, Replace, Launch, Rename and shell-tab open/close take the ordered lane
(`crates/gui/farhelm-gui/src/operations.rs:262-295`). `restart_session` and `replace_session` answer only when the host
has, or after `HOST_REPLY_BOUND` = 20 s (`crates/farhelm-helm/src/sessions.rs:3553-3600`, 5420 on, 3979, 4048). Several
queued commands add up. While the filter change is unanswered, `Choice::listing_view` is None, so the sounds owner
raises its view number at every observation and the rules record statuses without a sound
(`crates/gui/farhelm-gui/src/sounds/owner.rs`, 'A changed view is recorded, not judged'). That is meant for a round
trip.

Is the order needed? Not against other commands, as far as the source shows. A routed command's future owns its request
and a clone of the router and never reads the channel's query (`Channel::start`); the query is read only by the
channel's own list projections and by `set_session_query`, which validates through the list route and touches only query
and `sort_follows_preference`. A selected key that names no session is accepted. The sort comes from the stored
preference, re-read at each projection, so a query need not follow a preference write. The window names a new session
only after the launch's reply. The unordered lane already runs commands beside the query. What does need order is one
query against the next (`Choice::settle`, `serves_named`), and the client matches ordered replies by position (R-1Y0Y3),
so a change needs both peers to agree. The stated reason, 'it changes the channel's projection', explains the first of
these only.

Spec conflict: `CONTRACT/host-operation-waits.md` R-1QVQG: 'Session status and the session list never wait on management
operations, installs or updates, or other slow work'; R-AHFM9 says the same of listing on other hosts. Against them,
`crates/farhelm-proto/src/gui_api/CONTRACT.md` R-RQCY2: 'The session query always stays ordered (it changes the
channel's projection)'. The exceptions R-N7GHQ lists are R-NX4XQ and R-WWEPC, neither of which covers this. Pushed
updates to the current view keep arriving while a command is held, so only a change of view waits. R-1QVQG's cited test
covers the supervisor's management slots, not this channel.

Harm limit: the old rows are real sessions and actions on them carry their own keys, so I found no wrong target. New
approval requests still ring.

Verify: read those lines;
`ui_channel_tests.rs::unordered_work_answers_with_its_changes_while_ordered_commands_stay_fifo` (504) shows the query
waiting for a held save.

Fix: order session queries only among themselves, or state the delay as accepted in R-1QVQG and show that the list is
loading.

Reviewer's suggested bucket: other. A bounded delay and at most a missed sound, but two rules disagree.

Confidence: confirmed from source; not executed.

Possible cover: R-RQCY2 and R-17MA0 specify the ordering without accepting the wait; R-J5VZS accepts silence when the
view changes, not for the length of another command.
