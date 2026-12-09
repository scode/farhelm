+++
kind = "area"
scope = "Experimental directly integrated agents (Antigravity (ACP) first): quiet experimental callouts, the terminal-styled direct-agent surface and its ask bar, prompt queue and copy, escaping, host-side durability, the bounded journal and its gap notice, the transcript after exit, shell tabs beside it"
+++

# Directly integrated agents

An experimental way to run an agent: instead of showing the agent's own terminal program, Farhelm speaks the agent's
protocol and draws the session itself, as a terminal-styled transcript with a local prompt editor. Antigravity (ACP) is
the first such agent; its launch choices are in the harness-antigravity part. Raw terminal mode stays the primary way to
run every agent, unchanged (R-B9WN9). Launching one is in the launch-agent-options, session-creation and
agent-cli-launch parts; its alerts are in notifications-alerts.

## Summary

**Experimental, and marked as such**

- R-X7A0R: Directly integrated agents are experimental and quietly marked so: the launcher, the session's `Agent` tab
  (an `exp` chip), a dim first-line notice in the session, the status line (`· exp`) and their own Settings → Agents
  page.
- R-GB343: A directly integrated session's main surface is the direct-agent surface, not a terminal; its shell tabs are
  ordinary terminals in the session's directory.

**The surface**

- R-P2FZ3: The surface is local and terminal-styled: flat monospace rows in the terminal palette, a 2-cell status
  gutter, collapsible tool and thought rows, and a sticky turn header with the plan's progress (`plan n/m`).
- R-N40W8: A pending permission request is pinned in an ask bar above the prompt editor, showing the exact command, path
  or diff untruncated and the agent's options, and a choice acts on the option the bar showed; single keys answer it
  only while the editor is empty, after a 400 ms guard, and `Alt+1/2/3` answer it with a draft typed.
- R-ATSYP: Prompts typed while the agent works queue locally and are sent in order when the turn ends; `Esc` in an empty
  editor cancels the running turn or drops the last queued prompt.
- R-Z6HX9: The agent's replies render as styled monospace markdown with clickable web links and file paths, and copying
  copies what the surface shows.
- R-TVR0D: Every piece of host or agent text in the surface, controls and transcript alike, is escaped (R-07RYQ).

**Durability and the transcript**

- R-RRTQ6: The agent runs on the session's host in a process of Farhelm's own, so a turn continues through supervisor
  restarts and while the desktop app is closed or disconnected.
- R-VVYHG: The host keeps a bounded transcript in memory only; output lost past its bound shows as an output-gap notice.
- R-0HQSX: After the agent exits or is stopped, its final transcript stays viewable in the session.

## Rules

### R-X7A0R: Experimental callouts

The callouts are quiet: they cost no steady-state height in the session view (R-HD5JQ) and keep its top row's fit
(R-57121). The empty-fleet Welcome pane leaves experimental agents out (R-TSY1J). The agent CLI says so only through the
agent's display name (`Antigravity (ACP)`); its listing gains no field (R-WF3TF).

enforced_by: test:crates/farhelm-proto/src/launch.rs::antigravity_acp_borrows_antigravity_models_and_is_experimental,
review

### R-GB343: The main surface and its shell tabs

The session's agent decides which surface it has; a viewer never chooses. Shell tabs open in the session's working
directory and behave as in any other session.

enforced_by: test:crates/farhelm-proto/src/lib.rs::only_directly_integrated_kinds_stream_as_direct_agents,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart, review

### R-P2FZ3: A local, terminal-styled surface

Rendering, scrolling, selection, copying, folding and prompt editing happen in the desktop app, so none of them waits on
the host. Running tools, edits (up to about twelve lines) and failures show open; finished reads and searches fold with
their stats; thoughts fold to a dim preview; a fold the user changes stays as they left it.

enforced_by: review

### R-N40W8: The ask bar

The ask bar shows the exact command, path or diff the agent asks about, untruncated, and the choice acts on the option
the bar showed, never on a position the agent may since have reordered. Once answered, the request leaves one record
line in the transcript.

enforced_by: review

### R-ATSYP: The local prompt queue

A queued prompt shows as queued until it is sent. `Esc` with an empty editor cancels the running turn or drops the last
queued prompt.

enforced_by: review

### R-Z6HX9: Markdown and copy

Headings, emphasis and code blocks are styled within the monospace grid, and web links and file paths are clickable. A
folded row copies its visible summary, an open one its content; the gutter is never copied.

enforced_by: review

### R-TVR0D: Escaping

This covers permission prompts and their options, tool headers, slash commands, plan entries, notices and accessible
names, and the transcript's prose and diffs.

enforced_by: review

### R-RRTQ6: Host-side durability

Updating or restarting the supervisor does not interrupt a live turn; the supervisor takes the agent's output from the
host process again once it is back.

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_viewer_disconnect, review

### R-VVYHG: The bounded transcript and its gaps

The transcript does not survive the host machine rebooting or the host process ending.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::every_output_variant_round_trips,
test:crates/farhelm/tests/e2e/direct_agents.rs::an_output_gap_while_no_supervisor_reads_is_recovered, review

### R-0HQSX: The transcript after exit

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::stop_leaves_the_final_transcript_viewable, review
