# Ending a tab or session can end the user's own tmux server with work started outside Farhelm

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

People use tmux so that work outlives the terminal it was started from. If the first tmux on a machine happens to be
started in a Farhelm terminal tab, or by an agent, the whole tmux server belongs to that tab or session. Later the user
logs in over SSH, attaches to the same tmux and opens more windows for other work. When they then type exit in the
forgotten Farhelm tab, or stop, restart or delete the session, the tmux server ends and takes all those windows with it.
No question mentions tmux, and exit asks nothing at all. The docs do not mention it either.

## Details

Bucket: `highest`, uncertain. Running work of the user's is lost, part of it started outside Farhelm, and nothing the
user agreed to named it. The rule below specifies the behavior, and the maintainer confirmed it on 2026-10-22, so triage
may keep the behavior, treat the missing warning as the finding, and lower the bucket.

The rule: R-XEDC6 (`CONTRACT/process-cleanup.md`) says that a shared per-user program belongs to whichever agent or tab
started it first and "ends along with everything later run in it or through it, including windows and work the user
started in it from outside Farhelm (for example over an SSH login)". It gives no reason and says nothing about telling
the user. An ssh ControlMaster, which keeps connections open for later logins, is its other example.

In the code, the systemd scope of the tab or of the launch is ended as a whole. A tab whose shell exited goes the same
way as a closed one (`crates/farhelm-supervisor/src/service/core/host_tabs.rs:1033`, called from `try_close_tab`,
`service/core.rs:15821`). The end-to-end test `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`
(`crates/farhelm/tests/e2e/session_lifecycle.rs:4403`) pins that Stop ends the server, and that a job survives only if
tmux moved it to a scope of its own and it ignores the hangup signal.

What the user is told: the close button asks "Closing kills this terminal's shell and every process it started"
(`crates/gui/farhelm-gui/src/terminal/set.rs:682`), which does not suggest work begun elsewhere. Stop's help says "end
the agent and its processes" (`session_list/stop.rs:54`), and Stop asks only when tabs are open. Typing exit asks
nothing (R-X6VMT). A search of the docs pages for tmux finds nothing.

How to verify: read the rule, the test and those texts. Not executed for this finding.

Fix, from small to large: say in the docs and in the questions that a tmux server first started here ends too; notice a
tmux server among the processes about to end, and ask or say so; or leave a tmux server that the user started running.

Possible cover: R-XEDC6 and R-91B8Y specify the behavior without a reason. R-XV11R says "This is intended, not a defect"
about Farhelm not telling its sessions' work in a shared server from the user's when jobs survive. R-WYGMZ accepts that
some jobs survive. None says that ending the user's other work unannounced is accepted, or why. The separate finding on
typing exit covers jobs detached inside the tab; this one adds work from outside the tab and the routes through Stop,
Restart and Delete.

Confidence: confirmed from the rule, the source and the existing test's text. From the whole-product user-experience
review.
