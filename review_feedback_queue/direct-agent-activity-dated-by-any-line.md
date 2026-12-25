# A direct agent's last-active time moves on any line it writes, replayed or idle

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The session list can say a directly integrated agent (Antigravity (Farhelm)) was active just now when it was not
working. This happens when Farhelm's supervisor comes back after the agent finished or asked a question while it was
down, and when an idle agent merely answers a model or mode change. A routine message the agent sends by itself while
idle would do the same. A session the user had already read can turn unread again.

## Details

Bucket: `other`. A wrong age and a false or late unread mark; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-status-1/f1`, `sup-status-1/f2`, `sup-status-2/f8`,
`sup-direct-runtime-2/l3`, `sup-direct-runtime-3/f6`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: No cover found. R-XK4BD accepts a reloaded time that trails the last activity, not one
that runs ahead. R-R1Z4Y ('the last thing the agent did') and R-5T2HF ('the last protocol event from it') describe the
code but give no acceptance, and the product rule R-4WQD3 governs over them (R-STXSN).

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1092`.

One line has two effects. The first is replayed output. On adoption the runtime restores the checkpoint's
last_activity_ms (runtime.rs:807), then replays the host's journaled tail through apply_event(.., now_ms())
(runtime.rs:4132). Core::on_stdout_line sets last_activity_ms = max(last_activity_ms, now_ms) for every non-blank line
(runtime.rs:1092), replayed or live. The very next statement, output_effects (runtime.rs:1076-1082), does make the
distinction: it withholds an observation time while offset <= replay_end. Core::reconcile documents the intent: mark
output already journaled 'so neither adoption nor a deferred re-read dates it by receipt' (runtime.rs, reconcile doc
above line 2021). The activity stamp ignores that marker.

Publication: direct_agents_pass (service/ticker.rs, the block computing `at` from core.last_activity_ms) holds the value
once it is a quantum (60 s) past the published stamp. In a new supervisor direct_state is None, so the first informative
status counts as status_changed and publish_held_activity runs in that same pass. The helm's unseen comparison uses
activity newer than both the recorded stamp and the mark time (R-ZYMSN), which a receipt time after the restart
satisfies.

Route: a tail exists whenever the agent wrote stdout after the last stored checkpoint. Checkpoints are taken at most
every 2 s (CHECKPOINT_INTERVAL, runtime.rs:216) and only by a running supervisor, and a planned stop takes no final one
(service/core/direct_agents.rs:60), so an agent still working when the supervisor stops, crashes or is updated leaves
one. The error is as long as the downtime. With no tail the restored stamp is right.

Why it is wrong: R-R1Z4Y says a direct agent's activity is 'the runtime's own time of the last thing the agent did';
R-4WQD3 says a question unanswered for three hours shows three hours; R-3WY57 states the same principle for replies
(never date old output by replay or recovery). A terminal agent does not do this: it is not sampled until caught up, and
its first sample dates nothing (R-MENA7).

Verify: source only, not executed. Restore a core from a checkpoint, reconcile with Info.end past the tail, feed one
agent message with a later now_ms, and look at last_activity_ms. Note runtime/tests.rs:3155
(a_prompt_dispatched_by_history_starts_now) asserts the receipt time in a case where the replayed line also dispatches a
new prompt, so it needs care when fixing.

Fix: advance last_activity_ms only for output past replay_end (the output_effects condition), and separately for work
really started now, such as a queued prompt dispatched during the replay. The true time of the tail is unknown; keeping
the checkpoint's value matches what a terminal agent loses under R-XK4BD.

Suggested bucket: other. For this half: a wrong age and a spurious or late unread mark; no data loss, and only after a
restart with unread output. Confidence: confirmed by source.

possible_cover: none that accepts it. R-XK4BD accepts a reloaded stamp that trails the last activity, not one that runs
ahead.

