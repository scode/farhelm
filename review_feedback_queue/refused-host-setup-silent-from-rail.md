# A refused setup of a host added from the sidebar can end with nothing on screen

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With the session list showing, a user adds a machine from the plus on the host rail, presses Set up and goes back to
typing in a session. If Farhelm then refuses the setup, the dialog rightly stays closed, but the only message is on the
Hosts view, which is closed. No host appears, no mark or notice shows, and the user believes the machine is being set
up.

## Details

Bucket: `high`. Borderline `high`/`other`. The route is ordinary (set up, then go back to typing), and the user is left
believing a machine is being set up. No data is lost and the host can be added again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-V4P1S says the result shows where it belongs or as a notice the user can click, and
R-NCQ3X's 'existing Add notice remains' does not say it may be out of sight.

Location: `crates/gui/farhelm-gui/src/hosts/setup.rs:582`.

Add host opens over Sessions from the rail and leaves Hosts closed (`hosts/menu/tests.rs`,
`add_host_takes_an_open_host_or_session_menu_away`, drives host-rail-add with Sessions shown). `SessionList::show_hosts`
is called only by the rail's Hosts control and the attention list (`session_list/host_rail.rs:186`,
`session_list/attention.rs:625`), so neither submitting nor a refusal opens Hosts. In `submit_plan`, a refusal for
`Target::New` or `Target::Environment` that `reopen_new` declines, because the user moved on, only sets PanelLines.setup
(the match at `setup.rs:576-585`); unlike the registered case beside it there is no `status::failed`, and there is no
host to mark. `panel_lines` is drawn only by HostsPanel (`hosts.rs:732`). The same holds for two neighbors: a new host's
setup not started during a launch after the user moved on (`refuse_during_launch`, `setup.rs:653-674`), and a refused or
busy save of 'Set up, don't ask again' (`stop_asking`, `setup.rs:910-928`), whose line never shows elsewhere even if the
user stayed put. Opening Add host again clears all these lines (`forget_panel_lines`, called at `add.rs:187`), so
retrying from the rail erases the explanation unread. Violates R-0GZCQ (every failed operation surfaces a concrete,
actionable error in the client) and, for the saved answer, R-GP73S (a failed save of the host setup confirmation choice
shows an adjacent error). Nothing found accepts it: R-V4P1S says the result shows where it belongs or as a notice the
user can click, and R-NCQ3X's 'existing Add notice remains' does not say it may be out of sight. No test covers it:
`a_setup_refused_after_the_user_moved_on_shows_in_the_hosts_panel`,
`without_asking_a_refusal_after_the_user_moved_on_opens_nothing` and
`a_refused_permanent_answer_shows_in_the_hosts_panel` use the `open_rail_with` fixture (`hosts/add/tests.rs:90`), which
always draws the Hosts panel beside the rail, unlike the real main view. Verify by reading, or with a `main_view` test:
Sessions shown, add from the rail, Set up, a key press, a 409, then look for any text or mark. Fix: show a clickable
notice, or a mark on the rail's Hosts control, when Hosts is not shown, and do not clear an unread line when Add host
opens. Commands on an existing host, chosen from its sidebar menu, lose their refusals in the same panel; one fix could
serve both.

Confidence: confirmed by source; not observed in a running app.

Possible cover: R-V4P1S says the result shows where it belongs or as a notice the user can click, and R-NCQ3X's
'existing Add notice remains' does not say it may be out of sight.
