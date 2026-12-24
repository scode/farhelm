# When a shell tab's close fails, the tab stays listed but its pane goes dead without a word

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Farhelm cannot confirm that a shell tab's terminal process ended, it keeps the tab and retries on its own. The tab's
pane has already been disconnected by then, and it says nothing: the last screen stays up as if live, keys go nowhere,
and there is no Reconnect. Another window on the same session shows nothing at all about the failure.

## Details

Bucket: `other`. A rare failure that loses nothing beyond what the user asked to close, and the window that pressed
close is told.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-set-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-A84PB` specifies the silence ("A tab it had attached says nothing and goes with the
next pushed tab list"), but assumes the tab goes. `R-W9PAV` keeps the tab when its host's end cannot be confirmed.
Neither accepts a listed tab with a silent, dead pane.

Location: `crates/gui/farhelm-gui/src/terminal/chrome.rs:169`

close_host_tab calls detach_closed_tab before end_tab_host
(crates/farhelm-supervisor/src/service/core/host_tabs.rs:1103-1104), so every viewer gets DetachCode::TabClosed
(service/core.rs:15738-15743). If ending the host fails, the (Err(why), _) arm (host_tabs.rs:1149-1152) calls
mark_end_failed(.., false), which leaves host_ended false, so a tab whose runtime last read running stays listed
(HostTab::finished, host_tabs.rs:215-224) until a retry succeeds, retries backing off to one a minute (retry_delay,
342-346). In the GUI, chrome::status_line returns None for a terminal that was attached and then detached as TabClosed
(chrome.rs:169-172); its comment (163-167) gives the reason 'the session view drops it at the next pushed tab list,
moments later', which is false on this path. No reconnect card shows either, since the state is Detached, and input goes
out only while live (attached.rs is_live). TerminalSet::render's 'Close tab:' line (terminal/set.rs:2891-2900) reads
this window's own operation failure, so only the closing window has it. Stop closes tabs through the same function
(service/core.rs:15025-15052) and returns the failure as its own notice.

How the end fails in shipped code: Supervisor::end_launch_host (service/core/host_launch.rs:736-800) returns Err when
the host's process survives SIGTERM and SIGKILL, or cannot be verified or signalled. That is rare, for example a process
stuck in the kernel.

Verify: read those lines together; attached/tests.rs 'a closed tab goes silently' covers only the case where the tab
does go.

A fix: show the detach line when the tab is still listed after the next pushed list or a short delay, or have the
supervisor use a different detach reason once the end has failed.

Not established: what a fresh attach to such a tab gets after leaving the session and coming back.

Confidence: confirmed from source; not observed running.

Possible cover: R-A84PB (crates/gui/farhelm-gui/src/terminal/CONTRACT.md:117-122) specifies the silence: 'A tab it had
attached says nothing and goes with the next pushed tab list'. It is not an acceptance of this case: it assumes the tab
goes with the next list, and gives no reason for silence when the tab stays. R-W9PAV requires the tab to stay when its
host's end cannot be confirmed, so the two rules do not fit together here, and a fix should amend R-A84PB. R-W9PAV
(CONTRACT/terminal-tabs.md) says the tab is kept and retried and that the close reports what it could not confirm; it
does not say the pane may go silent. R-X6VMT's silent reap covers a tab whose shell exited, not this.
