# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`compact-estimate-followups`](reports/compact-estimate-followups.report.md) landed 2027-01-01 in #7590, #7591: accept Codex >= 0.180.0 post-compaction estimates and add real-Claude `/compact` Podman driver check
- [`agent-replace-template-folders`](reports/agent-replace-template-folders.report.md) landed 2027-01-01 in #7593: resolve differently spelled template folders on the host in `farhelm agent replace`
- [`replace-agent-in-supervisor`](reports/replace-agent-in-supervisor.report.md) landed 2027-01-02 in #7610, #7612, #7613, #7620: Build the new Replace in the supervisor, used only by tests for now: keep the session and its tabs, stop its agent and start another, in all combinations of terminal and chat.
- [`restart-spares-other-terminals`](reports/restart-spares-other-terminals.report.md) landed 2027-01-02 in #7633: Keep Restart from cutting off an open terminal tab when a session's launch record is damaged: refuse the Restart when a record names a terminal that a tab or another session holds.
- [`type-ahead-in-new-tab`](reports/type-ahead-in-new-tab.report.md) landed 2027-01-02 in #7629, #7632: Keep what the user types in a new terminal tab before it opens, and send it once the terminal is ready.
- [`antigravity-background-clear`](reports/antigravity-background-clear.report.md) landed 2027-01-02 in #7631, #7634: Set up the new conversation of an Antigravity (Farhelm) `/clear` before leaving the old one, so a `/clear` that fails or is given up goes on in the old conversation.
