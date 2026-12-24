# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 8232ce] `direct-agent-antigravity-questions.md` — Answer Antigravity structured ACP form questions in the Farhelm interface. (after `direct-agent-compact-work-groups.md`, `approval-cards-cover-ask-bar.md`, `direct-agent-pinned-turn-time.md`)
- [in-flight 1723e9] `clear-start-lost-details.md` — Cancel permission requests with possibly outdated details during `/clear`, start and resume too, not only in a ready session.
- [pending] `permission-request-blocked-reason.md` — Say why a permission request can't be answered yet, and dim its answers until they work. (after `direct-agent-antigravity-questions.md`)
- [in-flight f8aec5] `agent-name-parentheses.md` — Reword the six launcher and template-editor messages that wrap an agent's name in parentheses or add `'s` to it.
- [in-flight c5454d] `config-import-remaining-guards.md` — Refuse an Add sandbox answer, recipe Delete or custom-agent environment launch that began before a configuration import committed.
- [in-flight 279678] `link-preview-refusal-advice.md` — Tell the user to enlarge the window after a refused link click only when the link's preview doesn't fit.
- [pending] `returned-prompt-count-first.md` — Put the count of other returned prompts before the quoted one, and count the prompts lost when the agent ends.
- [pending] `guarded-clear-any-loss.md` — Fail a guarded `/clear` on agent output lost after its new conversation opened, even before the model or effort request was sent.
- [pending] `sandbox-launcher-polish.md` — Always offer New sandbox in the launcher, replace its key-registration block with a Settings link, and offer Save as template for new sandboxes and containers.
- [pending] `sandbox-template-places.md` — Treat the Tensorlake account and container hosts alike as places in templates, remembered defaults and launch checks, and tell agents which flag a container-only recipe needs. (after `sandbox-launcher-polish.md`)
- [pending] `git-credentials-ssh-hosts.md` — Have Git on a host use the GitHub token chosen for it, without `gh` and without writing any Git configuration file.
- [pending] `localhost-tunnel-cap.md` — Carry up to 256 tunnel connections at once per host, and give the Mac app's localhost tunnels that limit too.
- [pending] `failed-create-keeps-session.md` — Keep the session when starting it fails and its cleanup can't be confirmed, so that Delete can retry.
- [pending] `require-systemd-linux.md` — Refuse to start or restart a session or open a terminal tab on Linux without a working systemd user manager. (after `failed-create-keeps-session.md`)
- [pending] `settings-links-at-control.md` — Put a button beside messages that name a setting, which opens Settings at that control. (after `sandbox-launcher-polish.md`)
- [pending] `remove-session-parent-tracking.md` — Stop recording which session started another, and accept `spawn --parent` without using it.