The second effect is an idle agent. The same line runs before the driver looks at the message and whatever the phase or
turn is, and `direct_agents_pass` (`crates/farhelm-supervisor/src/service/ticker.rs:1219-1229`) publishes the value
without checking the status. A sampled screen goes through `Observation::dates_activity`, which returns false for Idle.

- Established route: `/model`, `/effort` and mode changes are accepted whenever the session is ready, idle included, and
  send a request (acp.rs:4944-4984, 2575-2590). The agent's reply is a stdout line. No turn starts, the status stays
  Idle (runtime.rs:2647-2657) and only the time moves. A session idle since yesterday reads as active just now within
  about a minute.
- Unverified route: the driver drops `usage_update` and `session_info_update` as routine (acp.rs:4199, R-GB1W8) and
  takes `available_commands_update` and `config_option_update` (acp.rs:4174, 4187) as metadata only, yet each has
  already moved the time. If the agent sends one by itself a minute or more after the last published time, a session the
  user has seen turns unseen: the client compares the activity with the seen mark
  (`crates/farhelm-proto/src/ui_channel.rs:655`, `crates/farhelm-helm/src/store.rs:7555`). No fixture, capture or
  document shows Antigravity (Farhelm) doing this; a protocol capture of an idle session would settle it.

Rules for the idle half: R-4WQD3 (`CONTRACT/session-status-row.md`) says 'What an agent redraws on its own while idle (a
hint, a summary, a usage counter) does not count', and R-8V78A says 'an idle redraw does not make a seen session
unseen'. R-R1Z4Y says 'idle never does' for samples but gives a direct agent 'the runtime's own time of the last thing
the agent did', and R-5T2HF (`crates/farhelm-proto/CONTRACT.md`) says 'the last protocol event from it'. By R-STXSN the
product rule governs, so both module rules need correcting with the code.

For the replayed half, R-3WY57 is about replies, turns, tools and approvals rather than the list's age, so it shows the
intent without settling it. No rule states what time a replayed event gives the list. The error is seconds for a
reconnect but the whole downtime for a stopped supervisor (R-4TAK1: no final checkpoint), and the value never moves back
(R-2Y4WV).

Tests: none sends an update to an idle core and checks the time. `tests.rs:6898-6953` covers only output after the exit.
To verify the idle half, feed a ready core with no turn a `set_config_option` reply or a `usage_update` with a later
`now_ms` and read `last_activity_ms`.

Fix for both halves: date activity only from output in a turn or a question being asked, and keep the saved time for
lines at or before `replay_end`. The five reviewers who recorded this all suggested `other`. The code dates from the
first ACP commit (e527fe255).

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds a third route: restarting an
ended session. It rests on reading the source; nothing was run.

After a machine restart, a user marks ten ended sessions of a directly integrated agent, all of them already read, and
picks Restart. Each comes back idle with the unread mark and an age of moments ago, although no agent has done anything.
The user opens them one by one looking for what is new and finds the old conversations. The true last-active time is
lost as well.

A new run starts with an activity time of 0 (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:734`).
`Core::on_stdout_line` dates every line the agent writes (:1104-1112), so the agent's reply to the first startup message
moves the time to now. The supervisor's pass over direct agents then publishes it
(`crates/farhelm-supervisor/src/service/ticker.rs:1218-1238`), since it is more than a minute newer than the old time. A
session that the user is not viewing has nothing to mark it as seen.

The planned fix for this item would not close this route. The plan `status-follows-the-agent.md`, PR 4, lets a live line
date activity "when the agent was starting", and its proposed text for R-R1Z4Y says the same. Lines from the startup
exchange, and any history the agent replays then, should be left out, while a prompt that starts work right away should
still count.

R-4WQD3 defines last active as when the agent was last seen working or started waiting, and R-MENA7 says that the first
reading of a terminal agent's run never dates activity. The suggested bucket stays `other`: it is a false sign that
costs some clicks, though on every restarted session of such an agent. Confidence: confirmed from source.
