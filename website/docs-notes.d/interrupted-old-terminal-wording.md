`website/src/content/docs/docs/using/session-list.mdx`, in the session state list, still describes **Interrupted** as
"the host rebooted, or an update ended the old terminal while the session was running". No supported update ends an old
terminal any more: the supervisor's startup step that did so was removed once the upgrade floor reached v0.39.0, so
after this release's database upgrade a host reboot is the only new cause. A session that v0.39.0's update interrupted,
or that the supervisor database upgrade to schema 42 found still recorded in an old tmux terminal, can still show
Interrupted until it is restarted, replaced or deleted. See R-Q1FGJ and the 2026-12-17 entries in `spec-lore/HISTORY.md`
(section "Old terminals (tmux)").
