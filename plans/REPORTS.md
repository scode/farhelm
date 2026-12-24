# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`direct-agent-antigravity-questions`](reports/direct-agent-antigravity-questions.report.md) landed 2026-12-24 in #6059, #6060, #6061, #6065: Answer Antigravity structured ACP form questions in the Farhelm interface.
- [`clear-start-lost-details`](reports/clear-start-lost-details.report.md) landed 2026-12-24 in #6068: Cancel permission requests with possibly outdated details during `/clear`, start and resume too, not only in a ready session.
- [`agent-name-parentheses`](reports/agent-name-parentheses.report.md) landed 2026-12-24 in #6069: Reword the six launcher and template-editor messages that wrap an agent's name in parentheses or add `'s` to it.
- [`config-import-remaining-guards`](reports/config-import-remaining-guards.report.md) landed 2026-12-24 in #6070: Refuse an Add sandbox answer, recipe Delete or custom-agent environment launch that began before a configuration import committed.
- [`permission-request-blocked-reason`](reports/permission-request-blocked-reason.report.md) landed 2026-12-24 in #6073: Say why a permission request can't be answered yet, and dim its answers until they work.
- [`link-preview-refusal-advice`](reports/link-preview-refusal-advice.report.md) landed 2026-12-24 in #6071: Tell the user to enlarge the window after a refused link click only when the link's preview doesn't fit.
- [`guarded-clear-any-loss`](reports/guarded-clear-any-loss.report.md) landed 2026-12-24 in #6072: Fail a guarded `/clear` on agent output lost after its new conversation opened, even before the model or effort request was sent.
- [`returned-prompt-count-first`](reports/returned-prompt-count-first.report.md) landed 2026-12-24 in #6074: Put the count of other returned prompts before the quoted one, and count the prompts lost when the agent ends.
- [`localhost-tunnel-cap`](reports/localhost-tunnel-cap.report.md) landed 2026-12-24 in #6076, #6077, #6078, #6079: Carry up to 256 tunnel connections at once per host, and give the Mac app's localhost tunnels that limit too.
- [`git-credentials-ssh-hosts`](reports/git-credentials-ssh-hosts.report.md) landed 2026-12-24 in #6080, #6082: Have Git on a host use the GitHub token chosen for it, without `gh` and without writing any Git configuration file.
- [`sandbox-launcher-polish`](reports/sandbox-launcher-polish.report.md) landed 2026-12-24 in #6075, #6083: Always offer New sandbox in the launcher, replace its key-registration block with a Settings link, and offer Save as template for new sandboxes and containers.
- [`remove-session-parent-tracking`](reports/remove-session-parent-tracking.report.md) landed 2026-12-24 in #6086, #6087: Stop recording which session started another, and accept `spawn --parent` without using it.
- [`failed-create-keeps-session`](reports/failed-create-keeps-session.report.md) landed 2026-12-24 in #6090: Keep the session when starting it fails and its cleanup can't be confirmed, so that Delete can retry.
- [`settings-links-at-control`](reports/settings-links-at-control.report.md) landed 2026-12-24 in #6089, #6093, #6094, #6095: Put a button beside messages that name a setting, which opens Settings at that control.
- [`sandbox-template-places`](reports/sandbox-template-places.report.md) landed 2026-12-24 in #6091, #6092: Treat the Tensorlake account and container hosts alike as places in templates, remembered defaults and launch checks, and tell agents which flag a container-only recipe needs.
- [`require-systemd-linux`](reports/require-systemd-linux.report.md) landed 2026-12-24 in #6096, #6097, #6098, #6104: Refuse to start or restart a session or open a terminal tab on Linux without a working systemd user manager.
- [`direct-agent-compact-prompt`](reports/direct-agent-compact-prompt.report.md) landed 2026-12-24 in #6106, #6107: Bottom-align short Farhelm-interface conversations and join Model, Effort, and Permissions into a compact prompt top rule with a green elbow and block caret.
