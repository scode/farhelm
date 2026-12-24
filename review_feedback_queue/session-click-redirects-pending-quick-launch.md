# Opening another session while a quick launch waits can start the new agent in that session's folder

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user presses a template shortcut whose template sets no folder, and Farhelm waits out of sight for the target host's
recent folders. If the user meanwhile opens another session on that host just to look at it, the new agent starts in
that session's folder instead of the host's last used one. Nothing is shown before it starts.

## Details

Bucket: `high`. An agent, possibly one that asks for no approvals, starts work in a project the user did not choose,
with nothing shown first. No loss is established from source, so it is not `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-FB2G4` prefills "the selected session's directory" and `R-JAC03` uses New's default;
neither says selected when, and `R-XH3G1` says nothing about a session opened meanwhile. `FILTER.md`, "Races a person
would have to win inside a sub-second window", does not match: the wait can be longer on a slow host, and work starts in
the wrong project.

Location: `crates/gui/farhelm-gui/src/launcher/view/history.rs:369`

A hidden quick launch whose folder is New's untouched default waits for the host's history (launcher/view.rs:416-425).
When the history answers, history_settled_for_quick_launch (view.rs:439) calls start_or_wait_for_folder again, which
calls settle_folder_default. That function reads the selected session live (launcher/view/history.rs:369-371) and
prefers that session's folder to the history (history.rs:373-376). The live read is suppressed only while launch::waking
is true, i.e. the held launch has a host Resume (launcher/launch.rs:264). The comment at history.rs:367-368 states the
principle: 'Later navigation can move focus, but cannot change the launch's working directory', and the test
a_suspended_quick_launch_keeps_its_folder_default_when_selection_moves (templates/dispatch_tests.rs:916) says 'The
original press authorized the history default, so navigation cannot redirect it.' A quick launch to a host that is
already connected has the same press and the same wait but not the protection.

Route: no session open, or the open session on another host or in an environment, so the folder default is pending
(launcher/entry.rs:573-584, or draft.rs:1152-1153 when the template names another host). Press the marked-template chord
or a number key for a template without a folder. The launch prepares out of sight and the page shows the session list
(templates/dispatch.rs:442-443), so rows can be clicked. Click a session on the target host's installation before its
history answers. The create then carries that session's folder. The window is one catalog read, one account read and one
history read from the host, so it is short on a fast connection and longer on a slow remote host. Moving on does not
cancel the launch; it only stops the new session from being selected (R-ATB8Q).

A smaller instance of the same live read: apply_from_store takes the selected session when the catalog arrives, not at
the press (templates/dispatch.rs:566-567). For a template that switches host this value is replaced by the later settle,
so fixing it alone does not help.

How to verify: source reading of the lines above. No existing test that was found moves the selection during the wait on
a connected host; a_quick_launch_waits_out_of_sight_for_the_hosts_last_folder (launcher/folder_default_tests.rs) does
not.

Fix: keep the session selected at the press with the prepared launch and use that in apply_from_store and in
settle_folder_default for any launcher still unseen, not only for a wake. An opened New may keep following the live
selection, since the user sees the folder before pressing Launch.

This is the path every template shortcut takes.

Confidence: confirmed from source; not observed in a run.

Possible cover: R-FB2G4 says the default is 'the selected session's directory' and R-JAC03 says a quick launch uses
New's working-directory default; neither says selected when. R-XH3G1 says a hidden quick launch waits for history and
says nothing about a session opened meanwhile. None accepts the redirect.
