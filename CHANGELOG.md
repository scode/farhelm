# Changelog

Notable user-facing changes in each stable release of Farhelm. Release candidates and dev builds are not listed; their changes appear under the stable release that follows them. Entries are written for someone running Farhelm, not for someone reading its source, so internal mechanics are left out unless they change what you have to do. cargo-dist copies each release's section into its GitHub release; `releasing/AGENTS.md` describes the format and how a section is written.

## v0.48.2 - 2026-12-27
**DRAFT release notes - not yet finalized**

### 💬 General release commentary

- While this remains experimental for now, Codex is now directly integrated into Farhelm via the Codex App Server (as opposed to running the codex TUI), like Antigravity already was in the last release. The Farhelm agent terminal/view is now also reaching a serviceable state. It's still experimental but if you're curious to try it, now is a good time to do so and give feedback on what annoys you. Claude Code support is coming soon.

### 💥 Breaking

- **Updating now requires Farhelm v0.39.0 or later.** If you are on an older release, step through v0.39.0 first with `curl -fsSL https://get.farhelm.io/install.sh | FARHELM_VERSION=0.39.0 sh` and then update normally, or stop your local sessions, quit Farhelm, run `farhelm uninstall`, and reinstall with `curl -fsSL https://get.farhelm.io/install.sh | sh` (your data stays on disk). (#5690)
- **Linux hosts now require a working systemd user manager for sessions and terminal tabs.** On Linux hosts, starting or restarting a session and opening a terminal tab now require a working systemd user manager. Without one they are refused with the reason, and sessions already running keep running. (#6104)

### 🚀 Added

- **You can now dictate prompts by voice into a session.** Hold Right Option to push-to-talk or tap it to toggle hands-free recording (rebindable in Settings)—Farhelm shows when your microphone is live, lets you switch input devices on the fly without restarting, uploads the audio file to the session's host, and submits it with a brief preamble so the agent can hear and act on it directly. This is meant for models that can multimodally interpret voice in the context of your session; otherwise, using your desktop's regular voice dictation software is usually a better choice. Worth trying with Codex and 6.3 astra. (#5835, #5836, #5839, #5843)
- **You can now configure outbound tunnels for ordinary SSH hosts.** Under Host settings → Tunnels, map remote loopback ports to local services on your machine—such as a local API proxy—just like container and sandbox recipes, with live status and failure alerts in Hosts. Anything running on the remote host, including other local accounts on a shared machine, can connect to those loopback ports while the host is connected. (#5778, #5782)
- **Muse Code sessions now show as Waiting for questions and approval prompts.** Farhelm recognizes Muse's in-conversation question and approval screens, so waiting sounds and ntfy waiting alerts now cover Muse sessions alongside Claude Code and Codex. (#5760)

### 🔄 Changed

- **The New terminal button sits beside your rightmost tab again.** The New terminal button now sits beside your rightmost tab again. It was moved over to the very right-hand side to make it much less likely to mistakenly close something you didn't intend on closing. That risk has now been removed, and so the plus button to create new terminals is now back in a much more natural position where, hopefully, most people expect it. (#5772)

### 🔧 Fixes worth highlighting

- **Tailscale hosts now work on a Mac with only the Tailscale app installed.** Tailscale hosts now work even if the desktop app is the only Tailscale you have installed on your laptop. Previously, it would only work if you had the Tailscale CLI on PATH. (#5708, #5714)
- **Wrapped terminal links now underline in full when hovered.** Hovering a link that wraps across multiple lines in a terminal now underlines every visible line of the link instead of stopping on the hovered line. (#5767, #5769)

<details>
<summary>All changes</summary>

#### 💥 Breaking

- Updating now requires Farhelm v0.39.0 or later on both this Mac and remote hosts. From v0.23.0–v0.38.x, step through v0.39.0 first (updating remote hosts while on v0.39.0), or quit Farhelm, run `farhelm uninstall`, and reinstall while keeping your data on disk; installations older than v0.23.0 must uninstall and reinstall. (#5690)
- On Linux hosts, starting or restarting a session and opening a terminal tab now require a working systemd user manager, and host setup no longer suggests running the supervisor by hand. Refusals name what to check so you can fix systemd and retry without restarting Farhelm; already-running sessions keep running. (#6104)
- `farhelm agent hosts` now reports `environment-changing` instead of `tensorlake-changing` while a sandbox or container suspends, resumes, or starts, so scripts checking for the old state name need to be updated. (#5813)

#### 🚀 Added

- You can now try experimental **Codex (Farhelm)** sessions in the session launcher to chat directly using the host's Codex sign-in, steer a running turn, or queue prompts; the prompt strip shows your selected model and effort immediately, **Restart** keeps the last confirmed pair, and routine MCP startup stays quiet while warnings and failures surface. Guarded sessions use automatic review only, Codex can still record folder trust even with automatic folder trust off, and `--agent codex-direct` now selects Codex (Farhelm) on the CLI (existing custom agents with that ID still launch from the app). (#6988, #7002, #7058, #7061, #7062)
- On macOS, you can now dictate voice prompts into a session by holding Right Option (push-to-talk) or tapping it (hands-free), rebindable under **Settings → General → Voice**; Farhelm uploads a WAV file with a short instruction for audio-capable models and lets you switch microphones live. Interrupted recordings (including disconnects, suspension, and the 10-minute limit) stay on disk to continue, send, or discard, open recordings keep Tensorlake sandboxes awake, modifiers held on app return wait for a fresh press, and automatic terminal submission holds back when the agent reads Waiting or ended (or skips Enter when status is unknown, though missed permission prompts can still receive Enter). (#5835, #5836, #5839, #5843, #5870, #5877, #5948, #5997, #6180, #6187, #6217, #6244, #6477, #6478, #6479, #6480, #6481, #6482, #6500, #6813, #6819, #6829, #6835, #6840, #6905, #6944)
- You can now configure outbound tunnels for ordinary SSH hosts under **Host settings → Tunnels**, letting agents reach local services such as an API proxy, with live status and failure alerts in **Hosts**. Anyone on the remote host can reach forwarded loopback ports while connected, and configuration exports omit SSH host tunnels unless you opt in. (#5778, #5782)
- In **Antigravity (Farhelm)** sessions, you can now answer an agent's structured or multiple-choice questions in an inline form, with multi-line default support, dimmed unavailable buttons, and **Tab** navigation if a permission request arrives while you type. Already-running sessions need a **Restart** before the agent can send forms. (#6065, #6745, #6748, #7026)
- Markdown tables in **Antigravity (Farhelm)** replies (including indented tables) now render as aligned, horizontally scrollable columns with sticky column headers and a **Copy table** button that copies tab-separated text for spreadsheets. (#5940, #5951, #6111, #6252)
- In Farhelm's chat slash menu, Farhelm's built-in commands now appear first under **Farhelm** followed by the agent's commands under the agent's name, each with distinct marks and origin labels so typing `/clear` and pressing Enter always runs Farhelm's command. The prompt also shows which command you picked even after the menu closes, recalls your picked command after `Ctrl+C`/`Up`, and displays hidden characters in your draft spelled out separately. (#5615, #5622, #6812)
- In **Antigravity (Farhelm)** sessions, replies now show how long ago text was last added (with exact local time on hover), turn/tool/approval durations, and context-window usage beside the prompt (with exact token counts on hover). You can also expand grouped reads and searches, expand long outputs, and keep permission requests visible alongside your draft. (#5848, #5849, #5855, #5857, #5858, #6749, #6772)
- **Muse Code** sessions now show as **Waiting** for in-conversation questions and shell approval prompts, triggering waiting sounds and ntfy alerts (separate file-edit approval dialogs remain unverified). (#5760)
- The session launcher and template editor now offer **Claude Opus 5.6**, **Sonnet 5.6**, and **Fable 5.2** (reserving their model IDs for Claude Code), and current **Muse Code** models (**Wonder 1.0**, **Ember 1.1**, and **Spark 1.3**, retiring `muse-spark-1.3-contributor`). (#5776, #5886)
- Idle **Tensorlake** sandboxes now suspend automatically after 30 minutes even while connected (adjustable or disabled under **Settings → Hosts**, and paused during Checkout Trash cleanup or open voice recordings), and **Hosts** and suspended sessions show when and why a sandbox or container suspended. Typing in extra shell tabs resets the timer, though background commands in those tabs pause until **Resume**. (#5834, #5837, #5840, #5879, #6006)
- The sidebar now shows a clickable count of running **Tensorlake** sandboxes managed by this helm that may still be billing, even when they have no sessions. (#5817)
- You can now suspend, **Stop and suspend**, or resume sandboxes and containers for multiple marked sessions at once from the session list. **Stop and suspend** stops marked sessions before freezing each environment and leaves an environment running if a stop fails, cleanup is incomplete, or a marked session drops out before confirmation. (#5819, #5824, #5827, #5937, #5994, #6308)
- You can now build missing Tensorlake recipe snapshots directly from **New sandbox** in the session launcher, give recipes editable display labels (shown in full with sandbox size on hover), and save a new sandbox or container setup straight from the launcher with **Save as template**. (#5904, #5917, #6075, #6596)
- You can now change the SSH address of a host that holds containers or recipe images (after Farhelm verifies it reaches the same machine and account), or remove a container host whose machine is gone using **Forget this host** (dropping Farhelm's records without touching the machine). (#6242, #6243, #6808)
- File downloads and uploads now continue when you switch sessions or close a tab. A new **Downloads** button below the bell tracks active downloads, lets you cancel them, and holds results you might have missed until you view them; background uploads wait on your chat draft or show a copyable, dismissible path in the terminal without typing it. (#6290, #6806, #6853, #6864, #6875)
- When **Tailscale** requires browser verification for an SSH connection, Farhelm now shows the `login.tailscale.com` link with **Open link** and waits up to two minutes instead of timing out. (#6346)
- You can now press `Shift+Cmd+A` from anywhere in the app to jump keyboard focus to a waiting agent approval request (and step through remaining requests after answering, or press Escape to return). This shortcut is now reserved even when no request is waiting, resetting any dictation binding that used it. (#6291, #6833)
- You can now free disk space per connected host under **Settings → Checkouts** by clearing shared repository caches and unused ready checkouts (leaving active checkouts, busy repos, and Trash untouched). (#6900)
- When a host warning, sandbox refusal, custom-agent restart refusal, host-identity error, or What's new notice blocks an action, Farhelm now includes a button that opens the exact **Settings** or **Host settings** page and returns you to your draft when closed. Clicking **Details** on a host warning also shows and lets you copy the last connection error while retries continue, and failed or uncertain uninstalls now surface a sidebar warning with **Details** even when **Hosts** is closed. (#5735, #6089, #6093, #6094, #6095, #6791)
- Errors for SSH setup, credential delivery, Podman checks and builds (with proxy credentials redacted), Tensorlake and ntfy connections, saved recipe parsing, and agent home-folder lookups now report the actual command error, exit status, or server reply instead of generic failures. (#5758, #5762, #5766, #5770, #6143)
- Stuck sessions deleted individually now offer a warned second confirmation when a damaged record means background processes may survive. You can also copy abandoned Claude conversation IDs and Podman container IDs from the session bell, recall undelivered **Antigravity (Farhelm)** messages with `Up` after an exit or restart, and see slow sandbox/container deletes or failed background agent launches reported clearly in the session list and **Notifications**. (#6773, #6820, #6825, #6843, #6986)
- Confirmation dialogs and notices now surface key consequences up front: approval dialogs explain what **Always allow** covers, **Export & import** warns which remote session organization is lost on import, **Replace with** warns about losing a resumable conversation link, **Restart** warns about stopping background jobs, bulk stop/delete pins warnings above the list, and **Replace**/**Restart** and launch-attention notices name the session. (#6762, #6868, #6886, #6893, #6894, #6901)
- Agents can now clear a launch template's model, effort, permissions, or initial prompt via CLI clear flags, and invalid template writes are caught before asking for your approval. (#6807)
- You can now close the **Open-Source Notices** window from the keyboard with `Escape` or `Cmd+W` without affecting your open tabs or sessions. (#7038)
- **Forget this host** for a container host with no recorded machine identity is withheld if the host answers before SSH disconnects or times out, directing you to fix the connection or remote shell before trying cleanup again. (#7092)
- Voice recording controls ignore extra clicks from double-clicking **Continue**, so a double-click cannot prematurely send or cancel a resumed recording. (#7103)

#### 🔄 Changed

- **Antigravity (ACP)** is now named **Antigravity (Farhelm)** (still experimental, with `--agent antigravity-acp` unchanged on the CLI); launcher searches for `farhelm` put matching folders and recent setups first, and the `· exp` badge has been removed from the prompt strip. (#6029, #6711, #7052)
- The **Antigravity (Farhelm)** interface has been reworked: short conversations anchor above a more compact prompt strip (with model, effort, permissions, and a green block cursor), one pinned activity line shows a live spinner with turn and tool elapsed times, routine work folds into a single expandable row, replies render block quotes/italics/link labels and middle-shortened paths, and sent voice prompts fold cleanly. Long conversations and tables now draw only rows near the viewport, and switching among your five most recent conversations skips transcript replay while connected. (#5890, #5893, #5896, #5897, #5898, #5915, #5916, #5918, #5919, #6047, #6050, #6053, #6106, #6107, #6130, #6134, #6818, #7003)
- In **Antigravity (Farhelm)** sessions, **Restart** now preserves `/model` and `/effort` choices across restarts and reboots (for choices made after updating), pressing `Escape` repeatedly reliably returns the agent to idle from any state without losing drafts (waiting for a covered permission request to become visible before refusing it), `/clear` refuses while the agent is busy or holds queued messages instead of discarding them (dismissing stale explanations once the obstacle clears), Guarded sessions stop if Antigravity accepts a permission-mode switch without confirming the active mode, and new messages are refused once 64 or more sent prompts have no sign of being read. (#5754, #5860, #6722, #6723, #6769, #7082, #7083)
- In **Antigravity (Farhelm)** and **Codex (Farhelm)** chats, queued messages now show when they are waiting for the current turn to end (including after reconnect), and taking a message back shows pending progress if it takes more than a second. (#7078)
- In Farhelm's chat slash menu, typing `/` highlights `/model` (ordered `/model`, `/effort`, `/clear`), rows stay still while open even if the agent updates its command list, and agent commands with spaces, control characters, or invisible/direction-changing characters are omitted from the menu. (#5649, #6812, #6821)
- **Host settings** now uses a section sidebar (**Connection**, **Appearance**, **Checkouts**, **Permissions**, **Credentials**, and **Tunnels**) matching **Settings**, with unsaved-changes dots and a close confirmation naming every section with unsaved edits. (#5692, #5705, #6415, #6418)
- In-app help text, tooltips, dialogs, labels, and error messages have been rewritten in plain language across Settings, the session launcher, templates, hosts, trash, approvals, and chat, and `farhelm helm checkout-config` now uses the setting names shown in **Settings → Checkouts**. (#5669, #5943, #5946, #6027, #6587, #6588, #7017)
- When you assign a GitHub token to any SSH host, sandbox, or container, Git in its new sessions, tabs, and checkouts now authenticates private `github.com` HTTPS repositories with that token directly—replacing personal Git credential helpers there and removing the GitHub CLI requirement on updated hosts. (#6080, #6082)
- The **New terminal (`+`)** button sits beside the rightmost tab again when tabs fit (staying pinned on the right while tabs overflow), with new tabs ignoring hover-close clicks until you move the pointer off the tab. Shell tabs also keep their numbers for life even after earlier tabs close or the supervisor restarts. (#5772, #6952)
- For single-session **Tensorlake** sandboxes, **Stop and suspend** replaces **Stop** so sandboxes do not keep billing after the agent stops, and bulk **Stop** skips billed sandboxes and unverified hosts. Hosts and the sidebar label session environments by recipe name and a short suffix unless aliased. (#5797, #5798, #5816)
- The session launcher now always lists **New sandbox** (marking missing setup and linking straight to **Settings → Tensorlake**), warns before creation about billable work, resource limits, suspension, and snapshot preparation, and shows live image-build or preparation progress. **Settings → Recipes** shows readiness per destination, hides sandbox sizing on container-only recipes, lists hosts blocking recipe deletion, explains shrunk recipe disks, and clarifies container/sandbox setup and resume failures. (#5880, #5881, #5892, #5899, #5905, #5920, #5921, #6083, #7008)
- Destructive or high-impact actions now ask before acting in more situations, even with **Skip session confirmations** on: replacing a session or bulk-deleting/replacing sessions with open terminal tabs, deleting or replacing sessions whose status is permanently lost, pressing `Cmd+W` right after a tab vanishes, and deleting a saved credential in **Settings**. Host setup, uninstall, and **Add host** sandbox creation prompts also now start with focus on **Cancel**. (#5988, #6027, #6253, #6254, #6255, #6256, #6318, #6839)
- Farhelm now refuses `--settings` in Claude Code's Custom permission flags (keeping your settings and skipping conversation tracking if seen in a custom command or older session so deny rules are not silently dropped by Claude Code 2.1.358), and refuses `--append-system-prompt` for OMP and `--no-daemon`/`--dangerously-bypass-hook-trust` for Codex in Custom permission flags because Farhelm passes them itself. (#6142, #6364, #6761, #6764)
- On macOS, files saved from sessions now carry the macOS download quarantine mark (failing saves on drives that cannot store it), and terminals and agents inherit a raised open-file limit of 10,240. Outbound host tunnels now allow up to 256 concurrent connections (up from 64), and Mac localhost tunnels are now capped at 256 per host. (#6077, #6078, #6079, #6289, #6785)
- When an agent in a terminal is waiting for an answer, finished file or paste-via-file-upload paths are shown at the bottom of the terminal instead of being typed into the prompt, and Farhelm now reports cut-off or out-of-view file copies and shows a neutral banner for successful background downloads. (#6283, #6803)
- Farhelm now cleans up ready checkouts and shared repository caches unused for over 30 days about once a day, and turning off **Keep a checkout ready for faster launches** discards ready checkouts on connected hosts immediately. (#6878)
- Following the v0.39.0 upgrade floor, Linux host setup and updates drop the old bundled-tmux removal step, supervisors stop checking for legacy tmux servers on startup, and deleting a restarted session on Linux no longer scans every host process when its systemd scopes confirm cleanup. (#5691, #5694, #5700)
- Moving the desktop app to standalone GPUI 0.3.0 lets scrolling past the end of a multi-line text box scroll the page behind it (with minor text-field changes such as joining multi-line pastes into one-line fields and `Cmd+Enter` no longer inserting newlines). (#6052)

#### 🔧 Fixed

- Tailscale hosts now connect on a Mac where only the Tailscale app is installed (checking `~/Applications` and `/Applications` in CLI mode without needing `tailscale` on `PATH`). (#5708, #5714)
- Short Tailscale host names now match only machines in your own tailnet; machines shared from another tailnet need their full Tailscale name or Tailscale IP in **Host settings**. (#6157, #6242, #6782)
- Remote shell startup greetings no longer break SSH connections, host setup, updates, uninstall, or container checks; SSH logins that force a fixed command can no longer connect. (#6784, #6797, #6800)
- SSH config blocks using tunnel-style options (`SessionType none`, `StdinNull yes`, `ForkAfterAuthentication yes`) now connect, and reaching any host over SSH now requires OpenSSH 8.7 or newer locally. Jump hosts now work when `~/.zshenv` replaces `PATH`, SSH sign-in prompts clear expired answers without leaking passwords into terminals, and host setup/updates give the supervisor its full 30 seconds after sign-in and download files before final checks. (#6196, #6197, #6334, #6335, #6345, #6916, #6933)
- The Mac app now opens so you can use **Take over** in **Hosts** or remove a duplicate SSH entry for this Mac instead of timing out at startup, and explains how to recover from incompatible local versions without rebooting. (#6425, #6939)
- On Mac, stopping or deleting a session no longer takes down Farhelm's background service when the app was launched from inside that session. Startup also waits up to 30 seconds for login-shell `PATH` lookup and slow service starts, starts terminals with `en_US.UTF-8` when no locale is set, and explains unexpected exits clearly. (#5728, #5766, #5788, #6419, #6421, #6423, #6427, #6454)
- On Mac, Farhelm now warns when you open a copy outside `~/Applications` that cannot self-update, keeps retrying busy update checks every minute instead of waiting a day, stops pending downloads when automatic updates are turned off, and clears stale reinstall or paused-update warnings. (#6397, #6398, #6399, #6932, #6938)
- Host setup and updates now skip incompatible hosts managed by another Farhelm, refuse downgrading a newer stopped host, verify that the host's architecture and Tailscale target did not change mid-setup, detect when an older supervisor still answers after an update, keep lingering/logout warnings visible across restarts, allow adding a host whose destination matches another host's alias, and run slow host checks without blocking other hosts. (#6138, #6198, #6199, #6200, #6201, #6203, #6347, #6348, #6406, #6411, #6412, #6449, #6522, #6779, #6789, #6792, #6902, #6903, #6906, #7012)
- Cancelling an SSH sign-in prompt before a requested **Update**, **Re-run**, or **Uninstall** connects or starts now ends quietly without reporting a failed host change (expired prompts, uncertain outcomes, or cancellations after confirmation still report the problem). (#7070)
- When a session launch prevents host setup, **Re-run**, **Update**, or **Remove**, the warning in **Hosts** now clears once the launch ends (or explains what happened with retry advice if you had not seen it yet). (#7071)
- Background automatic-update scans no longer hold up or time out manual host setup, **Update**, or **Uninstall** checks on other hosts. (#7074)
- Removing an SSH host or confirming **Forget this host** taking over 20 seconds now closes the prompt, shows progress in **Hosts**, and displays any late failure in place. Uninstall also warns about unchecked sessions, local setting loss, retained credentials, and agent hooks, pauses automatic updates after a failed uninstall, closes tunnels, refuses mismatched supervisors or in-use container hosts, and advises restarting Macs before manual removal. (#6148, #6205, #6206, #6241, #6378, #6384, #6386, #6387, #6388, #6389, #6390, #6446, #6778, #6882, #6904, #6945, #6949)
- When Farhelm cannot lock files on a Mac, the manual uninstall instructions now specify removing the Terminal command only if it belongs to the installation being removed, leaving other links and wrappers alone. (#7055)
- Updated Grok and Antigravity hooks now finish quietly after Farhelm is uninstalled once refreshed by starting each agent on that host before uninstalling. (#6929)
- Removed or replaced GitHub and API credentials now clean up reliably across interrupted deliveries, take-overs, failed setups, and crashes—without one agent's credential error blocking GitHub token delivery—and Claude Code now supports tokenless custom API endpoints (`Authorization: Bearer farhelm-tokenless`) and applies host API credentials after shell startup. (#5777, #5986, #6003, #6136, #6137, #6149, #6158, #6159, #6775, #6781, #6786, #6787, #6907, #7010)
- Saving a Tensorlake API key for another project no longer makes Farhelm forget existing sandboxes and snapshots: Farhelm asks before saving an unverified key, preserves usable snapshots if recipe deletion is cancelled or fails, lets you remove failed keyless entries with a warning, and asks before removing a saved Tensorlake key. (#6432, #6548, #6899, #6940, #6943)
- Deleting a Tensorlake sandbox no longer removes snapshots used as a recipe base on this helm, and build/preparation cleanup now waits for temporary sandboxes to shut down before deleting snapshots. (#6166, #6357)
- When waiting won't bring a terminal or chat back, or when a provider confirms a sandbox or container is gone, Farhelm now explains what happened and points to **Hosts** deletion or repair instead of spinning indefinitely. (#7029, #7031)
- Transient Tensorlake status check errors no longer abort snapshot builds, launches, or resumes; setup reuses just-finished snapshots, distinguishes **Suspending…** from **Suspended**, keeps retrying unfinished sandbox setups after restarts, and reports clear next steps for failed sandboxes and leftover cleanup. (#5796, #5815, #6190, #6194, #6207, #6218, #6245, #6351, #6352, #6353, #6355, #6356, #6777, #6783, #6802, #6911)
- Deleting a pending container whose creation reply was lost now explains the 15-minute wait and when to retry. Podman container management also warns when sessions may end at logout (with a verified **Keep sessions running** action), refuses Farhelm-built images as recipe bases, reports why new containers failed or builds stopped partway, resumes stopped containers once Podman answers, cleans up abandoned recipe images, names unasked or failing hosts in **Containers not on this helm**, preserves Delete focus during cleanup, explains reboot effects, and disables container templates when a host's machine identity changes. (#5799, #5878, #5947, #6155, #6156, #6211, #6233, #6234, #6235, #6236, #6237, #6238, #6239, #6240, #6349, #6354, #6416, #6597, #6683, #6684, #6685, #6686, #6687, #6688, #6689, #6788, #6790, #6795, #6798, #6808, #6847, #6872, #6885, #6984, #7007)
- When a recipe switches to a base that cannot run in a container, **New container** in the session launcher now explains the incompatibility right away instead of showing an old host image as ready. (#7064)
- Narrowing a terminal or enlarging text no longer discards scrollback (holding at least 10,000 lines of up to 200 columns, redrawing disconnected terminals at once, and preserving the last full-screen frame after an agent crash). (#6514, #6926, #6953)
- Pasting into a terminal now strips hidden control characters such as `Ctrl+C` that could run commands before Enter. (#6141)
- Terminal pastes over 8 MiB are now refused before sending with a pointer to **Paste via file upload**, lost-input warnings stay visible across reconnects, and reconnect cards show the disconnect reason when available. (#6965, #6972)
- Terminals now survive truncated output sequences and keycap emoji past the mark limit, keep selections after clearing scrollback, wait up to 3 seconds to catch up after a supervisor restart before accepting multi-line pastes, avoid wiping text left of the cursor, scroll disconnected history with the mouse wheel, ignore pointer motion as typing, open reliably during uploads, and handle Mac `Ctrl+/`, `Ctrl+Option+Enter`/`Tab`, dead accent keys, IME typing, dictation focus, and window-activation clicks. (#6407, #6408, #6444, #6497, #6498, #6499, #6512, #6513, #6515, #6516, #6518, #6581, #6675, #6956)
- Hovering a wrapped link in a terminal now underlines every visible row and recognizes links redrawn one row at a time (such as in Codex), stopping printed URLs at table borders. Link detection also handles very long wrapped URLs, parentheses, Markdown bold, file paths before colons, consecutive one-per-line paths, and CJK punctuation; clicks wait for unobstructed previews, work near window edges, stop double-clicks/interrupted drags/banner clicks from misfiring, keep Mac `Cmd`-clicks on unusual remote `localhost` links safe, and close tunnels cleanly when sessions vanish. (#5767, #5769, #5954, #5965, #5966, #5996, #6009, #6071, #6076, #6179, #6442, #6573, #6574, #6576, #6577, #6578, #6579, #6580, #6582, #6585, #6715, #6747)
- Terminal tabs now take keyboard focus immediately when opened, keep shell tabs usable beside an agent-recovery card, ask before `Cmd+W` closes a newly revealed tab after another exits, ignore double-clicks and held keys on close, let you close frozen shell tabs and surface damaged tab records or late close failures, warn about shared tmux servers and detached jobs, and keep tab close dialogs synchronized as tabs exit. (#6122, #6213, #6257, #6337, #6338, #6339, #6340, #6341, #6342, #6343, #6344, #6359, #6851, #6867, #6891, #6913, #6925, #6957, #6962)
- In **Antigravity (Farhelm)** and **Codex (Farhelm)**, typing in chat or pressing Enter after sending a message no longer answers a waiting permission request (use **Tab** or `Option+number`), and permission requests now stay inside the window, pause briefly after becoming visible or emptying the draft, reject stale pre-reconnect answers, and cancel with a warning when lost output, malformed/overlong messages, too many open tools, blank/duplicate answer IDs, or a pre-update session could hide what you are approving. (#5959, #5961, #5963, #6002, #6022, #6030, #6035, #6044, #6068, #6073, #6129, #6170, #6172, #6173, #6247, #6251, #6270, #6272, #6276, #6621, #6845, #6848, #6974, #7023)
- In **Antigravity (Farhelm)**, `/clear`, `/model`, `/effort`, and Guarded mode checks now recover cleanly from lost output, oversize replies, unlisted/refused settings, and reconnect races without sticking the session, losing queued messages, or clearing an unseen conversation. (#5612, #5616, #5626, #5627, #5637, #5641, #5642, #5645, #5964, #6022, #6072, #6107, #6168, #6169, #6249, #6250, #6771, #6830)
- In Farhelm's chat slash menu, clicks and keys ignore unseen menu moves, reconnects, and tab switches, clicking a command returns focus to the editor and keeps picks across outside clicks and session switches, `Tab` completion preserves Undo, long choices keep their `current` marker visible, empty/no-choice settings and key hints report accurately, and hidden menus close on outside clicks. (#5614, #5617, #5618, #5619, #5624, #5625, #5632, #5636, #5640, #5643, #5646, #5650, #5742, #5955, #5956, #5957, #5960, #5971, #5998, #5999, #6107, #6812, #6821)
- Quitting Farhelm (`Cmd+Q`), closing the main window, restarting for an update, or replacing a session now warns and lists affected sessions when unsaved chat drafts, partial form answers, or unconfirmed messages would be lost. (#7028)
- In **Antigravity (Farhelm)**, ended sessions keep drafts copyable and failed starts keep your first message copyable, `Up`/history walking preserves unsent drafts across uploads, settings, and session switches (skipping file-only prompts), Escape waits until a switched-to tab is on screen and stops only the turn you saw, and prompt delivery/refusal/take-back notes stay accurate across reconnects and host reboots. (#5620, #5630, #5647, #5651, #5652, #5655, #5656, #5660, #5685, #5686, #5751, #5992, #6028, #6074, #6171, #6258, #6320, #6721, #6763, #6766, #6770, #6823, #6895, #6951, #6955, #6960, #6968)
- Switching from chat to a shell tab now cancels pending hover file checks without interrupting running downloads or copies. (#6980)
- Pressing `Escape` or `Ctrl+C` to stop an agent while a chat session is disconnected now explains that the key did not stop the agent and will not retry on reconnect. (#7080)
- In **Antigravity (Farhelm)** transcripts, diffs and long edits now display whitespace changes, accurate cut byte/line counts, and first-difference excerpts; fenced code blocks, nested backticks, unclosed links, trailing carriage returns, bullet spacing, Hebrew/Arabic reading order, thought folds, and overtaken turns render cleanly; and hover links, upload banners, new-line counts, and slow-link reconnects behave reliably. (#5644, #5654, #5657, #5658, #5659, #5888, #5962, #6107, #6246, #6248, #6268, #6269, #6271, #6275, #6277, #6278, #6279, #6301, #6316, #6404, #6409, #6410, #6519, #6520, #6620, #6703, #6742, #6846, #6850, #6852, #6857, #6959, #7003)
- Failed restarts, deletes, and launches in **Antigravity (Farhelm)** now preserve chat history and reload warnings, stop orphaned processes and launch helpers, warn on unconfirmed Podman stops, allow deleting unusable ended sessions, protect unsaved late conversations during bulk replace, and report agent-process failures without blaming host connectivity. (#5945, #5967, #5977, #6001, #6004, #6008, #6010, #6140, #6154, #6163, #6209, #6259, #6273, #6274, #6746, #6836, #6838, #6849, #6890, #6958)
- File downloads and uploads now save on drives without hard links (such as exFAT and FAT), report plain-language refusal and failure reasons (including full disks, encoding requirements, and non-UTF-8 filenames), stop uploading to ended terminals, wait through agent restarts, handle slow chunked writes, bound attachment error banners without blocking clicks underneath, and keep messages intact across empty drops. (#6260, #6281, #6282, #6284, #6285, #6286, #6287, #6288, #6405, #6445, #6785, #6794, #7013, #7032)
- Custom commands declared as Codex sessions launch again without plain `codex` on `PATH` (fixing a v0.47.0 regression), using the login shell's `CODEX_HOME` or `~/.codex` for the per-session profile. (#5684)
- Codex wrapper checks now fail cleanly on password prompts without leaving background helpers behind. Built-in agents also support bare `--` in Custom permission flags and wrappers up to 256 words, repair corrupt Pi/OMP add-ons, accept Pi/OMP session file paths up to 4,096 characters, preserve Claude conversations after finished turns (notifying with the old ID if starting fresh), keep Grok restarts working across slow login shells and transient file reads, retry transient conversation-report reads, and let you override blocked-agent notifications in conversation. (#5680, #6005, #6185, #6188, #6202, #6204, #6220, #6221, #6231, #6358, #6361, #6362, #6365, #6366, #6367, #6997, #7001, #7014, #7015)
- In the session launcher and template editor, pasting invisible characters shows codes such as `<U+200B>` while keeping fields (including wrapper prefixes) editable and Undo intact, and normalizes pasted Windows line endings in initial prompts and post-clone commands. (#6325, #6936)
- Choosing **Start, and don't ask again on this host** now re-checks the checkout folder before saving the setting and before launching, asking you to review if the folder changed. (#6930)
- The session launcher now applies typed models on Launch or blur, waits for loading templates without clobbering edits, launches Grok Build and Antigravity (TUI) on Enter, preserves your form per session across failed **Replace with…**/**Restart with…**/**Clone** attempts, brings back failed quick launches, stops background launches from hiding recent setups, keeps folders tied to their verified host machine, restores folders after inspecting new environments, points to **Hosts** when a woken host needs attention, and prevents unseen wakes, accidental YOLO switches, or disappearing-button misfires. (#5939, #5942, #6069, #6128, #6147, #6178, #6222, #6224, #6225, #6226, #6227, #6304, #6322, #6323, #6324, #6336, #6368, #6369, #6370, #6371, #6391, #6392, #6424, #6440, #6441, #6551, #6552, #6591, #6592, #6594, #6595, #6598, #6649, #6650, #6682, #6704, #6705, #6707, #6710, #6716, #6752, #6767, #6811, #6814, #6817, #6826, #6861, #6923, #6970, #6971, #7006)
- Permission help in the session launcher no longer cuts off after eight lines, keeping the warning about how your own settings can loosen agent restrictions visible. (#7068)
- If a host suspends or stops just as you press **Launch** in **New** or **Clone**, the launcher now keeps your draft and shows the host's sleeping state so you can confirm with a second press before waking a billed sandbox. (#7069)
- When the launch folder cannot be changed, launcher search now ranks matching agents ahead of unavailable folders (showing folders as disabled in a new sandbox or container), while keeping usable recent setups ahead of parenthetical agent-name matches. (#7081)
- If the highlighted session disappears from the quick switcher, Enter now waits for you to choose again, and newly added templates no longer steal the highlight in the template launcher. (#6983)
- Launch templates and the quick switcher now validate folder paths, repositories, model IDs, slash-free names, and sandbox/container requirements on save, ask before deleting older non-undoable templates while keeping Undo visible, rename templates atomically with their shortcuts, isolate template shortcuts from previous launches, keep YOLO warnings across stacked templates and agent resume commands, and match sidebar sandbox/container and local-host names. (#6223, #6228, #6229, #6292, #6293, #6294, #6295, #6296, #6297, #6298, #6302, #6303, #6321, #6529, #6562, #6563, #6572, #6575, #6590, #6599, #6720, #6801, #6809, #6810, #6881, #6883, #6884, #6898, #6924, #6927, #6947, #6954)
- **Stop** and **Stop and suspend** now ask before ending a working agent or a live shell even with no extra terminal tabs open (one prompt covers marked sessions; **Skip session confirmations** still applies). (#7030)
- When Farhelm cannot send a **Stop**, **Suspend**, or **Stop and suspend** request (including while a session is being deleted or its deletion needs another try in **Hosts**), centered confirmation dialogs now stay open and explain why. (#7066)
- **Delete** now asks before removing interrupted sessions, bulk **Restart/Replace** asks once before replacing marked sessions, and Stop/Delete/Replace help warns about background jobs. Confirmations and session lists also stay accurate across hidden filters, vanishing rows, slow host actions (reporting late failures in **Notifications**), and failed deletes, while sidebar width, Shift-drag marking, unread dots, and host/status filters stay responsive. (#5814, #5832, #6144, #6145, #6177, #6208, #6210, #6214, #6215, #6216, #6309, #6310, #6311, #6312, #6313, #6314, #6315, #6317, #6426, #6447, #6448, #6600, #6602, #6603, #6604, #6605, #6690, #6713, #6714, #6717, #6718, #6719, #6816, #6822, #6827, #6828, #6831, #6832, #6834, #6839, #6841, #6887, #6889, #6892, #6896, #6937, #6969, #6987)
- Session status, unread marks, and alerts are now more accurate: opening, resizing, or restarting a session no longer marks it busy or unread, quick answers turn unread reliably, timed mutes expiring during sleep preserve unread output, startup host lists stay silent, narrow Claude Code questions are detected, `/model` commands no longer trigger premature missing-hook warnings, and queued ntfy alerts drop if you attend to the session first. (#6373, #6374, #6375, #6377, #6379, #6380, #6381, #6382, #6383, #6443, #6865, #6871, #6879)
- Session durability, backup restore, and Linux/macOS cleanup are now safer: launch records survive power loss and clean up after reboots, restoring older backups preserves newer attachments and recovers running agents and chats (checking work before Restart and clarifying OMP reporter status), failed starts keep sessions until cleanup succeeds, deleting hung sessions targets the right process, Linux sessions ask systemd to protect the supervisor and surviving processes under memory pressure, Delete rechecks systemd, and `sudo` processes that Farhelm cannot end are reported instead of claimed stopped. (#5983, #6090, #6097, #6181, #6182, #6183, #6212, #6331, #6360, #6363, #6851, #6910, #6967, #7009, #7020, #7022, #7024, #7025, #7027)
- Configuration **Export & import** now rejects crafted or oversized archives and enforces field limits (wrapper prefixes up to 16 KiB / 256 words and SSH host paths up to 4,096 bytes), keeps temporary export data out of shared `/tmp` and cleans up on quit, locks opt-in checkboxes during the save panel, refuses imports until the local host connects, clears permissions/credentials/tunnels for an imported entry matching this machine, blocks overlapping recipe/custom-agent actions during import, warns up front about trust and post-clone commands, and reports results on the right page. (#5969, #5972, #5984, #5987, #6007, #6070, #6146, #6261, #6262, #6263, #6265, #6266, #6267, #6425, #6550, #6708, #6739, #6780, #6788, #6793, #6804)
- After a configuration import (including one whose outcome cannot be confirmed), the host attention list now clears stale **Always update** errors and their **Try again** button. (#7036)
- In **Checkout Trash**, **Delete permanently** help now counts checkouts and unchecked entries separately and clarifies that an unchecked folder can stay on disk. Ready checkouts and Trash also recover from moved tags, Git hooks, `merge.verifySignatures`, removed folders, and undeletable spares, refuse checkout folders nested inside Farhelm's own trash or spare directories, tidy caches after preparation failures, ask before deleting a single checkout or retrying cleanup, skip already-removing items in **Delete all**, keep buttons and sizes steady while checking, and settle unconfirmed deletions once gone. (#5683, #5950, #6164, #6326, #6327, #6328, #6329, #6330, #6332, #6507, #6508, #6671, #6672, #6673, #6674, #6681, #6837, #6860, #6862, #6878, #6897, #6985)
- Choosing Save when closing **Settings** and then typing elsewhere no longer pulls focus back if a save fails (reporting where the error is even during search). **Settings** and **Host settings** also let you copy folder-trust and hook help text without toggling switches, persist turning folder trust off durably, finish saving switches before Host settings closes, clear stale errors on Discard, keep custom-agent saves from being overwritten by Discard, and avoid saving unchanged SSH addresses or misreporting first-time host connections. (#5779, #6160, #6415, #6417, #6420, #6540, #6542, #6544, #6546, #6547, #6549, #6888, #7019, #7042)
- When saving a checkout folder or post-clone command is refused in **Settings**, **Host settings**, or the launcher, Farhelm now keeps your text for correction (showing any value saved elsewhere for comparison) and clears the error on **Discard**. (#7067)
- Agent approval dialogs now show hidden-line counts, first-message headings, sandbox sizes and snapshot-prep billing, managed-checkout delete effects, Claude fresh-start commands, and visible escape codes for variation selectors; scroll to refusal reasons; return focus safely when dismissed; pause buttons when the card shifts; avoid moving keyboard focus when clicking command text; and clear stale tunnel or host-review messages cleanly. (#5993, #6150, #6151, #6152, #6184, #6192, #6280, #6300, #6306, #6319, #6568, #6815, #6824, #6880)
- Maximizing the desktop window immediately on first launch is now remembered for the next launch. (#7054)
- Confirmations, switches, and menus across the app now guard against accidental clicks and keystrokes: questions ignore confirms until shown on screen and require buttons to be in view, double-clicks and held keys cannot answer newly opened questions or leak into terminals, menus close when their items shift and guard Enter/Escape briefly afterward, switches ignore clicks if changed underneath, and Mac `Tab`/`Shift+Tab` moves between confirmation buttons even with Keyboard navigation off. (#5938, #5941, #5944, #5988, #5991, #6120, #6123, #6124, #6125, #6126, #6175, #6176, #6264, #6422, #6428, #6565, #6566, #6567, #6569, #6570, #6571, #6583, #6584, #6586, #6593, #6601, #6651, #6734, #6765, #6856, #6946, #7011)
- You can now drag the window by its title bar while a dialog is open without dismissing the quick switcher or **Keyboard shortcuts**. (#7076)
- Text entered with an input method (such as Chinese or Japanese) now stays inside the open dialog, menu, or question when a screen reader tries to focus a field behind it. (#7077)
- Screen readers and keyboard navigation now cover far more of the desktop app: top notices, disconnect screens, dictation status, update checks, dialog warnings, menu help, unavailable/busy controls, Settings hints, quick-launch pills, and reconnect cards are exposed to assistive technology, focus stays trapped inside open dialogs and cannot activate covered controls, focus rings show on disabled menu items, and notification lists, launcher errors, and **Open-Source Notices** scroll from the keyboard. (#5648, #6000, #6144, #6153, #6219, #6305, #6400, #6652, #6653, #6654, #6655, #6656, #6657, #6658, #6659, #6660, #6661, #6662, #6663, #6664, #6665, #6666, #6667, #6668, #6669, #6670)
- You can now use `Tab` with `Page Down` or `End` to scroll long dialog messages in **Settings**, **Add host**, and **Checkout Trash**, and the recipe editor in **Add host** keeps its buttons in view while scrolling. (#7079)
- Piping `farhelm agent sessions` (including `--json`), `farhelm licenses`, or `farhelm-desktop --licenses` to `head` or a closed pager now exits quietly instead of crashing. (#7040, #7056)
- CLI and agent commands no longer fail while waiting on approval with closed stderr, reject oversized links on the host before dropping the connection, report prompt-file length limits accurately for multi-byte UTF-8, escape invisible characters in `--json` output, show host names in `farhelm helm checkout-config`, name offending flags and explain `farhelm spawn` sandbox templates, and escape remote text in Farhelm's own logs. (#6092, #6299, #6698, #6699, #6700, #6701, #6702, #6712, #6922, #7005)
- In **Antigravity (Farhelm)** and **Codex (Farhelm)** chats, pressing `Enter` on `/model` or `/effort` after dismissing the menu with `Escape` now reopens the choices (or keeps your draft and explains why the list cannot open). (#7087)
- When another window clears a chat again while you are disconnected, messages you typed during the first `/clear` now return to you instead of being sent into the later conversation. (#7088)
- If SSH exits with status 255 after a host prints a greeting before Farhelm starts, the connection error now notes the early output and suggests checking shell startup files (for both direct SSH and SSH container connections, keeping the greeting itself in private **Hosts** details). (#7089)
- When using an input method in a growing text box, the form now keeps the line you are composing in view as you edit, revise, or cancel text while still letting you scroll away between edits. (#7090)
- Adopting a replacement host now removes obsolete setup or Update advice meant for the previous machine after a failed run while keeping the step history and failure reason. (#7091)
- If a host prints a greeting before SSH exits with status 255 during Setup, Update, or Uninstall, Farhelm now shows a short excerpt alongside the SSH error in the app so you can spot shell startup output interrupting the check. (#7094)
- **Settings → Export & import** now keeps the last import result visible when you cancel the file picker and records export or file-check failures before resuming a pending Settings close. (#7097)
- When a template sequence switches to another host or environment and back while the session launcher is checking a checkout folder, Farhelm now discards the stale check and checks the folder name again. (#7102)

#### 🗑️ Removed

- `farhelm spawn --parent` no longer records which session started another (commands that still pass it keep working, though retrying a pre-update spawn that paired `--parent` with an idempotency key is refused instead of replayed). (#6086)

</details>

## v0.47.0 - 2026-12-14

### 💬 General release commentary

- Progress has been slow since the last release because of some real-life issues, which led to me having very little time or ability to use a computer. Rate of progress should slowly increase over the next few weeks.

### 💥 Breaking

- **Farhelm no longer stores or sends Claude Code or Codex subscription logins to remote environments.** The motivation for this change is to not take on any risk on behalf of the users with respect to the terms of service. Automatic tunneling is still supported, so if you are using an API endpoint or a load balancer, you can continue to get that set up automatically by Farhelm by configuring the appropriate ports. If you are using recipes (with Podman container or Tensorlake sandboxes) and those used inference credentials provisioned by Farhelm, sign in directly on the host or switch the recipe to an API endpoint. (#5218, #5221, #5313)
- **Farhelm no longer supports Cursor for new sessions because [Cursor is part of Grok Build](https://grok.com/news/cursor-is-now-grok-build).** Running sessions stay open, but you’ll need to choose another agent in “Replace with…”, in Cursor templates and in scripts that use `--agent cursor`. (#5297, #5497, #5498, #5499)
- **Codex sessions are now spawned somewhat differently.** To pass session settings to Codex without modifying your `config.toml`, Farhelm previously used the `-c` command line option.  Codex has deprecated `-c`, so Farhelm now uses temporary per-session `--profile` files instead. If your Custom permission flags include `-p` or `--profile`, remove them with “Replace with…” before restarting. If you launch Codex through a script, make sure it passes `codex app-server` through. Sorry, I did not find a way to do this cleanly that doesn't break some use cases given the limitations of the Codex TUI command-line interface. (#5402, #5406)

### 🚀 Added

- **Experimental direct integration for Antigravity via ACP.** You can now launch Antigravity using the Agent Client Protocol alongside the existing terminal mode, with a local terminal-styled interface, inline tool-approval prompts, and hopefully, very precise detection of when the agent is waiting. This is experimental and labeled as such in the launcher and session view; raw terminal mode remains unchanged. Feel free to try it out and send feedback, but do not expect it to meet your expectations today - I do not yet recommend this for daily driving. (#5245, #5246, #5247, #5248)
- **You can now export and import your Farhelm configuration to move between laptops.** Open Settings → Export & import to save a configuration file (with an opt-in, unencrypted option to include saved credentials) and import it on another machine, replacing that installation's active configuration while keeping its own identity and local sessions. Currently, importing is only guaranteed between the exact same Farhelm version (cross-version imports warn and let you try anyway), and per-app desktop preferences like automatic updates and window layout are not included yet. (#5568, #5575, #5582)
- **Ordinary SSH hosts can now use your named credentials.** In any SSH host's settings, you can assign a saved GitHub token or Claude Code and Codex API endpoint from Settings → Credentials, and replacing a token pushes the update to connected hosts automatically. (#5226, #5234, #5329, #5332, #5336, #5339, #5444)
- **You can now set quiet hours for ntfy alerts.** Choose a local-time hour range in Settings to automatically lower or silence ntfy alert priority during off-hours. (#5179, #5180, #5521)
- **Cmd+T and Cmd+W now open and close individual terminal tabs like in a typical terminal emulator.** Pressing Cmd+W on the main agent tab still deletes the session. (#5164, #5166, #5205, #5392)
- **Overflowing terminal tabs now stay visible and easy to reach.** Opening or switching to a tab brings it into view automatically, and overflow controls let you navigate all open tabs in a session. (#5176, #5177)
- **Hovering a file path over 100 MB now explains why it cannot be downloaded, and standalone terminal file paths stay clickable in some conditions where they previously were not.** (#5378, #5389)

### 🔄 Changed

- **Blocked-agent alerts now use the red waiting indicator and sound instead of the navigation bell.** A configurable grace period in Settings also gives you a few seconds to switch to or interact with the session before an ntfy alert is sent. (#5172, #5174, #5178)
- **Guarded Codex sessions ask Codex to review eligible actions for you.** In other words it uses the "approve for me" mode, instead of asking every single time. (#5293, #5406)

<details>
<summary>All changes</summary>

#### 💥 Breaking

- Farhelm no longer stores or sends Claude Code or Codex subscription logins to remote hosts, removing saved logins, switching affected recipes to None, and clearing old Claude tokens on next connect. You now sign in directly on those hosts or use an API endpoint, while any existing Codex login file (`~/.codex/auth.json`) stays until you sign out in Codex. (#5218, #5221, #5313)
- Farhelm no longer offers Cursor for new sessions because [Cursor is part of Grok Build](https://grok.com/news/cursor-is-now-grok-build). Running Cursor sessions stay open, while **Replace with…**, Cursor templates, and `--agent cursor` scripts need another agent or a standalone command with no agent type, `{farhelm_args}`, or resume command. (#5297, #5497, #5498, #5499)
- New Grok sessions now require Grok Build 2.x (`grok update --channel unified`) and use **Grok Build 2.x** (`--agent grok-build`), refusing `--agent grok` and shadowing any custom agent named `grok-build` on the CLI. Existing Grok 1.x sessions stay attached as **Grok (old)** without **Restart**, and saved Grok templates need editing before reuse. (#5306)
- Codex sessions now use a temporary `--profile` file in Codex's folder instead of `-c`, so `-p` and `--profile` are refused in Custom flags and saved sessions with them fail on **Restart** or **Replace** until edited with **Replace with…**. Launches needing a profile fail if `codex app-server` cannot report the folder (affecting wrappers and custom commands without `codex` on `PATH`), container wrappers or inline `CODEX_HOME` miss profile settings unless the path is shared, and agents cannot clone or spawn from pre-v0.47.0 Codex sessions where YOLO prompts are on. (#5402, #5406)

#### 🚀 Added

- You can now try experimental **Antigravity (ACP)** sessions (`--agent antigravity-acp`, marked Experimental in the launcher) with a transcript view, inline approvals, exact Waiting status, slash commands (`/clear`, `/model`, `/effort`), mid-turn prompts, and a host-side prompt queue. `antigravity-acp` is now reserved on the CLI, checkouts cannot prompt for credentials, **Restart** only resumes an existing conversation, and `/model` or `/effort` changes last until the agent stops. (#5245, #5246, #5247, #5248, #5276, #5277, #5278, #5279, #5280, #5281, #5283, #5284, #5285, #5286, #5287, #5294, #5298, #5299, #5301, #5319, #5321, #5327, #5330, #5333, #5335, #5337, #5338, #5341, #5348, #5350, #5351, #5352, #5353, #5354, #5355, #5360, #5362, #5363, #5364, #5367, #5371, #5374, #5382, #5387, #5388, #5391, #5395, #5401, #5403, #5407, #5418, #5426, #5437, #5450, #5456, #5459, #5464, #5469, #5477, #5491, #5508, #5520, #5525, #5526, #5530, #5532, #5533, #5535, #5536, #5539, #5540, #5541, #5542, #5543, #5545, #5547, #5548, #5549, #5551, #5553, #5556, #5557, #5558, #5560, #5563, #5565, #5571, #5573, #5574, #5579, #5581, #5584, #5585, #5586, #5605, #5607)
- **Settings → Export & import** can now move your configuration to another machine running the same Farhelm version, keeping its identity, local sessions and local permission switches. Credentials are optional and unencrypted in the export, and importing without them clears saved credentials, the Tensorlake API key and the ntfy token and topic. (#5568, #5575, #5582)
- You can now assign saved GitHub tokens and Claude Code or Codex API endpoints to ordinary SSH hosts in host settings, and replacing a token updates connected hosts automatically. GitHub tokens on SSH hosts are passed only as `GH_TOKEN`, and removing or uninstalling a host leaves delivered credential files behind until a Farhelm connects again. (#5226, #5234, #5329, #5332, #5336, #5339, #5444)
- You can now set quiet hours for ntfy alerts in **Settings → Notifications** to lower alert priority or drop alerts during a local-time hour range on the helm's clock (off by default). **Send test** reports whether quiet hours applied and still sends at normal priority when quiet hours are set to Off. (#5179, #5180, #5521)
- In an open session, `Cmd+T` now opens a new shell tab and `Cmd+W` closes the active shell tab while `Cmd+W` on the main tab still deletes the session. Deleting a single session with open terminal tabs now always asks for confirmation even with **Skip session confirmations** on, though bulk **Delete** on marked sessions still follows that setting. (#5164, #5166, #5205, #5392)
- When terminal tabs overflow the tab strip, the main tab stays pinned on the left while shell tabs scroll and active tabs scroll into view automatically. Overflow controls let you scroll or pick and close any open tab from a list. (#5176, #5177)
- Hovering a file path over 100 MB in a terminal or Antigravity (ACP) reply now shows a card with its host, path, and size marked "too large to download (100 MB limit)" instead of staying silent. (#5389)
- `farhelm agent hosts` now shows a `TAILSCALE` column (`yes` or `no`) in its plain-text table, matching `--json`. (#5161)

#### 🔄 Changed

- Blocked agents (`farhelm agent notify`) now trigger the red waiting dot and sound instead of a bell notice, and **Ask agents to notify when blocked** now works without ntfy. A new 10-second ntfy **Grace period** (shifting waiting alerts to about 13 seconds unless set to Off) cancels alerts if you attend to the session first, and old blocked bell notices are cleared on upgrade. (#5172, #5174, #5178)
- Guarded Codex sessions now ask Codex to review eligible actions inside the workspace sandbox, overriding a personal manual-review setting (reviews may use extra model calls). Pre-v0.47.0 Guarded Codex sessions also gain this automatic review on their next **Restart** or **Replace**. (#5293, #5406)
- The desktop app uses less CPU when many sessions are running by batching working-session activity timestamps and polling hosts every 30 seconds instead of every 3. A working session's "last active" age can now lag by up to two minutes, an unresponsive host can take up to a minute to show unreachable, and host clock skew over a minute can briefly affect unread dots. (#5111, #5113, #5117, #5120, #5427)
- `farhelm agent` and `farhelm spawn` now refuse free-text options missing a value instead of reading the next flag as the value. Values starting with `-` now use `=` (such as `--title=-draft`) or follow `--` for positional arguments, except `--prompt` and `--prompt-file -`. (#5163)
- Hovering a downloadable file over 10 MB in a terminal now shows "too large to copy contents" instead of silently dropping the copy hint. (#5162)
- Approval cards for agent requests that launch a session into an existing conversation now display the full conversation ID on its own row. (#5316)

#### 🔧 Fixed

- Farhelm recognizes updated Claude Code, Codex, and Antigravity screens again. Opening Claude Code's `/model` picker no longer marks the session as waiting, and Codex and Antigravity workspace-trust prompts are detected again. (#5252)
- Claude Code sessions now return to Idle after a background agent finishes and Claude replies, even when the reply leaves the old waiting line visible. (#5296)
- After **Restart** starts a Claude Code session fresh with no saved conversation, **Restart** now stays unavailable until the new Claude reports its conversation ID so repeated restarts cannot discard the new conversation. (#5202)
- The session launcher now suggests current Antigravity Gemini models (Gemini 4 Neon, Gemini 4 Carbon, and Gemini 4 Hydrogen) instead of removed models. Saved commands or templates naming an old model without an explicit agent now ask you to pick an agent. (#5217)
- **Stop** and **Delete** now end commands started by new OpenCode 2.x sessions instead of leaving them running until another session stops. Custom commands and wrappers must pass through `--standalone` (which conflicts with `--server`), and running sessions keep their old behavior. (#5295)
- Choosing a model for a new OpenCode 2.x session no longer makes OpenCode exit with an unrecognized flag. If the host or a wrapper already sets `OPENCODE_CONFIG_CONTENT`, leaving **Model** blank avoids an early exit, and **Replace with…** rebuilds older sessions' commands. (#5302)
- Standalone terminal file paths now stay clickable next to punctuation-ended lines, box-drawing or ASCII dividers, and other `~/` paths instead of being wrongly joined across lines. Paths wrapped right after `.`, another sentence mark, or `:` are no longer joined. (#5378)
- A slow Shift-Cmd-click file copy from a terminal no longer overwrites something you copied inside Farhelm while it was loading, showing "Copy skipped: a newer copy was started" instead. A refused second copy no longer cancels the first. (#5203, #5515)
- A terminal's file status line now keeps a copy failure visible when a download finishes behind it, and returns to "Downloading…" once a copy message clears while a download is still running. (#5509)
- A terminal tab whose terminal host was force-ended no longer stays in the tab strip or blocks **Stop** and **Delete** while leftover process cleanup retries. (#5489)
- Closing a terminal tab now follows the **Skip session confirmations** setting that was on screen when you pressed, and `Cmd+W` pressed just as a session becomes unavailable no longer deletes the session before its card appears. (#5519)
- **Stop and suspend** on a sandbox or container session with no open terminal tabs no longer claims it will close terminal tabs. (#5488)
- A terminal or Antigravity (ACP) stream that keeps sending undecodable messages now stops after six retries with an error line and **Reconnect** button instead of reconnecting forever. (#5527)
- In the Mac app, clicking or Cmd-clicking a terminal `localhost` link before Farhelm knows the session's host or paints the remote tunnel preview now refuses with an explanation instead of opening the wrong service. (#5331, #5337)
- Clicking a link in a terminal or Antigravity (ACP) reply is now refused with an explanation when its destination box is partly covered by the quick-launch indicator, bottom launch status, or a tooltip. (#5555)
- In the Mac app, tunnel errors that happen while viewing another session now stay visible when you return until dismissed, and the busy-tunnel message no longer vanishes as soon as an in-flight close finishes. (#5529, #5561)
- In the Mac app, renaming a host now updates its open sessions' tunnel hovers, list, button, and error messages right away. (#5570)
- In the Mac app, the first-tunnel security warning now stays open while saving your **Allow tunnels** choice so any save error appears in place for retry. (#5580)
- In the Mac app, screen readers can now read the full **Allow tunnels** security warning, and `Shift+Tab` from **Cancel** moves focus to the warning for keyboard scrolling. (#5340)
- Uninstalling Farhelm from a remote Mac now stops if mounted volumes cannot be listed, preventing accidental deletion of files on a volume mounted inside Farhelm's installation folder. (#5322)
- Automatic remote-host updates now run in their own single-host slot so slow background updates no longer stall manual **Add host**, **Update**, **Uninstall**, or new sandbox and container launches. Updates whose SSH sign-in check just succeeded still start right away without taking those slots. (#5425)
- A host left at **Sign-in needed** now stays there across helm restarts and after a failed Tailscale toggle instead of re-prompting at every launch. Hosts already waiting before upgrading are tried once more. (#5204, #5438)
- Changing a host's destination while Farhelm is still checking the old one no longer stamps the old destination's refusal onto the updated host. (#5432)
- A host needing a required update now keeps its **Update required** row and **Update** button in the attention list (and stays red when blocked) even when credentials failed to deliver or a prior update failed. (#5447)
- Credential delivery failure messages now name a renamed host by its current alias instead of its old name or address. (#5440)
- New sandbox and container launches whose combined title, command, and prompt exceed 64 KiB are now refused before creating the environment, avoiding unnecessary sandbox billing. Checkout launches right at the limit can still be caught after creation once host paths are known. (#5428)
- The Trash button now keeps rechecking a host freeing disk space even after a transient read failure instead of staying stuck in its removing state. (#5200)
- Bulk **Restart/Replace** now skips marked sessions whose conversation just became resumable or that were unavailable on screen even if their host reconnects as you click. (#5317, #5334)
- **Delete** and **Replace** now refuse to close a terminal tab opened after the session showed no open tabs, even when confirmations are skipped. (#5325)
- The ntfy note in **Settings → Notifications** now discloses that blocked-agent alerts include the agent's own reason text. (#5201)
- The helm now finishes a `farhelm agent notify` alert even if the host disconnects mid-request, and over-long notify reasons consistently report the 500-character limit. (#5434, #5439)
- Pressing Enter on a highlighted template or recent setup as the launcher window narrows now warns that the choice is no longer available instead of dropping Enter or acting on the wrong session. (#5320, #5475)
- **Replace with** no longer replaces a session before a loading template or in-flight session operation finishes displaying. (#5328)
- Answering **Start, and don't ask again on this host** on a YOLO prompt now keeps the launcher open until the setting saves and clears stale launch refusals when their panel closes. (#5479, #5481)
- Answering **Start, and don't ask again on this host** when a sandbox or container suspends now saves the setting and wakes the host to launch on verified hosts instead of aborting. (#5487)
- Highlighted recent setups in the launcher now show their full scrollable wrapper prefix below the results. (#5467)
- Custom agents sharing a display name now show their ID in parentheses in recent setups, and right-to-left text in saved launcher values no longer scrambles surrounding labels. (#5473, #5503)
- Arrow-key selection in the launcher's model list now stays on the same row as models load. (#5504)
- Clicking a launcher search result that disappears mid-press no longer activates the row that shifts into its place. (#5517)
- In **Templates**, pressing Delete as a template finishes saving or clicking field controls as another template opens can no longer delete or edit the wrong template. (#5324, #5506)
- Command templates can no longer be saved declaring Bash, Zsh, or Antigravity (ACP) in **Templates** or the CLI. (#5522)
- Hidden characters in a template's Custom approval flags now display as visible read-only escapes in the template editor. (#5423)
- On macOS, closing button-opened dialogs and menus now returns keyboard focus to where it was before (such as your terminal) instead of the clicked button. (#5208)
- Marked-session actions such as Pin, Mute, Mark read, or moving to an existing group now keep keyboard focus in the terminal. (#5505)
- **Keep editing** or Escape on Templates' unsaved-changes prompt now returns focus to the field you were editing. (#5550)
- A refused host removal now keeps focus where you moved it, and launcher template shortcuts that remove the focused control send typing to the search box. (#5207, #5209)
- When Settings stays open on close after a refused save or missed credential delivery, it now scrolls to the reason. (#5470)
- **Discard** on Settings' close prompt now switches to any draft that changed while the prompt was open, and saving on close no longer closes over an active leftover sandbox or container delete. (#5478, #5483)
- Settings search now keeps your selected row when custom agents change in the background. (#5476)
- Held clicks on a custom agent's Save or Discard button in Settings now stay bound to that page. (#5453)
- Pressing Space after a workspace-trust change fails to save can no longer turn trust on unintentionally. (#5310)
- **Rename** now shows hidden characters in existing session or group titles as visible escapes such as `<U+200B>`. (#5507)
- The Welcome dialog (**Help → Welcome**) no longer shows the inert `⌘N` hint on **Start a session**. (#5510)
- Screen readers now announce the header hints in the quick switcher and template list as one sentence instead of loose key names and words. (#5486)
- `farhelm custom-agent report-conversation --help` now prints help instead of nothing, and `--prompt-file -` fails immediately on invalid flags instead of waiting on stdin. (#5165)
- `farhelm agent clone` refusals now suggest only **Clone** instead of destructive **Replace with**. (#5495)
- The fresh-install feedback hint now points to the `?` button at the bottom of the navigation rail, and CLI help no longer includes internal spec references. (#5394)

</details>

## v0.46.0 - 2026-11-27

### 🚀 Added

- **You can now get ntfy alerts when an agent gets blocked, alongside more reliable waiting-for-answer alerts.** In Settings → Notifications, enable waiting and blocked alerts separately, optionally describe what counts as blocked, and Farhelm will instruct supported agents to notify you when they cannot finish what you asked. This has some rough edges still and will improve over the next few releases, but if you find yourself often frustrated coming back to a session only to find the agent stopped and made no progress for two hours, you may be interested in giving it a shot. (#5118, #5125, #5135)
- **You can now restart or replace multiple stopped sessions at once.** Select several stopped sessions in the session list and use the Restart/Replace button in the selection bar to restart sessions that can resume and replace the rest together (non-resumable sessions with an open terminal tab are skipped unless Skip session confirmations is on). This makes resuming work after a remote host rebooted considerably less infuriating! (#5065, #5072)
- **Right-click any session now opens its action menu.** Same behavior as clicking the "..." always did. When multiple sessions are selected, you get a menu of actions that can be taken on the entire selection. (#5090, #5143)
- **You can now Shift-Cmd-click a file path in the terminal to copy its contents to your clipboard.** Plain click still downloads the file and Cmd-click still opens allowed types. (#5121, #5124)
- **You can now press Shift-Cmd-V to paste clipboard text as a file.** Farhelm uploads the text to the session's host and inserts the file path into the terminal instead of pasting the text directly. (#5123)
- **You can now switch between terminal tabs with keyboard shortcuts.** In an open session, press Cmd+Shift+[ and Cmd+Shift+]. (#4983)

### 🔄 Changed

- **"Replace with" action is now more restrictive and clearly defined.** It's sole purpose is to replace the _agent_ (kind of harness, permissions, model) etc in place in a new fresh conversation but on the same host, same checkout, same repo, etc. Use Clone when you want to move to a different folder, repo, host, etc. This was the original intent, but was never made particularly clear or consistent. (#5081, #5142)
- **Terminal tab close buttons now appear on the left on hover.** Previously there was a close button to the right (always visible), which was easy to accidentally click instead of the + button used to open a new terminal tab. (#5096)
- **Hovering over a detected file path in a terminal now shows a hover card only when the file can actually be downloaded, instead of popping up errors for missing paths, folders, or other non-downloadable targets.** This should avoid the feeling of "hover spam" and hopefully reserve hover cards to cases where they are actually useful. (#4777)
- **GitHub repository suggestions have been simplified.** There is now a simple history kept globally for your entire Farhelm based on past session launches. The previous system was more complicated and probably not worth describing. (#4928, #4938, #5051)

### 🔧 Fixes worth highlighting

- **Restarting a Claude Code session prior to initiating the first turn no longer fails in in a confusion way (e.g. "No conversation found").** (#5131, #5137)

<details>
<summary>All changes</summary>

#### 🚀 Added

- An agent that gets blocked can now notify you with `farhelm agent notify "<what is blocked: why>"`, which adds a notice for that session and host in the Notifications bell and sends an ntfy alert when **Agent is blocked** is on under ntfy alerts in **Settings → Notifications**. With that switch on, Farhelm asks Claude Code, Codex, Muse Code, Goose, Pi, and OMP to run the command before stopping blocked in sessions started or restarted after you save, using either Farhelm's default wording or your own description of what counts as blocked. (#5125, #5135)
- When every marked session in the session list has stopped or ended, a new **Restart/Replace** button beside **Stop** restarts sessions that can resume their conversation and replaces the rest with fresh sessions using the same settings. With confirmations on, non-resumable sessions that still have an open terminal tab or a program that may still be running are skipped with a note on their row; **Skip session confirmations** replaces them too. (#5072)
- A session's row in the session list now shows "Restarting on" with the host name and elapsed seconds once a **Restart** takes longer than two seconds, matching **Replace**. (#5065)
- You can now right-click a session in the session list to open its actions menu at the pointer, right-click a group header for the group's menu, or press `Shift+F10` from the keyboard. With multiple sessions marked, right-clicking a marked session opens a menu for the whole selection (including **Restart/Replace**, **Stop**, and **Delete**), while right-clicking an unmarked session opens only its own menu without clearing the marks; backing out of **Stop**, **Delete**, or **New group…** from that menu returns keyboard focus to where it was before. (#5090, #5143)
- You can now Shift-Cmd-click a file path in the terminal to copy its contents to your clipboard without saving anything to Downloads. Plain click still downloads the file, and Cmd-click still opens allowed types. Copying works for UTF-8 text files up to 10 MB and for PNG, JPEG, WebP, GIF, BMP, TIFF, and ICO images. (#5121, #5124)
- You can now press `Cmd+Shift+V` or choose **Edit → Paste via File Upload** to upload clipboard text as a file and insert its path into the terminal. (#5123)
- You can now switch between terminal tabs in an open session with `Cmd+Shift+[` and `Cmd+Shift+]`. (#4983)
- When there are no sessions, the empty main pane now welcomes you with actions to start a session, add a remote host, open the first-session guide, or send feedback, replacing the old startup Welcome card. **Help → Welcome** opens the same actions whenever you need them. (#5012, #5018)
- Agents can now ask for a Tailscale host when adding a host with `farhelm agent host add --tailscale`. The approval card and **Add host** dialog show the option, and you can still turn it off before adding the host. (#5126)
- Hovering over the fixed host in **Replace with** or **Restart with** now shows its name in a tooltip, and Bash and Zsh identify themselves as shells to screen readers in the session launcher. (#4814)

#### 🔄 Changed

- **Replace with** now replaces only what runs in a session (the agent or command, model, effort, permissions, wrapper, prompt, and title) and always stays on the source session's host and in its folder or managed checkout, with recent setups disabled and templates naming another folder or repository refused. **Clone** is for starting a session in a different folder, repository, or host, and the helm enforces the same rule for direct API callers too. (#5081, #5142)
- Terminal tab close buttons now live in the leading icon slot on the left of each shell tab and appear on hover, keyboard focus, or while closing without shifting the tab strip. The **New terminal** (`+`) button now stays pinned at the right end of the tab strip so double-clicking it cannot land on a new tab's close button and it stays in view when tabs overflow, falling back to following the last tab only in the narrowest panes. (#5096)
- Hovering over a file path in a terminal now underlines it and shows its hover card only after the host confirms the file can be downloaded. Missing paths, directories, unreadable files, files over 100 MB, and paths on unreachable hosts show nothing instead of an error card. (#4777)
- Managed checkout now suggests repositories from a single launch history kept across your entire Farhelm instead of scanning host directories, including when starting a new sandbox or container, and carries over retained history when you upgrade. If the history cannot be loaded, the launcher says so and still lets you type `owner/repo`. (#4928, #4938, #5051)
- Farhelm now applies workspace trust automatically to supported agent launches in a session's own sandbox or container, while respecting custom trust overrides in Codex and Antigravity flags. On local hosts, SSH hosts, and persistent hosts created with **Add host**, workspace trust continues to follow Settings, and trust hints offer Settings only on hosts where its switch applies. (#4955, #4958, #5043, #5046, #5049)
- ntfy alerts for an agent waiting on you now arrive about 3 seconds after it starts waiting instead of 10, and **Settings → Notifications** now has an **Enable ntfy alerts** master switch with a separate **Agent is waiting for an answer** switch (kept on for existing configurations) that lists which agents' questions Farhelm can see. A note beside **Send test** says when alerts are saved off or when the form has unsaved changes. (#5118)
- The session switcher and template launcher now share the session launcher's search layout: the switcher shows each session's agent, host, status, and recent activity with search examples when empty (and announces its key hints as one sentence to screen readers), and the template launcher marks templates that need more choices before starting. **Rename** and group renaming now open straight into the title field with session details underneath. (#4985, #4991, #4997, #5001)
- **What's new in Farhelm** now uses the session launcher's look, showing your upgrade range, highlight category counts, and each release's total change count, with colored category marks and bold headlines where present. (#5008)
- Closing Settings while a switch, form save, test, key clear, or credential or custom agent delete is still running now waits for the helm's answer instead of closing over it. If the helm refuses, or if a replaced credential could not reach every host, Settings stays open on the relevant page with the reason; recipe builds and deletes, leftover cleanup, and **Create SSH key** continue in the background without holding Settings open. (#5104)
- Closing **Add host** while its new recipe is still saving now waits without asking whether to save over the in-flight save and keeps **Add host** open once the recipe finishes saving. When **Create SSH key** in **Settings → Tensorlake** outlasts the helm's reply limit, Settings checks the account once and then tells you to select **Create SSH key** again in a few seconds instead of polling for half a minute. (#5105)
- Custom agents can no longer report a conversation ID starting with `claude:`, matching the other prefixes Farhelm reserves for built-in agents (`pi:`, `omp:`, `codex:`, and `grok:`). Existing custom-agent sessions with a stored `claude:` ID no longer offer **Restart**. (#5131)
- Each `written` line in a session's diagnostic hook log now appends a tab and `event=<name>` when the agent reported the callback event (such as `Stop`, Grok's `UserPromptSubmit`, or Antigravity's `SessionStart`). (#4797, #4806)

#### 🔧 Fixed

- Restarting a Claude Code session before your first prompt now starts Claude fresh in the same directory instead of failing with "No conversation found" and an empty terminal, and conversations whose file was removed later start fresh the same way (**Restart with** runs the replacement command). Sessions captured by an earlier release resume unchecked as before, and a wrapper that gives Claude its own view of its home directory causes every **Restart** to start fresh. (#5131, #5137)
- Codex sessions can now be resumed with **Restart** after you fork a conversation (including forks offered when resuming a conversation open in another app) and when resuming conversations started through Codex's shared background app-server. (#5127, #5128)
- Container recipe images no longer keep the proxy settings (including proxy passwords) of the container host they were built on, so new containers no longer start with them. Recipe images built by an earlier release keep those settings in Podman storage until the recipe is rebuilt. (#5095)
- **Stop** and **Restart** now end an agent that kept running after its terminal host was killed outright, as **Delete** already did, so an agent that ignores hangup can no longer survive **Stop** or run alongside a restarted agent. (#5083)
- Farhelm now uses a private SSH socket directory for each Tailscale destination so a folder created by another account cannot block connections, and retires old shared SSH connections when a Tailscale host's destination changes or the host is removed. (#4957, #4962)
- Claude Code now skips its first-run walkthrough on hosts created from recipes when valid Claude credentials are configured or already present in the recipe image. (#4943)
- Farhelm now applies Claude Code's workspace trust and shows its trust hint only when launching Claude Code as the agent, leaving Claude's settings alone for other agents in new managed checkouts and for custom-command or older `claude` launches. On a host whose supervisor has not updated yet, archiving a new managed checkout created for Claude Code leaves its trust entry in place until the host updates. (#4871, #4992)
- Farhelm skips automatic Claude workspace trust and explains why in the terminal when `CLAUDE_CONFIG_DIR` is a relative path. (#4902)
- **Restart** and named conversation starts now use the intended conversation for new Antigravity sessions whose Custom flags contain `--`; sessions saved by an earlier release keep their original Restart command. (#5021)
- Agent-requested trusted Antigravity launches now show and use the same resolved folder on the approval card, and agent-requested checkouts keep their Claude trust choice while waiting for approval or environment startup. (#4895, #4900)
- Farhelm now offers **Restart** after you reopen a Farhelm-started Goose conversation by session ID, provided it can still report its identity. (#4951)
- When Farhelm corrects the conversation it follows for Grok or a custom agent, the notice now explains that an earlier **Restart** could have opened the previous conversation. (#4805)
- Pressing Enter during checkout setup no longer starts the missing-conversation-report warning timer before the agent starts, and sessions started with Resume off no longer get the missing conversation-hook warning. For Grok and Antigravity, Farhelm also reports an invalid UTF-8 hook configuration path while still starting the session. (#4908, #5028)
- The conversation hook hint can appear again after the app reconnects when it was hidden only for one occurrence or saving **Don't show again** failed, and turning off a workspace trust hint clears any earlier dismissal error even if you turn the hint back on. (#4859, #4863)
- Restart and recovery messages now isolate right-to-left hook setup errors from surrounding instructions and show hidden characters as visible codes in the desktop app and to screen readers. (#5024)
- Pi's Settings page now explains that its switch approves project settings and extensions, workspace-trust help for Codex, Muse, Pi, and Antigravity explains when the setting applies to agent-requested launches, and Settings search includes the agent name when announcing agent-page results to screen readers. (#4866, #5010)
- An agent-requested **Restart** approval card now explains that workspace trust comes from the session's saved launch rather than current Settings. (#5049)
- The session launcher now remembers wrapper prefixes separately per custom agent and loads each agent's own wrapper when switching between custom agents by hand or through a template. Deleting a custom agent forgets its wrapper, and a wrapper remembered before this release for all custom agents together is not carried over. (#5073, #5074)
- When **Restart with** turns a custom agent's conversation reporting on or off, reports arriving as the restarted agent starts now follow the new setting immediately, and the reply reflects the updated **Restart** availability. (#5071)
- **Restart** keeps a running custom agent alive if the replacement command's `~/` path cannot be resolved, and new sessions catch the same problem before allocating a checkout. **Restart with** also updates if a custom agent's registration stops supporting resumption while the launcher is open, and directs sessions without a stored resume command to **Clone** or **Replace with**. (#4941, #4946)
- Deleting a custom agent in Settings now uses the shared inline question naming the agent with focus on **Cancel**, lets Escape cancel the delete instead of closing Settings, and drops the unanswered delete question when you choose **Save** on closing Settings. (#5075)
- Deleting a custom agent in Settings discards its unsaved edits so closing Settings cannot offer to re-register it, Settings explains when a custom agent save or delete cannot start because another change is pending or the helm is unavailable (keeping your draft to retry), and **Save** keeps keyboard focus while an update is in progress. (#4899, #4906, #5000)
- Settings now shows the helm's error when loading custom agents fails (keeping the last list visible on a failed refresh), and Settings search can find registered custom agents by name, ID, or command. (#4915, #4919)
- In custom agent Settings, every unsaved field including capability checkboxes now shows an unsaved dot, long names fit on one line in the page heading, and right-to-left names and commands keep their own text direction in tooltips and command previews. (#4890, #4912)
- The session actions menu, quick switcher, recent setups, and YOLO confirmations now display a custom agent's current registered name (falling back to its saved ID if deleted, with long names shortened in the launcher's Custom group), recent setups can be found by name or ID, and screen readers hear the declared agent in the launcher's Command-tab action. (#4817, #4935, #4950)
- The session launcher keeps a selected custom agent visible while its registration list is loading, unavailable, or deleted (explaining why Launch is waiting and keeping **Restart with**'s conversation field visible), prevents Enter on a disappeared chip from launching another agent, keeps renamed matching agents highlighted in search, and explains when a quick-launch template's custom agent was deleted without waking a suspended host. Screen readers also distinguish Model and Effort errors separately. (#4810, #4827, #5029)
- Picking **Effort: Default** from launcher search clears a custom agent's effort field, switching to a built-in agent keeps supported effort choices and notes when unsupported ones are cleared, switching to a custom agent that escalates to YOLO outlines the YOLO pill, and applying another custom-agent template dismisses an earlier escalation warning. (#4824, #4932)
- Launch templates now reject invalid custom-agent models on save (while letting already-saved templates be opened and corrected), refuse saving generic Custom on the Agent tab, require a registration before custom-agent quick launch, preserve a standalone custom effort value without choosing an agent, and treat custom command templates as YOLO consistently in both the desktop app and the CLI. (#4846, #4853, #4920, #4924, #4930)
- `farhelm agent create`, `farhelm spawn`, and template commands now refuse `--model` without a value instead of treating the next option (such as `--yolo`) as the model name; a hyphen-leading value now goes after `=`, as in `--model=-fast`. Mistyped `--agent` values now list available agent types even when other flags are present, and `farhelm agent create --help` explains when a recipe or the agent's own environment supplies the host. (#4834, #4861, #5129)
- **Stop** now refuses sessions whose latest launch was never confirmed (including an interrupted create or an ambiguous failed **Restart**) instead of reporting success while an agent may still be starting; it stops nothing, terminal tabs included, and points you to **Delete** or **Restart**. (#5091, #5141)
- If a session is deleted while **Restart** is still starting its replacement agent and cleanup cannot finish, the supervisor now records the leftover cleanup (even if no sessions remain) and finishes it at its next startup, settling any in-flight launch, ending a still-running replacement terminal host, and leaving unrelated reused session IDs alone. Retrying a failed **Restart** also keeps its launch record until cleanup is confirmed, and losing a terminal socket during reconnect keeps process identities for **Delete**. (#4878, #5005, #5133)
- Closing a terminal tab whose final process sweep fails now keeps the tab for another try and backs off properly across automatic retries (including for tabs whose shell already exited), instead of dropping the tab immediately, misreporting reaped processes, or retrying on every pass. (#5087, #5139)
- Deleting a session on macOS now gives known terminal tab shells a chance to save their command history even when macOS hides their environment from Farhelm. (#4874)
- Supervisor startup logs now escape malformed session IDs found while retrying cleanup after a failed **Restart**. (#4868)
- When an agent deletes a session and leaves behind a managed checkout or an unconfirmed Podman container stop, the Notifications bell now always reports the host, path, and reason instead of telling only the asking agent. (#5088)
- Farhelm now refuses an approved agent request to create or stop a session if the target host's connection changes before dispatch, refuses an agent-requested container launch if the container host reconnects or points to a different machine or account while approval is pending, and refuses new requests from a session that is being deleted, including pre-approved commands and links. (#4860, #5030, #5032)
- Startup cleanup of unused managed-checkout repository caches now continues through the remaining repositories when one cache cannot be cleaned. (#4964)
- **Uninstall** now stays pinned to the verified Tailscale peer it inspected (stopping if the peer behind the host name changes before confirmation), manual **Update** and **Uninstall** take priority over automatic updates after a shared SSH sign-in, toggling **Tailscale host** dismisses automatic-only sign-in prompts instead of stalling or answering busy, and invalid Tailscale SSH addresses explain the accepted format. (#4854, #4996, #5002, #5009)
- Farhelm now verifies that a container host still reaches the same machine and account before running container setup scripts, reading proxy settings, or listing and deleting leftover containers (and no longer accepts an echoed reply). If the SSH destination now points elsewhere, those commands stop with an explanation until you restore the original destination. (#5084)
- Podman container cleanup, recipe builds, image retirement, and leftover container listing now handle containers with large environment or mount metadata without hitting output limits, and new session titles are validated before starting a disposable environment. (#4880, #5031)
- Container checks and recipe operations now respect changes to a host's Tailscale SSH mode, discard checks whose install paths changed mid-run, transfer or free unused Podman claims cleanly after duplicate-host refusals or installation takeovers, and show concise exit-status and connection-error lines when a container host is unreachable. (#4885, #4917, #4921, #4927)
- Shared recipe cards in Settings now hide unavailable places and removed container hosts that have no active build or cleanup left (disabling **Rebuild** with an explanation when shown), you can delete a recipe after removing a container host with only a failed build record, and a **Rebuild** blocked by a Podman check shows why without leaving an empty build record or recording work under changed host settings. (#4888, #4934, #4980, #5094)
- When a launch on a suspended sandbox or stopped container fails to wake it, the session launcher now reopens immediately with the real reason instead of waiting out a minute, and says starting failed rather than resuming failed for a stopped container. (#5079, #5092)
- If a Tensorlake recipe's CPU, memory, or disk size changes while its launch question is open, Farhelm keeps the draft and asks you to review the updated size before creating the sandbox. Saving or clearing a Tensorlake API key immediately clears the leftover-sandboxes list and closes any open **Delete** question from the old key, retrying leftover cleanup asks you to restore the original key if it changed, and Hosts explains refused setup reruns on suspended or deleting sandboxes while keeping earlier setup errors visible. (#4937, #4972, #4988, #5077)
- Remote setup and updates now check that a remote Mac has the clock command needed for clean shutdown, recheck for `Farhelm.app` before writing during remote Mac updates, preserve Tailscale errors and fail on terminated SSH or Podman connections, and lock a registered host before saving install paths. (#4840, #4842, #4865)
- When a previously identified host answers without an identity, **Update** now explains how to recover; **Uninstall** refuses installations whose resolved paths contain newlines so saved data stays safe; and fallback desktop installer lock files are kept private to the installing account. (#5027)
- **Add host**, **Remove**, and **Re-run** now honor the confirmation setting active when the action or refusal dialog was shown (including when settings change during a pending SSH check or Tensorlake re-run) and wait for updated menu actions to appear before accepting clicks. (#4849, #5033)
- Farhelm now refuses setup and **Update** for a sandbox or container that is being deleted (including failed deletions waiting for **Retry**), **Suspend** and **Stop and suspend** check host activity even while another host is busy and clarify which tabs close and what resumes after a shell exits, and a timed-out **Replace with** or environment **Delete** still reports any leftover checkout path in the Notifications bell once the host replies. (#4929, #4931, #4942)
- Checkout Trash stops animating its icon when hidden behind Hosts or a session selection, and dismisses a host's **Delete all** confirmation when that host leaves or its trash empties. (#4939)
- Saving a recipe credential now reports only delivery problems affecting that credential, and Hosts keeps pending settings cleanup warnings visible when a Codex login or GitHub token also fails to deliver. (#4873)
- Waking a suspended sandbox or stopped container from the launcher now keeps the folder shown (and recovers quick launches if the host reconnects while reading folders), labels **Restart with** wake failures as **Restart error.**, explains when an unverified host cannot allocate checkouts, and reopens with an alert if a checkout preview fails after wake. (#4898, #4916, #4918, #4922)
- For managed checkouts in new environments, the launcher now asks for a repository before promising a clone, keeps the container host picker beside the repository field with its deletion note, and rejects invalid checkout names before creating the environment. (#4891, #4907)
- The launcher now preserves your one-time YOLO confirmation across waking a sandbox or starting a container on the same installation, starts a delayed permanent-YOLO launch only if the question is still current (otherwise explaining why nothing started and whether the host saved the setting), keeps **Set up and launch** saving Restart hooks while waiting for a folder, and restores unanswered hook setup offers when switching back to the same agent or picking an Antigravity model from the full list. (#4823, #4877, #4999, #5003, #5051)
- **New** and **Clone** now ignore Enter when a highlighted setup or folder can no longer be picked as shown, **Replace** honors the deletion warning shown beside it (and keeps the source warning across hook setup), and only plain Return picks a result or launches from the launcher command field (with faster search highlighting). (#4812, #4843, #4850, #5050)
- Escape now closes launcher search results before touching **Save as template** edits, holding Escape keeps the launcher open, picking a template leaves the draft alone while **Save as template** is open, undoing a permission switch restores the earlier source, and saving a checkout folder keeps keyboard focus where you moved it. (#4812, #4819, #4867, #5051)
- Recent setups in the launcher now show **Fill** as their wide-layout Enter hint, keep their red YOLO label when highlighted, display saved custom approval flags below the results even in narrow windows, and learn managed checkout suggestions only from user-started launches rather than agent-requested checkouts. (#4829, #5035, #5037)
- **Delete**, **Save**, and **Duplicate** in Templates now act only on the template currently shown, quick double-departures open a single save confirmation bound to that draft (and legacy templates no longer ask to save unchanged edits), templates needing more choices point to the form above and show their real permission modes, and **Stop and suspend** notes that it closes remaining terminal tabs when a session's main program has already ended. (#4832, #4839, #5036)
- Plain **Restart** approval cards now explain that the host's YOLO launch rule does not apply to the restart, and the retired YOLO CLI flag refusal points to the host setting that governs YOLO launches. (#4847)
- Closing the active terminal tab or exiting its shell now switches to the nearest earlier open tab, returning to the session's main terminal when no earlier tab remains. (#4940)
- Clicking before a terminal update paints can no longer open a newly arrived link; after a program exits, Alt-click keeps the local selection, clicking the exit line leaves the clipboard alone, and paging and scrollbars account for the exit line. Selecting across a wrapped wide character leaves the unused padding cell clear, isolated wide-character spacers keep their backgrounds after edits, and erasing the right half of a wide character clears its underline, reverse video, strikethrough, and link. (#4837, #4855)
- **Keyboard shortcuts** stays closed when its chord is pressed while terminal text is being composed with an input method, clicking a terminal file path explains when the window is too small to show its details, and repeated notices move to the bottom and scroll into view. (#4851, #5039)
- The desktop app now shows a separate notice for each interrupted upload (naming the session when known and reporting interruptions even on a recovery card), notes when a cancelled upload may already have been saved on the host, reveals the newest notice after reconnect, shows why **Open Announcements** failed without closing the panel, keeps upgrade highlights out of the way if a startup prompt took focus (and explains how to retry if **Don't show again** fails to save), and gives primary and destructive buttons visible press feedback in Light appearance. (#4811, #4813, #4822, #4826, #5034)
- Settings now saves or discards only the drafts approved when the question opened (leaving later edits and newly loaded Codex login files intact), keeps newer confirmations open when Save and Close finishes, scrolls Notifications to show a failed ntfy save, and keeps a recipe's Delete question open when you choose **Keep editing** in "Save these changes before leaving?". (#4966, #4973, #4986, #5136)
- In **Settings → Credentials**, Back and Cancel now wait until a credential save or Delete finishes so delivery failures are not lost (and refused credential saves reopen the editor over the Credentials overview). Closing Settings now names each unsaved custom agent, footer Save and Discard presses stay bound to the page where they started, the all-hosts conversation hook switch waits for its updated state before accepting another press, the App scope heading includes the helm when showing the shared release highlights switch, and the sound preview hitbox is limited to **Play**. (#5007, #5016, #5103, #5106)
- Screen readers now report unresolved retrying host warnings, muted-session waiting dots, distinct SSH and container host **Update** buttons, launcher Host picker state and Enter-targeted selection, terminal trust and hook hints without moving focus, approval-card permission and trust warnings before the buttons, Settings trust/hook warnings, custom-agent deletion recovery notices, unread trust/hook/prepared-checkout switches as unavailable until loaded, and that **Chat on Discord** in Send feedback opens in your browser. (#4816, #4841, #4852, #4855, #4857, #4864, #4893, #4905, #5046)

#### 🗑️ Removed

- The session launcher no longer suggests GPT-5.6 Terra. Templates and `--model` commands using that ID now require an explicit agent, and still depend on the provider accepting the model. (#4945)

</details>

## v0.45.0 - 2026-11-24

### 🚀 Added

- You can now register a custom agent type in the Settings dialog under Custom agents. This allows you to take an unsupported or in-house (e.g. non open source that Farhelm cannot support) agent and make it be supported directly in Farhelm. The very first version of this is minimal in nature and only supports basic passing of model and effort as strings and conversation tracking (so you start a session with a known id and get the 'restart' button). You have to configure the capabilities manually in the GUI and provide a custom binary/script that implements a contract. The contract should be easy to implement by pointing your agent to [the custom agents documentation](https://farhelm.io/docs/agents/custom-agents/). (#4723, #4727, #4731, #4732, #4733)
- Starting in this release, in addition to automated update checking, there is an automated check for any urgent announcements from upstream (once per 12 hours currently). You can turn it off in settings. This is meant to allow rare announcements in case of e.g. critical bugs in the future. There has been no need so far to ever send such an announcement. This is baking the feature in ahead of time so that if it ever is needed, the mechanism is there. (#4749, #4753, #4759)

### 🔄 Changed

- Simplified Farhelm's permission modes - we now only have "guarded" and "yolo" and removed an arguably confusing "agent's own settings" permission mode. Any existing settings with that mode are now treated as yolo from an approval dialog perspective (conservative/safe behavior). If you don't know what this mode was, it's safe to ignore this change. (#4669, #4672, #4685)

### 🔧 Fixes worth highlighting

- Muse Code session tracking was not functioning due to environment variable scrubbing performed by Muse Code (likely a recent change). This should now be fixed. (#4696)
- Automatic updating of remote hosts now works even for remote hosts that require 2FA or other interactive sign-in flow. (#4721, #4726)
- Grok conversation tracking has been fixed. It has been broken at least for a while. It is now on mechanism less likely to break in the future. Codex has also been made a little more resilient to certain environments or potential changes in codex agent binary naming. (#4724, #4725, #4728)
- Fixed some false positive triggers of a safety check that alerts you when a clickable visible URL/link actually points to a different link than what you see on screen. (#4737, #4738, #4739)

<details>
<summary>All changes</summary>

#### 💥 Breaking

- Clickable links printed by terminal programs now open only web addresses. Programs that used `file://` hyperlinks to offer downloads need to print the file path as plain text for Farhelm to offer it. (#4761)
- JSON output from `farhelm agent hosts`, `sessions`, and `templates` now reports schema version 8. Scripts that check the version need to accept 8. Existing fields keep their shape. (#4755)

#### 🚀 Added

- You can register an agent under **Settings → Custom agents** and launch it from the desktop app, CLI, or a template. Custom agents run in YOLO mode and can resume on **Restart** when their wrapper supports resumption and reports the conversation ID. (#4723, #4727, #4731, #4733, #4752, #4758)
- `farhelm custom-agent spec` prints the wrapper requirements for the installed version, including its change history. (#4732)
- Inside a session, `farhelm agent agents` lists the built-in and registered custom agents and the launch options each accepts. It also supports `--json`. (#4755)
- The desktop app checks for signed announcements on startup and every 12 hours while running. The notification bell opens pending announcements, and **Settings → Notifications** lets you turn off the check. (#4749, #4753, #4759)

#### 🔄 Changed

- Farhelm now treats saved agent sessions with unset permissions as YOLO when asking for approval. **Clone**, **Replace with**, and **Restart with** start with YOLO selected for these sessions. The host's confirmation setting still applies, and **Replace** offers a Guarded launch when the agent supports it. (#4669, #4672, #4685)
- Desktop buttons and choice chips have softer corners and clearer labels. The session toolbar uses larger controls when it has room, and the terminal's drag-copy notice is easier to dismiss. (#4691, #4704, #4711, #4712)
- A desktop update waiting for a restart stands out in the sidebar. The reminder repeats every 15 minutes while you use the app, with a steady indicator when Reduce Motion is on. (#4706, #4719, #4747)
- Hovering a terminal hyperlink shows its full destination and warns when its text mentions a different web address. The preview highlights where a plainly different address diverges, and an unusually long link needs enough window space to show the preview before it can open. (#4764, #4765, #4766)
- The CLI explains when an agent or launch option is unavailable. A recipe that creates a new sandbox or container now rejects `--conversation` instead of silently ignoring it. (#4752, #4758)

#### 🔧 Fixed

- Updating or uninstalling a remote Linux host gives its supervisor the time systemd allows to shut down cleanly. This helps on hosts where shutdown takes longer than usual. (#4654)
- **What's new in Farhelm** displays the changes in a bulleted list again. (#4660)
- Farhelm skips automatically trusting your home directory and its parent directories in Claude Code. If an earlier release already marked one of those directories trusted, you can remove the entry from Claude Code's settings. (#4664, #4667)
- **Suspend** and **Resume** require Farhelm to identify the Tensorlake sandbox first. A failed setup that only reserved a name can no longer act on a different sandbox with that name. (#4670)
- **Stop and suspend** reports a timeout and tells you when the operation may still be running. (#4668, #4671)
- Settings keeps the last list of leftover Tensorlake sandboxes visible when a refresh fails and shows the refresh error above it. (#4675)
- Codex gets a recipe's API endpoint credentials when Farhelm starts it, so changing the endpoint no longer rewrites Codex settings. **Restart** picks up a credential change, and launching `codex` directly in a terminal tab uses that shell's own settings. (#4679)
- A remote host keeps its last delivered Claude and Codex launch credentials when Farhelm cannot read a saved recipe credential. Farhelm reports when it could not deliver a change to the host. (#4751)
- The session launcher explains when a choice disappears before you select it and keeps your search text so you can choose another result. (#4684)
- **Stop** and **Delete** approval cards identify shell sessions. The Delete card says which running programs approval lets Farhelm stop, including terminal tabs. (#4688)
- On Wayland, pasting files from a file manager into a session terminal attaches the files. Copied web links still paste as text. (#4682)
- The desktop app follows system Reduce Motion changes while it is open. On macOS it refreshes when the window regains focus, and on Linux it follows the preference supplied by the desktop portal. (#4687)
- Reopening a session falls back to its main terminal if the last shell tab is unavailable. The tab stays visible, and selecting it shows the reason and offers **Reconnect**. (#4690, #4695)
- **Restart** can resume conversations in Muse Code 1.4.24 again. (#4696)
- Farhelm can recover a managed checkout by rebuilding a stuck repository cache. The first managed checkout of each repository after the upgrade downloads it again, even when the old cache was healthy. (#4697)
- Removing a remote host closes its open SSH sign-in prompt. **Remove** and the final step of **Uninstall** can finish while a background check is waiting for sign-in. (#4714)
- Automatic remote host updates continue after interactive SSH sign-in. Reconnecting or selecting **Retry** also gives a failed update another chance. (#4721, #4726)
- Farhelm can track and resume Grok conversations when the launcher points to a versioned Grok executable. (#4724, #4725)
- **Restart** can resume Codex conversations started with a renamed Codex executable. (#4728)
- Terminal hyperlink warnings handle brackets, quotes, and concealed characters more reliably, and ordinary decoration around a matching address causes fewer false warnings. (#4737, #4738, #4739, #4746, #4748)
- Farhelm opens only the visible part of a printed web address if the rest is too faint to read. (#4763)

</details>

## v0.44.1 - 2026-11-22

### 🚀 Added

- Farhelm can now enable conversation tracking (e.g. so 'restart' works and allows you to resume a conversation) for Antigravity and Grok. Previously this was a manual installation step because it requires modifying the agent configuration globally - they don't support enabling the necessary hooks just for the purpose of a single agent invocation. Now, it will prompt you to enable this when you launch a session unless you've turned it off (and you can shut it up forever with one click if you don't want it). (#4483, #4495, #4513)
- Tailscale hosts are now explicitly supported - when adding a host you can mark it as a tailscale host, in which case Farhelm uses tailscale to avoid known_hosts prompts. (#4638, #4639)
- Antigravity agents now support automatically suppressing the "trust this directory?" question. Enable it in Settings -> Agent Trust. (#4349, #4350, #4356)

### 🔄 Changed

- Session launcher dialog has been significantly revamped (hopefully for the better!). (#4433, #4436, #4438, #4442, #4460, #4461)
- Settings dialog has been improved somewhat. Still needs work, but should be a bit more pleasant. (#4434, #4435, #4437, #4439)
- The setting to automatically cause agents to "trust" the folders you launch sessions in (to avoid the annoying "trust this folder?" prompts), are now more widely applied across agent types - and all agent launches, not just those using managed GitHub checkouts. As a consequence, for agents like Claude where this requires changing on-disk configuration settings to mention specific directories, a consequence is that Farhelm will cause an accumulation of unique project directories you launch into over time. (#4567, #4572, #4583)

### 🔧 Fixes worth highlighting

- Adding remote hosts that are running tailscale ssh should now work, as well as other ssh servers that don't properly respect and propagate the exit code of the program that got run. For the specific case of Tailscale, you can now also mark a host as tailscale (see the other release note). (#4617)
- A couple of bugfixes to uninstalls and shutdowns of remote macOS hosts that would previously require you to re-try an uninstall, or prevent clean shutdown on e.g. updates. (#4651, #4652)

<details>
<summary>All changes</summary>

#### 🚀 Added

- Farhelm can now set up the conversation hooks that let Restart resume a Grok or Antigravity conversation. The session launcher offers **Set up and launch** and **Don't ask again**, and Settings → Agents can set up hooks across all hosts. Setup changes the agent's own configuration, so the hooks also run when you use that agent outside Farhelm. (#4483, #4495, #4513, #4630)
- Add host and Host settings now have a **Tailscale host** option that finds the machine on your tailnet and verifies the SSH key it advertises. The option requires Tailscale on the computer running Farhelm and an advertised host key, and connects directly to the peer, bypassing any jump host or proxy command in your SSH config. (#4638, #4639)
- **Skip Antigravity's workspace trust question** under Settings → Agents → Antigravity answers the question for you on new launches in any directory. The default is off because trusting a directory lets its hooks, settings and commands run without asking. The session shows Waiting while the question is on screen. (#4349, #4350, #4356)
- After an update, the installed Mac app now shows **What's new in Farhelm**, with the highlights of the stable releases since the one you last saw and links to their screenshots and full release notes. **Don't show again** turns it off, and **Show what's new after updates** in Settings → App turns it back on. (#4431, #4432)
- Release notes on the Farhelm website now link directly to the entries that have screenshots. (#4419)
- Every agent now has its own page under Settings → Agents for its trust settings and hints. Credentials moved under General. (#4468)
- The open session's menu now shows the Rename shortcut, and the Delete shortcut when the menu and the shortcut confirm the same way, and the Help menu shows the shortcut for Keyboard shortcuts. (#4427)
- Screen readers now announce a session's group as part of its row, even after the group header has scrolled out of view. (#4469)

#### 🔄 Changed

- The session launcher now puts the command field at the top with examples of what to type and shows recent setups, templates and search results beside the form. Host and Folder share one line, with containers and sandboxes in the Host menu. Conversation IDs and wrapper prefixes are under **More options**, and Enter on an empty command field launches what the form shows. (#4433, #4436, #4438, #4442, #4460, #4461, #4603)
- Settings groups related controls and keeps the heading, search and Save and Discard buttons in view as you scroll. Appearance previews light and dark side by side, Notifications can play each sound, and closing Settings asks about unsaved changes on any page. (#4434, #4435, #4437, #4439)
- The Claude Code, Codex, Muse and Pi trust switches now apply to new launches in any directory, including when the switches were already on. Claude's list of trusted directories grows as you launch in more places. Farhelm leaves your home directory and the filesystem root out of that list. (#4567, #4572, #4583)
- Launching a session from the desktop app now wakes a suspended sandbox or stopped container and shows connection progress while you keep working. This works for fresh GitHub checkouts too. (#4568, #4573)
- Sessions and terminals that Farhelm starts on a recipe host pick up the recipe's Claude Code credentials at launch, and Restart picks up rotated credentials. A Claude process you start outside Farhelm no longer receives them. A base image can override the recipe's endpoint in Claude's settings, so **None** is the credential choice for images configured to send requests elsewhere. (#4593)
- Every model family now has a launcher shorthand, including `composer`, `glm-flash` and `grok`. When the chosen agent does not offer the model you typed, the explanation is shorter and names the alternative when there is only one. (#4353)
- Hover outlines now mark controls you can press. Status icons and timestamps show their tooltips without the outline. (#4517)
- On a remote mac host, we now configure launchd with a 60 second shutdown timeout to ensure there is (in practice) always enough time for clean shutdown on uninstall or upgrades. A remote Mac set up before this release gets the longer timeout at its first Update, which stops the running supervisor with the old timeout. (#4652)

#### 🔧 Fixed

- Adding or updating a remote host now works when its SSH server reports success for commands that failed, as Tailscale SSH on a Mac can do. Farhelm uses your system SSH client and can now tell whether a setup step failed or whether it needs to offer to install Farhelm. (#4617)
- Host and session status in the desktop app now keeps updating while a command waits for a slow host, and you can stop or delete sessions, suspend or resume environments, and use Checkout Trash while another host action is still waiting. (#4623, #4626, #4631)
- After a full-screen program exits on its final screen, you can now scroll back to and copy the output from before it, and after a program that used the mouse exits, a plain drag selects text and the wheel scrolls again. The oldest retained output also stays reachable when a status or exit line takes up room in the pane. (#4512, #4516)
- Farhelm checks the machine and account before creating containers or building images, and offers one container host per machine and account. If an SSH destination moves, Farhelm explains why new work is blocked or a Delete must be retried. Container hosts now need `sha256sum` and `tr`. (#4632, #4635, #4636)
- When **Rebuild** fails for a container recipe, Farhelm keeps the previous images on that host, so new sessions can still use them while they are fresh, and a launch waiting for the Rebuild reports the error and can be retried. (#4624)
- On Linux, if a session is deleted during Restart and the replacement agent's processes could not be confirmed stopped, the supervisor retries the cleanup at its next start. (#4625)
- Restart no longer gets stuck waiting for terminal history when the old terminal ends during the restart. (#4480)
- A session whose terminal host is gone now shows its recovery card, and a terminal host that is only briefly unreachable can still be reconnected. Delete and a failed Restart now say when a session's processes could not be confirmed gone, so a partial cleanup no longer looks complete. (#4527)
- Bash and Zsh sessions now get a chance to save their command history when Farhelm stops them, including during Delete and Replace. (#4520)
- When a wide character wraps in a terminal, background colors now reach the right edge, and copying wrapped text keeps spaces the program printed while skipping the padding at the edge. Erasing the right half of a wide character with another background color now shows that color. (#4588, #4592, #4598)
- Pinning, muting, or marking a large selection of sessions read or unread no longer makes the window reconnect partway through. (#4579)
- Stop and Delete for marked sessions now act on the sessions and the confirmation setting shown when you clicked, so a change arriving just before your click can no longer skip an expected confirmation. (#4578)
- If you leave a session while files are still uploading, Farhelm now tells you which uploads were interrupted, and the notice stays until you dismiss it, even if the session was deleted or replaced. (#4589)
- The desktop app now disables Suspend, Resume and Stop and suspend for a host while that window is launching a session on it, since suspending the host then could leave its supervisor stuck. (#4564)
- A managed checkout in a session's own sandbox or container can now use the environment's home directory by default. (#4519)
- The Suspend confirmation now asks when a connected host could not refresh its session list, even if the last list showed only idle sessions, and describes working sessions, including shells, whose processes continue when you resume the host. (#4481, #4537)
- Delete in a shared sandbox or container now warns that it stops the session's processes and closes its terminal tabs even though the environment stays for other sessions. An open session now says when its sandbox or container is being deleted, a suspended session's card fits shells as well as agents, and Stop's help describes only the remaining terminal tabs once the main program has ended. (#4481)
- When Stop and suspend cannot finish cleaning up a sandbox or container session, its message no longer calls a shell an agent, and a sandbox whose suspension was confirmed no longer briefly shows Connecting. Sessions that agents launch in new environments no longer change your launcher suggestions or default container host. (#4554)
- Building a recipe now waits for the package manager when an update is already running on a fresh sandbox or container, and you can rebuild a Tensorlake recipe while a running sandbox from it is still waiting for SSH. The launcher shows preparation as soon as the recipe source is chosen, and an agent's request for a Tensorlake session reports a missing or unreadable SSH key before asking you to approve it. (#4549)
- Tensorlake status messages no longer show an echoed API key, Settings now says when the helm cannot open the SSH key it uses for sandboxes, and removing a sandbox waits at most 30 seconds for Tensorlake to confirm before asking you to retry. (#4544)
- In Tensorlake settings, leftover sandboxes are labeled "from another helm" only when their name carries another helm's tag. (#4536)
- When you add a Tensorlake host, recipes that only run in containers are now listed as unavailable, with the reason. (#4411, #4430)
- When deleting a sandbox or container fails again, Hosts now shows the latest reason beside Retry. (#4416)
- Hosts and a session's unavailable card now say when Farhelm has asked a container host to start a stopped container. (#4418)
- Hosts no longer offers Suspend for a stopped container while its container host is unavailable, and when Refresh fails in Settings → Containers, the error shows beside the last list of leftover containers. (#4563)
- New session containers now use the container host's current proxy settings even if the session launcher was already open when they changed, and a connection that fails because the container host reached its SSH session limit now says so. (#4482)
- Removing a session container now also removes its unused anonymous volumes, which could keep using disk space on the container host, and Farhelm can now find the login account in a custom image that has no `/root` folder. (#4490)
- You can now delete a container recipe after an interrupted image save left Farhelm waiting for an image Podman cannot find. Farhelm asks before forgetting the unfinished save. (#4501)
- A local port tunnel now stays open through a brief error accepting a connection, and when a disposable environment disconnects and reconnects at once, a credential delivery from the old connection stops. (#4505)
- Setting up a remote Mac now checks for Farhelm.app again when you confirm, so installing the app while the question is open no longer leads to a second supervisor, and setup asks you to confirm again if the SSH name now reaches a different login. Checks when setting up or updating disposable environments now end after two minutes even if the helm stops responding. (#4500)
- When manual work holds a host while automatic updates are being planned, Farhelm now updates that host once the work finishes. (#4497)
- If Delete takes longer than its reply can wait and leaves a checkout behind, the bell now tells you where the folder is, and Trash refreshes when Delete archives a checkout after its session has left the list. (#4507)
- The instructions Farhelm gives agents for launching sessions now name the YOLO switch as host settings shows it, and explain how to launch a saved recipe template and when a recipe launch starts in the new environment's home folder. (#4508)
- Short host names now keep the full spelling of abbreviated IPv4 addresses and leave out the port and trailing slash of SSH URIs. (#4493)
- Saving a host alias without editing it no longer undoes a rename that arrived while the field was open, and the desktop app's debug output no longer includes the contents of its requests to the helm, which can hold credentials. (#4556)
- A host that is retrying setup or an update now keeps its amber warning mark next to the progress in the sidebar. (#4477)
- Screen readers now say which host each sidebar Update button affects. (#4422)
- Releasing a Shift-drag outside the session list now applies any pending reordering at once and keeps the marked sessions. (#4469)
- An open shell tab now stays selected when its session drops out of a shortened session list. (#4526)
- Text composed with an input method no longer reaches the terminal while quick launch is armed, and the session's Delete and Rename shortcuts are ignored while the terminal still holds an unfinished composition. (#4528)
- Farhelm no longer shows drag-to-copy guidance when the terminal program handles the drag by copying to the primary selection. (#4484)
- Terminals no longer let stored links use more memory than their usual limit allows. (#4474)
- Terminal connection debug logs now quote session IDs and show hidden characters as readable escapes. (#4478)
- The terminal's "Connecting" text is now easier to read in light appearance. (#4415)
- On macOS, a window that was maximized when Farhelm quit now opens at its zoomed size. (#4547)
- On Linux, Ctrl+F now keeps the focus in a Settings text field when its caret is already at the end. (#4531)
- Choosing another agent or a shell in the session launcher now clears the previous agent's conversation ID, so a new launch no longer tries to open that conversation. In Replace with, pressing Enter on a folder suggestion that disappears just before the keypress no longer replaces the session. (#4545)
- Recent setups in the session launcher now show their wrapper prefix, so you can distinguish otherwise identical setups. Hovering a row shows the full prefix. (#4406)
- The Wrapper prefix help in the launcher and the template editor now covers shell launches as well as agents. (#4537)
- The session launcher now shows "Loading repositories…" while it searches the selected host, in the Repository field and for a `gh:` query, and repository search errors now spell out hidden characters, also for screen readers. (#4388, #4548)
- The session launcher now shows the folder problem the host reported even when the folder's name itself contains error wording. (#4387)
- Applying a template for Bash, Zsh or another program that cannot take an initial prompt now keeps your prompt text in the draft, for when you switch to an agent that accepts one. When a shell template has a stored approval setting it cannot use, the approval card and Templates show that setting, and the editor says what to remove before it can save. (#4553)
- Farhelm now flags quoted or joined placeholders such as `"{cwd}"` or `--dir={cwd}` when you save a launch template, so you can fix the command before using it. (#4355)
- In Templates, the ⚡ and number shortcut now line up with each template's name and summary, and a dashed + button lets you give a number to a template that has none. (#4424)
- Restart now explains that an older Muse session has no stored resume command and that Replace starts it over. (#4409)
- The feedback dialog's Chat on Discord link now has an arrow showing that it opens in your browser. (#4410)
- When an agent asks to add a host that another Farhelm manages, the refusal now points you to Add host, where you can confirm the takeover, and explains why takeover is unavailable when the host reports no install identity. (#4354)
- When the helm starts with a relative remote path in its ensure-hosts file, the warning now describes the recovery steps to correct the file, remove the host and restart the helm. (#4371)
- The installed Mac app now pauses automatic app updates when it cannot read your saved update setting. You can still check for updates yourself. (#4407)
- The installer no longer fails when the installed Mac app updates an older Farhelm installation that has no installation ID. (#4385)
- Uninstalling Farhelm from a remote Mac no longer fails its first attempt with "launchd job ... is still loaded" while the supervisor is running. Update for a remote Mac could fail the same way and is fixed too. (#4651)

</details>

## v0.43.0 - 2026-11-20

### 🚀 Added

- You can now start a plain Bash or Zsh shell as a session, just like you can start agents. Typing "bash" or "zsh" in the launcher text field is the quickest way to do so. (#4333, #4336)

### 🔧 Fixes worth highlighting

- The desktop app now runs ssh and other programs with the PATH your login shell sets, even when you start it from the Dock or Finder. Programs your ssh config runs, such as a `ProxyCommand` in `/usr/local/bin`, are now found; before, signing in to such a host failed with "Connection closed". (#4338, #4340)

<details>
<summary>All other changes</summary>

#### 🚀 Added

- If Farhelm cannot read your login shell's PATH at startup, a notification explains that it will use the PATH it started with and offers **Send feedback**. (#4339)

#### 🔄 Changed

- Returning to a session now shows the terminal tab you last chose there, instead of always opening Agent, including after the app reconnects to the helm. Farhelm keeps the choice until you quit the app. (#4328)

#### 🔧 Fixed

- Restart on an Antigravity session now returns to the main conversation; before, one of its subagents could take the main conversation's place. A session that already picked up a subagent's conversation switches back the next time the main conversation reports. This was checked against Antigravity CLI 1.5.13. (#4326)
- After a Tensorlake sandbox resumes outside Farhelm, Hosts and the session card now show its next automatic pause with that pause's own time; before, they could show "Suspended from Farhelm" with the time of an earlier Suspend. (#4329)
- You can now close Templates after opening an older template without being asked to save changes you did not make. When you have edited a template or a recipe, the question about unsaved changes now appears over the dialog, where you can see it at any scroll position. (#4345, #4346, #4347)

</details>

## v0.42.0 - 2026-11-19

### 🚀 Added

- Farhelm now better supports remote hosts that have interactive password/2FA/security key flows so long as it goes through ssh's usual SSH_ASKPASS mechanism. You will be prompted/alerted when needed. (#4299, #4300, #4302, #4303, #4308)
- In the session list, you can now drag any session into a group, out of one, or between groups, using the grip that appears when you hover over a row. Group members are now indented under their group, and a collapsed group is highlighted when it holds the open session. (#4135, #4143, #4144, #4146, #4147)
- You can now shift-drag across sessions in the session list to select multiple sessions. (#4199)
- Settings now has a search field: type part of a setting's name or description to find it in any section, and pick a result to go straight to it. (#4293, #4294)
- Basic support for Antigravity (agy) is now available. It supports launching and session tracking - but session tracking requires manual installation of Antigravity hooks (see the Antigravity section of the documentation). (#4274)

### 🔄 Changed

- Farhelm now updates your remote hosts automatically instead of waiting for you to click; this applies to existing installations as well as new remote hosts. If you would rather update hosts yourself, turn off Update remote hosts automatically in Settings → Hosts after upgrading. (#4313, #4316)
- Farhelm now won't automatically "take over" a remote host which you have already added to some other Farhelm installation. Concretely if you for example use "Add host" and Farhelm discovers a pre-existing Farhelm supervisor running on that host, owned by another Farhelm, it will prompt you for whether you intend on taking it over. If you do, the other Farhelm is kicked out - there is only ever one owning Farhelm. (#4187, #4195, #4200)
- Submenus, such as Mute and Move to group in a session's menu, now open when you hover over them, as in other desktop apps. (#4139)
- Took a pass over all hover tooltips in the UI - various hovers should now be showing in a much less annoying position. In general, less likely to cover something you care about while hovering. (#4285, #4288, #4289, #4290, #4292)

<details>
<summary>All other changes</summary>

#### 🚀 Added

- You can now use Emacs Control keys, such as Ctrl+F and Ctrl+B, to move and delete text in Farhelm's text fields, on the Mac and on Linux. On Linux, Ctrl+A now moves to the start of the line instead of selecting all of the field's text. (#4279)
- In the installed Mac app, Settings → App now shows the Farhelm version you are running and has a **Check for updates** button. (#4233)
- The session launcher and the template editor now list earlier Sol and Astra models under **Older models**, after the latest ones. Farhelm also recognizes the older model IDs when you type them, and fills in the agent when only one agent offers that model. (#4149, #4152)
- In the session launcher, you can now type a model family name such as `sol` and press Enter to pick that family's latest model for the chosen agent. A template saved this way keeps that exact model when a newer one arrives. (#4198)
- The bell on the navigation rail now tells you when a host's session list, or the combined list across all hosts, has hit Farhelm's 500-session limit, and lets you send feedback about it. (#4150)
- Replace with now says, below Folder, when the replacement will keep working in the source session's managed checkout, changes included. Choosing Managed checkout instead explains that the replacement starts from a fresh clone, and what happens to the old checkout once its last session is deleted. (#4177, #4179)
- You can now Tab to details on an approval card that are cut off, such as a long folder path, and scroll them with the arrow keys. (#4238)
- Keyboard shortcuts now explains that pressing a number shortcut during a launch sequence first queues any name you were still typing, then adds the numbered template. (#4262)

#### 🔄 Changed

- After you close a dialog or menu, a quick follow-up Enter now reaches the focused control or terminal instead of being ignored. A quick second Escape after the last dialog closes is still ignored, so it cannot interrupt the agent. (#4231)

#### 🔧 Fixed

- Farhelm now notices within about a minute when the shared SSH connection to a remote host has silently dropped, after a Wi-Fi change or sleep for example, and starts reconnecting sooner. A connection that was already open when you upgraded keeps its old behavior until it is replaced. (#4296)
- A session whose terminal is gone, for example because the program holding it on its host died, now shows a card with Replace and, when its conversation can be resumed, Restart, instead of staying on "Session unavailable — reconnecting". While the card shows, the session's other terminal tabs are hidden until Restart or Replace brings a terminal back. (#4244)
- If deleting the last session of a sandbox or container had not finished when Farhelm restarted, Farhelm now retries removing the sandbox or container at startup, even while a Tensorlake sandbox is suspended. Before, a suspended sandbox could stay listed in Hosts and keep accruing snapshot storage charges. If removal fails again, Hosts shows why, with Retry. (#4282)
- On Linux hosts with systemd, cleaning up an agent or a terminal tab now also stops the Podman containers it started, instead of leaving them running or stuck stopping. Containers started with `--rm` are removed and others are kept in the exited state. The app warns when Podman could not finish, so you can check those containers on their host. (#4281, #4283)
- Buttons and menus that act on a session (Stop, Delete, Replace, Restart, Restart with, Replace with, Stop and suspend, and the interrupted-session card) now act on the session and the state the app showed when you pressed them. If the open session changed, or its agent started again or a tab opened in the meantime, the press is refused instead of, say, stopping an agent you never saw running. (#4176, #4181, #4193, #4204)
- Farhelm now refuses to open a terminal link or download a file when a menu, dialog or approval card covers the link's destination details, and explains how to show them again. When an approval card covers them, that explanation now shows above the card instead of under it. (#4180, #4186)
- A terminal link now ends where a program has hidden part of the text, so a click can no longer open an address you could only partly see. (#4154)
- The desktop app no longer writes its private connection credential to its logs when trace logging is turned on. (#4151)
- Choosing a Codex login file in Settings → Credentials now shows its file name and whether it is valid instead of its contents, so its tokens no longer appear on screen, in a screen share say, before you save. Clear returns to the paste box. (#4153)
- In Settings → Containers, the list of containers that do not belong to this Farhelm no longer offers Delete for a container whose first session is still launching, which could delete the new session along with it. (#4159)
- If you change a checkout folder or post-clone command from the command line while its editor is open in the app, saving in the app no longer overwrites the newer value; the field reloads it and says why. A save the app refuses, for this reason or for an invalid value such as a relative folder, now drops what you typed and shows the stored value again, so a long post-clone command has to be typed again. (#4160)
- When you press Enter to start a quick-launch sequence and then press Enter again in the original terminal while it launches, Farhelm now leaves you in that terminal when the launch finishes and shows a Started notice, instead of switching sessions. (#4206)
- Moving a large number of marked sessions to a group no longer drops the app's connection; the sessions now move one at a time, so on a slow connection they appear in their new places one by one. (#4146)
- On Linux (Wayland), dropping a file after dragging it across an open session now uses where you released it, so releasing over the sidebar no longer uploads the file to the session you crossed. (#4183)
- Starting a session, restarting it, or opening a terminal tab in a working folder Farhelm cannot enter now names that folder, instead of failing with an error from systemd-run. (#4188)
- Editing the folder or name in Clone, an editable command, or Custom flags in the session launcher now keeps invisible characters as they are, instead of turning them into their displayed spelling such as `<U+200B>`. (#4131)
- When a suspended or stopped host has to be resumed first, Restart with and Replace with now tell you to retry Restart or Replace after resuming it in Hosts, instead of telling you to launch. (#4132)
- In the session launcher, clicking **New container** again after the last container host has gone away no longer clears the explanation of why the session cannot start. (#4130)
- When a session's terminal is reopened after its previous view lost its output, keystrokes still queued from the old view no longer arrive after you have started typing in the new one. (#4156)
- A terminal view that asks for zero rows or columns is now refused, instead of taking over the session's terminal from the view already showing it. (#4190)
- When a bulk Stop or Delete finishes, or Clear or Escape removes the bar for marked sessions while it has keyboard focus, focus now returns to the open session instead of the sort control. (#4230)
- A confirmation opened under an action at the top of a session now closes when Farhelm opens a different session, so it no longer looks as if it would act on the newly opened one. (#4240)
- Close all for a session's port tunnels now finishes closing every tunnel when you switch to another session while it runs. If you come back while it is still running, the list shows its progress and any refusal. (#4242)
- A slow host opening or closing a shell tab no longer makes the desktop app reconnect and throw away an open session launcher draft. (#4243)
- If an agent's request expires just as you answer its approval card, Farhelm now says that your answer did not take effect, instead of reporting success. (#4250)
- Error messages now name the action you chose (Mark read, Mark unread, Suspend, Resume) instead of "Seen" or "Sandbox", a refused file drop or tab attachment no longer tells you to reconnect a terminal that is still connected, and the tooltips on the Retry model catalog and Open add dialog buttons now say what those buttons do. (#4251)
- When the Mac app replaces its own supervisor, it no longer pauses for about three seconds and warns about removing a program version that a recovered session terminal already protects. (#4236)
- Retired containerized sessions, which only support Delete, can no longer open port tunnels. (#4234)
- Agent endpoint URLs can now contain an at-sign in the path, such as `https://api.example.com/@team/v1`; before, Farhelm rejected them as if they held credentials. (#4237)
- Agent commands shown in the app now quote literal arguments that contain braces, exclamation marks or carets, so they read as Bash would take them. (#4239)
- The help for automatic remote host updates in Settings no longer says hosts can update with no Farhelm window open; they update while Farhelm is open, including with its window in the background. (#4280)
- In the Templates dialog, the selected template now has a clearer outline in Dark appearance, and its quick-launch shortcut is easier to read. (#4245, #4246)
- Long template summaries in Templates and the quick switcher now end with an ellipsis instead of being cut off mid-word. (#4286)
- Host tooltips on the navigation rail, and the message for a duplicate template name, now keep right-to-left names in their correct reading order. (#4248, #4249)
- The Close button's tooltip in Settings now says what happens to unsaved recipe edits. (#4254)
- In Restart with and Replace with, the message shown when a search choice would change a fixed field now starts with a capital letter. (#4247)

#### 🗑️ Removed

- The **SSH needs 2FA?** item is gone from the Help menu, since the desktop app now asks SSH's sign-in questions itself. (#4305)

</details>

## v0.41.0 - 2026-11-18

### 🚀 Added

- You can now organize sessions into named groups in the sidebar, pin sessions within a group, and collapse a group while still seeing its most urgent session status. (#4112, #4114)
- You can now mute a session (in the sidebar). While muted, routine activity stays quiet and leaves the session in its place in the sidebar. Questions *blocked* on you (red indicator) and permission approvals penetrate the mute and work like usual. (#4106, #4108)

### 🔄 Changed

- The session launcher now suggests `gpt-6.2-sol` and `gpt-6.2-astra` for Codex, Goose, Pi, OMP, and OpenCode. Codex offers Low, Medium, and High effort for Astra. (#4099)

## v0.40.0 - 2026-11-17

### Changes to release notes going forward

- Going forward, the requirement to upgrade remote hosts to match the desktop app will no longer be called out as a breaking change. It's just a regular part of upgrading.
- Going forward, the release notes will be much less complete erring on the side of highlighting only what is more likely to be relevant for a typical user OR highly critical for a small number of users.

### 🔄 Changed

- Farhelm has now transitioned fully away from a web based stack for the GUI. It's now based on a native desktop stack based on GPUI. This was a major internal change but should only have minor immediate implications (the interface should feel a little faster). This is mainly in preparation for adding a Linux desktop app.
- As a result of the migration away from the web stack, a small number of settings are getting reset to defaults in this release: Sidebar width, whether the  navigation rail on the left hand side of the screen is expanded, status sound switches, and terminal text size. Sorry about that! (#3467, #3523, #3642, #3828)
- The first launch after the update opens the window at its default size, centered. On a Mac with several displays, a window previously left on a second display now reopens on the main one. (#3569)
- When Enter or Escape closes the last open dialog or menu, pressing the same key again within half a second does nothing. A double-tapped Escape no longer reaches the terminal and interrupts the agent. This is intended to avoid accidentally sending keystrokes to unintended places. (#3592, #3949)
- The session quick switcher (Cmd+K) now sorts matches in a sensible manner. The previous behavior was pretty broken and not worth even describing :) (#3966)

## v0.39.0 - 2026-11-13

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#3348, #3359, #3369)
- Updating ends the [old terminals](https://farhelm.io/docs/using/new-terminals/) that still ran in tmux, as earlier releases warned; remote hosts do this when you update them. A session whose agent was still running in one shows as interrupted, with a notification: Restart starts the agent again in a new, empty terminal and resumes its conversation, and Replace starts it anew where Restart is unavailable. Old shell tabs are closed, and a session whose agent had already exited no longer shows its last screen. (#3362)
- Farhelm no longer needs tmux on any machine, and `farhelm helm setup --tmux` and `farhelm supervisor run --tmux` are removed: a script or service unit of your own that passes either has to drop it, or setup refuses to run and the supervisor will not start. The services Farhelm writes never pass them. Once `farhelm helm setup` or Update rewrites a Linux machine's Farhelm service, sessions there no longer find programs in your tmux's folder (Linuxbrew's, say) unless your login shell's `PATH` includes it. (#3368, #3371)
- Updating a remote Linux host removes the tmux that Farhelm installed there, so `tmux` typed in a session on that host runs the host's own tmux, or is not found if it has none. (#3373)
- A browser tab of Farhelm that stayed open across the update needs reloading; until then its terminals can show garbled output. (#3369)

### 🚀 Added

- EXPERIMENTAL: Agents in sandbox and container sessions can now use `farhelm agent` commands and `farhelm spawn` within their own sandbox or container, to open links, start more sessions there, and rename, stop, restart or delete its other sessions; anything reaching beyond it is still refused. Agents on other hosts can now start a session in a new sandbox or container from one of your recipes, once you allow it on an approval card that always asks. (#3338, #3348)

### 🔄 Changed

- In the desktop app, Cmd-click on a file path in a terminal now also opens PNG, JPEG, GIF, WebP, BMP and AVIF images by default. A **File types to open with Cmd-click** list you have saved, even unchanged or empty, stays as it is. (#3351)
- EXPERIMENTAL: Delete of a session in a sandbox or container now removes only that session, and its checkout, while other sessions remain, and removes the sandbox or container with its last session. When Farhelm cannot reach the sandbox or container (suspended, paused, unreachable or needing an update), Delete offers to delete the whole thing instead, warning that every session in it is destroyed. While one is being deleted, Hosts and the sidebar show it as **Deleting…** instead of unreachable. (#3361, #3364)
- EXPERIMENTAL: Suspending or resuming a Tensorlake sandbox no longer holds up launching sessions or changing hosts elsewhere in the same window. A launch that wakes a suspended sandbox or paused container now waits for another Suspend or Resume of it to finish instead of failing with "This host is busy", and fails at once if the host is suspended again while it waits. (#3339, #3341)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- Creating a container session no longer sometimes fails with a missing setup-script error while its container is starting. (#3388)
- In the desktop app, text over 256 KiB copied to the clipboard, by a program in a terminal or from a mouse selection, now reaches the clipboard, up to 8 MiB. Before, it was silently dropped, while the same copy worked in a browser. (#3369)
- Opening a session after its host rebooted now shows it as interrupted, with its Restart button, even when an earlier Restart of that session finished while you were looking at another session. Before, the app could try to show a terminal the reboot had destroyed. (#3345)
- "Stop and suspend" on a sandbox or container session no longer closes a terminal tab or stops an agent that was opened or started after you clicked. (#3337)
- A quick launch that woke a suspended Tensorlake sandbox and was then refused without an error message now shows the session launcher again, instead of leaving it invisible and catching every click and key until Escape. (#3356)
- A launch that woke a suspended Tensorlake sandbox for a GitHub checkout now gives up after 60 seconds, with an error in the session launcher, if the window never sees the sandbox connect. Before, it could wait forever, with New, quick launches and host changes in that window unavailable. (#3357)

## v0.38.0 - 2026-11-11

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#3132, #3254, #3252, #3261, #3329)
- Farhelm now refuses to update an installation or remote host older than v0.23.0, and explains how to remove it and set it up again. Your data can stay on disk, but a fresh installation may not be able to use all of it. (#3239, #3241)
- The earlier experimental containerized sessions are retired: existing ones can only be deleted, and their agents keep running until you delete them. Templates that used the old **Containerized** setting can launch once it is removed. Containerized sessions remain EXPERIMENTAL and may change at any time in incompatible ways and are likely broken in various ways. (#3330)
- EXPERIMENTAL: Tensorlake recipes now install Claude Code, Codex and your chosen packages on any base, including your own image or snapshot. A recipe that reused an image or snapshot needs a snapshot build before you add hosts from it, and a custom base must now meet [these requirements](https://farhelm.io/docs/using/tensorlake-sandboxes/#make-a-recipe). (#3178)

### 🚀 Added

- EXPERIMENTAL: [Sandbox sessions](https://farhelm.io/docs/using/tensorlake-sandboxes/#give-each-session-its-own-sandbox) give a session its own Tensorlake sandbox, chosen with **New sandbox** in the session launcher. The sandbox bills while running, and Delete permanently removes it and its files. (#3264, #3265)
- EXPERIMENTAL: [Container sessions](https://farhelm.io/docs/agents/containerized-sessions/) run a session and its checkout in a new rootless Podman container on one of your Linux hosts, chosen with **New container** in the session launcher. Delete removes the container and its files, including unpushed work; recipes for containers and Tensorlake sandboxes now live together in Settings → **Recipes**. (#3321, #3325, #3328, #3329)
- You can now [add an Apple-silicon Mac](https://farhelm.io/docs/get-started/add-a-remote-host/) as a remote host over SSH, provided it does not have the Farhelm desktop app installed. After the Mac reboots, **Update** in its host menu starts Farhelm again. (#3213, #3267, #3298)
- You can now switch to and act on other sessions while one is stopping, restarting, being replaced or deleted, or launching; its result waits on its row. (#3276, #3278)
- You can now let agents manage sessions on their own host without asking, from the host's settings or an approval card. It is off by default, and requests for other hosts still ask. (#3205, #3206, #3208)
- A bell above **Hosts** on the navigation rail now shows failed Trash cleanup, with buttons to retry it or open Trash. (#3243, #3244, #3251, #3315)
- Each host's settings now has its own checkout folder, with Settings → **Checkouts** as the default for the rest. (#3250)
- The host update prompt now offers **Always update**, which updates the listed hosts and turns on automatic updates from then on. (#3269)
- Hovering a host's running setup, update or uninstall, in Hosts or anywhere on its sidebar row, now shows its steps and connection details. (#3272, #3309, #3310)

### 🔄 Changed

- Stop now closes a session's terminal tabs as well as ending its agent, and asks first when tabs are open. Restart still leaves them running. (#3132)
- EXPERIMENTAL: New Tensorlake hosts now start from a snapshot with Farhelm already installed. Preparing that snapshot, for the first host from a recipe and again after 24 hours, a Farhelm update or a rebuild, briefly bills a preparation sandbox. (#3203)
- New terminals now send their screen and scrollback in fewer bytes when you open or reconnect to a session, and very colorful scrollback uses much less memory. Uploads, downloads and tunnels also leave less data queued ahead of your typing on a remote host. (#3252, #3254, #3255)
- On Linux, jobs you start under your own tmux inside a session, and programs that move out of the session's systemd groups, can now keep running after Stop, Restart, Replace, Delete or closing a tab; the tmux server itself still ends. (#3237, #3297)

### 🔧 Fixes worth highlighting

- Agents can now use `farhelm agent` commands and `farhelm spawn` in sessions that are not open on screen. Before, they were refused with "no helm is attached to this session" even while Farhelm was connected to the host. (#3261)
- An agent's request to add a host no longer opens the **Add host** dialog by itself, where it could interrupt your typing; it waits as an approval card whose button opens the dialog. (#3326)
- Agent request cards now keep their answer buttons visible, with long commands and other details scrolling inside the card, and show permissions as short labels. (#3273)
- New checkouts no longer keep failing after interrupted repository-cache maintenance left a Git lock behind. (#3296)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- A broken or malicious host can no longer make a link in a new terminal's scrollback open a different address from the one shown. (#3289)
- Switching back to a session in a new terminal no longer shifts text at the right edge or full-width lines, including after resizing the pane. (#3234)
- Opening another session's actions after a failed action no longer shifts the session list under the click. (#3194)
- Settings now keeps the same size when you switch sections, so its Close button stays put; longer sections scroll inside it. (#3231)
- In the desktop app, the controls at the top of an open session now use their compact style only when the row is short of space, instead of whenever a tunnel is open. (#3288)
- Stopping a session while its agent is starting now says "Exited — stopped before the agent finished starting" instead of blaming the host's systemd user manager. (#3210)
- Editing Custom permission words while a suspended host resumes now cancels the pending launch, so the session launcher waits for another Launch press. (#3174)
- The session launcher now spells the extra-high effort level "xhigh" instead of "Xhigh". (#3232)
- Removing a host can no longer be undone by a sudden power loss, which could bring it back with its old permissions. (#3171)
- In Hosts, a cancelled or replaced Suspend question no longer acts on an earlier Suspend click. (#3299)
- Settings → **Credentials** no longer shows the **Not encrypted on disk** warning twice, and labels the Tensorlake field **Tensorlake API key**. (#3165)
- Tensorlake snapshot builds and connections now offer Farhelm's registered key first, ahead of keys from your ssh-agent and any certificates or hardware-token keys your SSH configuration names; your proxy and jump settings still apply. OpenSSH 7.6 to 7.9 may print a harmless error about loading a library. (#3300, #3312)
- Tensorlake connections now refuse a helm state folder whose path contains `%`, `"` or `\`, with advice on fixing it, because older OpenSSH versions could not connect reliably from one. A setup in such a folder that worked with a newer OpenSSH stops connecting until the folder moves. (#3168)
- Adding a Tensorlake host now refuses a sandbox name already in use that Farhelm did not ask for, instead of taking that sandbox over, and building or deleting a recipe leaves alone another sandbox with the same build name and its snapshots. (#3188, #3190)
- Delivering recipe credentials to a Tensorlake host no longer undoes Claude Code or Codex settings saved during the delivery. (#3173)
- Claude Code and Codex credentials chosen in a Tensorlake recipe now clear out old API keys, extra headers and Claude Code credential helpers left in the host's settings, starting with the next credential delivery. (#3290, #3291)
- Deleting a Tensorlake recipe now always warns that a running build is cancelled and the snapshots Farhelm built for it are deleted, also when a build finished after the editor opened; your own base images and snapshots are kept. (#3187)
- Cancelling the deletion of a sandbox under **Sandboxes not on this helm** in Settings → **Tensorlake** now stops an already queued Delete click from deleting it. (#3186)

## v0.37.1 - 2026-11-07

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#3135)
- Tensorlake (which remains EXPERIMENTAL) recipes no longer keep their own API endpoint tokens, and upgrading removes the ones they had. Re-enter those tokens in Settings → **Credentials** and choose them by name in the recipes that used them. (#3077)

### 🚀 Added

- Every session with something still running in an old terminal (one run by tmux) now gets a notification in the session list, linking to [Move sessions to new terminals](https://farhelm.io/docs/using/new-terminals/), because an upcoming release will forcibly terminate those terminals. Remote hosts show it only once you update them to this release. (#3137, #3139)
- EXPERIMENTAL: Tensorlake recipes can now use a named GitHub token for private checkouts, Claude Code and Codex subscription logins, and named API endpoint tokens from the new Settings → **Credentials**, which stores them unencrypted on the machine running the helm. A ChatGPT login used on more than one host stops renewing on all but one; [Tensorlake sandboxes](https://farhelm.io/docs/using/tensorlake-sandboxes/) has the details. (#3074, #3082, #3086, #3126)
- EXPERIMENTAL: Replacing a saved credential in Settings → **Credentials** updates the Tensorlake hosts already using it, and disconnected hosts get the new value when they next connect. (#3081)
- EXPERIMENTAL: Tensorlake recipe tunnels now work with the host's SSH settings, including ProxyJump. (#3138)

### 🔄 Changed

- The note at the top of a session in an old terminal now asks you to restart, replace, stop or delete it as soon as possible, and to reopen its old shell tabs, which a restart leaves running. (#3136)
- Confirming **Delete all** in the trash now closes it at once, and the trash icon shows which hosts are still freeing disk space; emptying the trash no longer holds up starting, restarting or deleting sessions on that host. (#3131, #3134)
- Hover help on a session row, its summary included, now opens beside the session list, with a pointer and a thin ring showing what it describes. (#3128)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- Starting a session in a new managed checkout no longer stops in its terminal while Git tidies the repository cache; Farhelm now does that in the background afterwards, though another launch of the same repository can still wait for it to finish. (#3130)
- On a Mac, Tensorlake recipe tunnels now close when the desktop app is force-quit or crashes, instead of possibly staying open and still reaching services on your Mac. (#3138)
- Localhost tunnels in the Mac app no longer cut off a service's response when the program using the tunnel finishes sending its request first. (#3135)
- Clicking a file path that a program printed across two lines, breaking it itself near the right edge, now downloads the whole path from either half instead of looking up only the half you clicked. (#3129)

## v0.36.0 - 2026-11-07

### 💥 Breaking

- New terminals now tell programs they run in Farhelm's own terminal (TERM_PROGRAM=farhelm) instead of in tmux. This should have been the case already when we moved away from tmux for new terminals, but due to an oversight we still claimed to be tmux. This change does not affect old sessions that are still on tmux. (#3087)

### 🚀 Added

- EXPERIMENTAL: You can now add a Tensorlake sandbox as a host. Details will change, no backwards compatibility promised. Caveats are called out in the UI. [Tensorlake sandboxes](https://farhelm.io/docs/using/tensorlake-sandboxes/) explains how to set it up. (#2939, #2942, #2946, #2967, #2973, #3050, #3051, #3067)
- You can now mark several sessions in the session list with Shift-click or Cmd-click (Ctrl-click outside a Mac), then stop, delete, pin, unpin, or mark them read or unread together. Only marked sessions the list currently shows are included, and a bulk Delete asks once, listing each session. (#3052, #3053)

### 🔄 Changed

- Hosts with a problem, an update, or setup still running now appear together above your sessions, with their progress and actions in one place. This replaces the separate update banner and card; optional update reminders can still be dismissed. (#3044)
- Pinned sessions now keep a manual order, shared across your devices and kept whatever the sidebar's sort, with new pins at the bottom. You can drag them by their grips or use **Move up** and **Move down** in their menus; after the upgrade, existing pins start oldest session first. (#3041, #3046, #3047)
- Choosing a host on the navigation rail now shows it beside the session list's status filters, with a button to show all hosts again. When no sessions match, the list names the filters in use and offers buttons to clear them. (#3054)
- A host whose sessions all use new terminals no longer runs a tmux server, and the one holding old terminals now stops by itself once the last of them is closed or deleted; Farhelm still needs tmux installed. If tmux is missing or too old, old terminals show as not running, and Delete and Restart of their sessions are refused until tmux is fixed or their agents are stopped. (#3094)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- New terminals now open directly in their own terminal view, without first setting up an old-style terminal. (#3083)
- In a session whose agent runs in a new terminal but which still has old terminal tabs, losing the agent's terminal no longer hides those tabs, so Delete warns before closing their running work. (#3040)
- If a terminal tab stops responding while Delete makes its final check, Delete now refuses instead of closing work that your confirmation said was no longer running. (#3024)
- Delete no longer leaves a program running after Farhelm failed to reconnect to the session's agent or terminal tab, including on macOS. (#3032)
- Turning off a host's command, YOLO or link permissions, or withdrawing tunnel consent, can no longer be undone by a sudden power loss after Farhelm confirmed it. (#3023)
- A newly added host can no longer, in a rare case, finish a launch that another host had been approved for. Agent requests still waiting when you upgrade ask for approval again. (#3025)
- When an agent asks to change a template, its approval card now shows changes to the container image, proxy port and GitHub token file, including removing the container setting. (#3035)
- In a new terminal, clicking a printed web address that a program extended onto the next wrapped line now opens the whole address, instead of sometimes the old, shorter one. (#3018)
- New terminals no longer drop standalone Kirat Rai vowel signs and other unattached vowel or trailing signs from displayed and copied text, which started with the emoji width change in v0.35.0. (#3045)
- With attachment debug logging turned on, control characters in a host's tab names can no longer change how the log displays. (#3036)
- The web UI and desktop app now include the license texts for xterm.js, its size-fitting add-on, and the Visual Studio Code code that xterm.js compiles in, and for the code Farhelm's own terminal took from xterm.js and Visual Studio Code. (#3079, #3095)

## v0.35.0 - 2026-11-04

### 🚀 Added

- When a session launch, Restart or Replace is slow, Farhelm now shows which host it is waiting on and for how long, beside the button or, for a quick launch, at the bottom of the window. If the app stops waiting after a minute, it says that the operation may still finish. (#2970, #2974)
- In the session launcher's search, you can now choose Guarded or YOLO before choosing an agent, as the permission buttons already allowed. If the agent you then choose replaces that choice with a riskier mode, the launcher shows its red warning with Undo. (#2989)
- You can now drop files, images and text onto a new terminal, in a session's agent and in its terminal tabs (this functionality temporarily got dropped in the transition away from tmux/xterm.js). (#2965)
- New terminals now show the hint about holding Shift (Option on a Mac) when a program that uses the mouse keeps a drag from selecting text (fixing another regression from when tmux/xterm.js was replaced). In both kinds of terminal, the hint now appears a few rows above where you let go, or below when there is no room above, so it stays off the text you dragged over. (#2969)
- **Chat on Discord**, in the **Help** menu and in the feedback dialog, opens Farhelm's Discord, where you can talk with the maintainer and other users. (#2963)

### 🔄 Changed

- Agent marks in the session list now have distinct colors, so agents are easier to tell apart. Codex and Goose keep their grey marks because their owners' terms restrict color changes, and every mark on the selected row is white. (#2961)
- Hovering a session in the list now shows its summary beside the list, level with that row, instead of over the sessions next to it. Very narrow windows still show it above or below the row. (#2972)
- The session launcher now shows refusals and errors, such as "Choose a harness first", in yellow so they stand out from ordinary hints. Red still marks riskier permission changes and YOLO. (#2987)
- New terminals hold up typing for less time while Farhelm saves their history, most of all after very colorful output, which is also less likely to leave a terminal showing "Some earlier output could not be recovered". (#2953, #2960, #2964)
- Updating Farhelm or restarting a supervisor now takes less CPU away from the rest of the machine while it saves new terminals' history. (#2952, #2954)

### 🔧 Fixes worth highlighting

- **Uninstall Farhelm** on a remote host no longer fails with "the remote probe answered without reporting its resolved binary" when Farhelm's ssh connection to that host is shared between commands, which is how Farhelm normally connects. Checking a remote host before updating it could fail the same way. (#3005)
- Adding or updating a remote host no longer hangs if copying Farhelm to the host stalls; it now fails, leaving the host free for another attempt. (#3006)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- A session's agent or terminal tab in a new terminal now recovers by itself after briefly losing contact with the process that runs it, instead of staying unavailable until the supervisor restarted. After repeated losses, Farhelm waits at least a minute before reconnecting. (#2950, #2956)
- An emoji drawn wide by a variation selector, as in ❤️, now takes two columns in a new terminal, so the rest of its line is no longer one column off. (#2971)
- In a new terminal, hovering a link that a program printed in several pieces now underlines the whole link and no longer warns falsely that "Link text does not match where it goes", also when the link wraps onto the next row. (#2949)

## v0.34.0 - 2026-11-03

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#2882)

### 🔄 Changed

- Farhelm started life running agent sessions and side terminals inside a tmux that was meant to be an implementation detail, and used xterm.js in the local UI. Farhelm is replacing this with a new system that drops both of those dependencies. New sessions and terminal tabs no longer run inside tmux. Old sessions still use tmux and xterm.js, but a future release will entirely drop support. tmux is still required as a matter of installation dependency for now, until a future release when old sessions running in tmux stop being supported (see next bullet). [Move sessions to new terminals](https://farhelm.io/docs/using/new-terminals/) explains what changes and how to move the sessions you already have. (#2875, #2917)
- Sessions that were already running keep working in tmux, with a note at the top saying that a future release will stop supporting it. Restarting, replacing or cloning a session moves its agent to a new terminal, but its old shell tabs move only when you close them and open new ones. (#2907, #2908, #2917, #2922, #2927)
- Dropping a file onto a new terminal is refused with a message saying to paste it instead. File drag and drop may come back in a later release. (#2899, #2917)
- In a new terminal, text you compose with an input method, as for Chinese, Japanese or Korean, does not show at the cursor until you commit it. (#2899, #2917)
- A new terminal does not show the hint about holding Shift (Option on a Mac) when a drag over a program that uses the mouse selects nothing; holding the key still works. (#2899, #2917)
- In a new terminal, an emoji with a variation selector, as in ❤️, takes one column where tmux gave it two, which can leave the rest of that line one column off. (#2880, #2917)
- Quitting the desktop app no longer stops its supervisor, the background part of Farhelm that runs your sessions; opening the app reconnects to it, and on a Mac `farhelm uninstall` stops it. The supervisor's log is now `supervisor.log` in Farhelm's state directory instead of the app's log. (#2870, #2873, #2916)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- The helm no longer starts another connection attempt to a host while it is shutting down or removing that host. (#2929)

## v0.33.0 - 2026-10-30

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#2825)
- Custom commands, resume commands and wrapper prefixes, saved ones included, are now run by Bash. Characters such as `~`, `$`, `*`, quotes, `;` and `|` now do what they do in a shell, instead of being passed along as plain text. (#2847, #2848)
- Wrapper prefixes saved before this release lost their quotes, so `--profile 'work space'` now passes `work` and `space` as two separate words. Any saved prefix that needs its quotes has to be typed in again. (#2848)
- In a custom command, a placeholder such as `{cwd}` must now stand alone, without quotes or other text attached, so `--dir={cwd}` no longer works. A saved command that breaks this rule is refused the next time it starts. (#2847)
- Containerized sessions now use an image already loaded into Podman on that host, named in the new **Image** field, instead of an image archive file; Farhelm does not download images. Anything set up with an archive, including saved templates and existing sessions, needs an image before it can launch again (**Replace with** can set one for an existing session). (#2825)
- A containerized session that uses a wrapper prefix now needs `bash` installed in its image. (#2848)
- New containers now run as an account matching your own user name, user ID and home folder where the image allows it, instead of always the image's user 1000; existing containers stay as they are until replaced. If your user ID is not 1000, an image set up only for user 1000 may need its agents installed for all users, with their default settings in `/etc/skel`. (#2832)
- A new container may now fail to start if your user or group ID is very large, as with some directory-service accounts, and rootless Podman cannot map the account Farhelm picks in the image. (#2832)

### 🚀 Added

- You can now see your keyboard shortcuts, including which templates are on ⚡ and the number keys, with Cmd+/ on a Mac, Ctrl+Shift+/ elsewhere, or **Keyboard shortcuts** in the **Help** menu. They are also listed on the [keyboard shortcuts page](https://farhelm.io/docs/using/keyboard-shortcuts/). (#2827)
- After Cmd+X in the Mac app, or Ctrl+Shift+X elsewhere, you can now combine templates by typing their names separated by spaces, with suggestions as you type and Tab to complete a name, as well as with number keys. New template names cannot contain spaces; existing names with spaces still work. (#2828, #2829)
- Each host's supervisor log now shows how long each permanent delete from Trash, and each cleanup of an unused prepared checkout, took, step by step, to help find out why cleanup is slow. (#2839)

### 🔄 Changed

- The host rail, the column of icons at the left of the sidebar, is now called the navigation rail and no longer widens when you point at it. Full host names are in each icon's tooltip, and a new button below Help widens the rail beside the session list; each device remembers the choice. (#2841, #2849)
- Farhelm no longer waits for the disk after each small change to its saved state, which could hold things up on a busy host, but an OS crash or power loss can now lose the latest changes; earlier ones stay intact. A backup taken while Farhelm runs should also copy the new `-wal` and `-shm` files next to each database. (#2840)
- In the template editor, Save is now greyed out when there is nothing to save, so you can tell a save went through. (#2845)

### 🔧 Fixes worth highlighting

- On hosts running tmux 3.8 (on a Mac, that is whichever tmux is installed; the tmux Farhelm ships for Linux is still 3.7c), Restart, Replace, Stop and Delete now work on a session whose agent has exited, and so does closing a terminal tab whose shell has exited. One gap remains on tmux 3.8: if an agent switches to another conversation right before it exits, a later Restart can bring back the earlier conversation. (#2861)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- Restart and closing a terminal tab no longer act on a different terminal of the same session when the one they meant is gone, and a tab is now closed automatically only after checking again that its shell really has exited. This came out of looking into commands being killed in terminal tabs during heavy output, which is still unexplained. (#2846)
- When keyboard focus is on a dialog itself, where Enter runs the dialog's main action, focus no longer jumps to Cancel when the dialog updates. (#2817)
- The Settings gear is now round, with evenly spaced teeth, instead of looking squashed. (#2826)
- In the Templates list, the ⚡ is now an outline for ordinary templates and filled amber for the quick-launch one, so you can see at a glance which template quick launch uses. (#2844)
- Requests that wait for a slow settings save no longer give up slightly before their time limit. (#2816)

## v0.32.0 - 2026-10-29

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#2786, #2791)
- Codex sessions now need Codex 0.156.0 or later on every host that runs them, and a custom Codex command that puts `{farhelm_args}` after `exec`, passes `--remote`, or runs `codex agents` or `codex queue` now fails. Farhelm now starts Codex without its shared background server, so with conversation hooks turned off Codex no longer runs one session's commands in another session's environment. (#2820)

### 🚀 Added

- Agent sessions on Linux hosts can now run in a rootless Podman container, using an image you provide and a local API proxy, by turning on **Containerized** in the session launcher for a managed checkout. This is experimental and may change quickly; the [containerized sessions guide](https://farhelm.io/docs/agents/containerized-sessions/) covers setup and limits. (#2791, #2793)
- A containerized session's terminal tabs run inside its container too, and Stop stops the whole container, tabs included. Restart and agents' `farhelm` commands are unavailable inside the container. (#2791, #2792)
- A containerized session keeps the agent away from the rest of the host's files, but not from the network or the checkout: anything it writes there, such as Git hooks, can later run with your full access when Git or an agent runs in that checkout outside the container. (#2791, #2793)
- The Hosts button now marks available remote-host updates, and the session list shows a reminder that can update the hosts it names, as a dismissible card for optional updates or a banner when a required update keeps you from using a host's sessions. (#2807)
- Settings has **Update remote hosts automatically**, off by default, which updates remote hosts even with no window open. A failed automatic update is not retried until the host reconnects or the helm restarts. (#2808)
- The session list can now be filtered by host, from a new host rail beside it that shows each host's mark and state, and by status, choosing All, Running, Waiting or Idle below the list's title. Picking a hidden session in the quick switcher sets both back to All. (#2749, #2750)
- Hosts without an alias now show a short name, the first part of the hostname or the whole IP address, on the host rail and in session rows. Pointing at the rail or moving keyboard focus into it shows the full names. (#2810, #2811)
- Farhelm now has a light appearance. A new Appearance section in Settings follows your device's appearance with System, or overrides it on that device with Dark or Light. (#2731)
- Muse sessions can now resume their conversation with Restart and handle `$farhelm` requests; this needs Muse 1.4.14 or later, and existing Muse sessions must be recreated with Clone or Replace with first. Farhelm also shows when Muse is working, idle or waiting on its folder-trust question, but its other questions and approval prompts may show as idle. (#2788, #2789)
- Templates saved from New, Clone or Restart with can now be used in Restart with when their fixed choices match the session, and Replace with accepts a template that names the session's own host. A template naming a different agent, host, folder or session name is still refused. (#2711)

### 🔄 Changed

- Farhelm has a new look: a blue-gray palette with solid periwinkle selections, Inter for interface text, and the same compact styling for switches, buttons, menus and dialogs. Terminal text, paths, commands, versions and ages keep their monospace font, and the terminal keeps its colors. (#2729, #2730, #2732)
- Labels, menus and notices throughout the interface now use sentence case. (#2767, #2771, #2772, #2773, #2774, #2775, #2776, #2781)
- Hosts now opens the host management panel in place of the session list. Host work carries on after you close it, and a failed or uncertain result leaves a warning on that host's icon in the rail. (#2750)
- The session list's sort order is now its title, with Compact in that menu, and Trash, Templates and New are compact icon buttons. Settings and Help sit at the foot of the host rail. (#2747, #2750)
- The toolbar at the top of an open session uses icon-and-label controls, separate menus for Restart and Replace, and zoom buttons showing the terminal text size in points, which stay visible when tabs scroll. (#2753, #2806)
- In the desktop app, tunnels sit beside the tabs in a pill whose list can close one or all of them, even while the host is disconnected. (#2754)
- The button for opening a terminal is a square **+** after a divider, so it no longer looks like a tab. (#2805)
- Settings and dialogs share the same headings, buttons and layout, with Cancel before the main action and the actions in a footer that stays visible while the content scrolls, including in the session launcher and Trash. On phones, Trash's stacked footer buttons leave less room for the archive list. (#2761, #2762, #2787)
- Settings sections have icons, the session launcher groups its fields into labeled rows, and menus of session actions and template number shortcuts describe each choice, with destructive actions set apart in red. (#2756, #2757, #2762)
- Links in the app are a readable blue and always underlined, including the help link in Settings, which was hard to read on the dark background. Links that open a page outside the app end in ↗. (#2710)
- Managed checkout trash is now a hidden `.farhelm-trash` folder, and existing trash moves there automatically. Restarting a session that was started inside the old trash location can fail after the move. (#2744)
- A terminal now appears only once its bundled JetBrains Mono font has loaded, so a slow connection leaves it empty for a moment instead of switching fonts after about three seconds. If the font fails to download, the terminal stays empty until the page is reloaded. (#2700)

### 🔧 Fixes worth highlighting

- Updating Farhelm on the Mac no longer deletes a version that is still in use, which could make new sessions, Restart and agents' `farhelm` commands fail until Farhelm was quit and reopened. A `farhelm` command in a session whose version was removed now runs the installed version instead. (#2058, #2059, #2061, #2065)
- Emoji in terminal output now take the same two columns agents use when redrawing status lines, so the text after them stays aligned as output arrives and after reconnecting. (#2723)
- Menus highlight one choice at a time. The pointer and the arrow keys could highlight different choices at once; now arrow keys continue from the choice under the pointer, and Enter runs the highlighted one. (#2803)
- Permanently deleting from Trash now shows progress for each checkout instead of holding the page with no feedback, and gives each checkout up to fifteen minutes to finish before calling the result uncertain. (#2724)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- On the Mac, an interrupted install no longer leaves behind a lock folder that had to be deleted by hand before the installer would run again; the next run finishes the install. (#2065, #2066, #2739)
- The Mac app's automatic updater no longer reinstalls Farhelm after you uninstalled it, replaces a newer version you installed from Terminal, or installs over an interrupted install or uninstall. After an interrupted one, it pauses with a warning on the version number in the sidebar that gives the command to finish the job. (#2065, #2067)
- Uninstalling Farhelm on the Mac refuses while any program still runs a version of it, naming the version and an `lsof` command that shows which program, and running uninstall again finishes an interrupted one. An uninstall started from a session still running an older release refuses; quitting Farhelm and running `~/.local/bin/farhelm uninstall` from a terminal outside it works. (#2068)
- When uninstalling from a host is refused because its identity changed, the message now points to the host list, where spaces in the identities are visible, instead of quoting values that could look identical. (#2708)
- Restart with no longer automatically trusts Codex or Pi in a managed checkout whose folder was replaced outside Farhelm. (#2738)
- After Restart with chose a different Pi or OMP conversation, a later Restart no longer returns to the old conversation when Farhelm could not set up conversation reporting. Restart stays unavailable until the agent reports its conversation. (#2742)
- Claude sessions started through more than one wrapper program that stays running can now resume their conversation with Restart. Sessions already running when you upgrade need a relaunch before Restart reliably follows the original Claude rather than another one started inside the session. (#2725, #2727)
- The trust reminder for managed checkouts now also appears when Codex's folder-access question offers Quit. (#2718)
- Settings and the Templates dialog now report failed saves of terminal frame colors, quick-launch naming, terminal link-click behavior, trust hint visibility and the ⚡ quick-launch mark, instead of showing them as saved. A failed **Don't show again** brings the trust hint back with an error. (#2713, #2714, #2715)
- Escape in the session launcher's save-as-template panel closes only that panel, keeping your session setup even after a refused save, which now also returns keyboard focus to the template name. (#2709)
- On Replace's YOLO question, Cancel stays unavailable while **don't ask again** is saving, so a failed save keeps the question open with its reason. (#2707)
- Terminal-link error messages no longer cover the warning when you confirm deleting, restarting or replacing a session. (#2740)
- In the desktop app, clicking plain **delete** in Templates keeps its Undo offer even if the list changes before the screen updates, instead of deleting the template permanently. (#2745)
- If a template deletion's reply is lost, Templates now says the deletion may have happened and refreshes the list, without offering Undo. (#2748)

## v0.31.0 - 2026-10-23

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#2511, #2674, #2681)
- Agent commands now use the full session IDs from `farhelm agent sessions`, and discovery JSON uses schema version 7 with UUID host IDs. Scripts using bare session IDs need to use those full IDs; only the caller's exact own `FARHELM_SESSION_ID` remains accepted bare. (#2367, #2368, #2369, #2370)

### 🚀 Added

- Managed-checkout launches can now reuse a checkout prepared in the background, making the next launch faster. This is on by default under Settings → checkouts and uses one extra checkout's disk space per repository and host; the [prepared-checkout guide](https://farhelm.io/docs/using/start-a-session/#prepared-checkouts) explains when hooks and filters run and when Farhelm falls back to a fresh clone. (#2510, #2511, #2512, #2647)
- The session launcher remembers your last agent-launch folder separately for each host, so switching hosts no longer carries one machine's path to another. A selected session on the same host still takes precedence, and folders you explicitly choose stay put; command launches and launches into a new managed checkout do not change the remembered folder. (#2669)
- Agents can ask to add a host, change its alias, icon or color, or remove it. Every request needs your approval, even with **Run farhelm commands without asking** enabled; removing a host leaves its supervisor and sessions running, and approval to add a host does not mean setup has finished. (#2674, #2680, #2681)
- Add host now accepts an optional alias alongside the destination. Adding a destination already in your hosts is refused before connecting, with the existing host named in the explanation. (#2666, #2667)
- Restart with now uses the session launcher, including search and template shortcuts. It accepts templates that leave the agent/command choice, agent type, host, folder, session name and first message unset; these partial templates can be written through agent commands, but the Templates editor cannot yet create them and templates saved by New or Clone cannot be used as saved. (#2683)
- The YOLO confirmation in the session launcher and Restart with can now start the same launch in guarded mode instead, when you explicitly chose YOLO and the agent supports guarded mode. (#2506, #2576, #2655)
- The session launcher warns when a folder does not exist on the selected host, while still allowing Launch. A refused launch shows a prominent **Not launched.** alert and marks the folder field when the refusal concerns that folder. (#2675, #2677, #2678)
- Host and unavailable-session details now show which connection step is pending, distinguishing SSH login problems, missing Farhelm, a missing or silent supervisor, and unfinished setup. Failed attempts include the last SSH error lines, while timeouts against older hosts explain what Farhelm could not establish. (#2502, #2505, #2507, #2567)
- Search in the session launcher offers unmatched text as a session-name choice and explains searches with no choices. Enter reopens hidden search or repository suggestions before choosing one, waits while setup is loading, and gives a specific explanation for invalid custom permission flags. (#2444, #2450)

### 🔄 Changed

- Removing and re-adding a host now starts its pins, seen state and notification marks fresh. The upgrade also clears old viewer state and the last selection when Farhelm cannot tell which host an old session ID belonged to. (#2367, #2368, #2369, #2370)
- Settings now groups its choices into sections beside a sidebar, with a **‹ settings** button on narrow screens. Switching sections keeps unsaved fields and pending saves; closing Settings still discards unsaved fields. (#2447)
- When the open session goes away, Farhelm returns to the most recently visited session still listed in the sidebar. This history is shared across windows and remembered across reloads. (#2439, #2441)
- Quick-launch sequences show queued templates in a larger amber indicator centered over the terminal. While the session launcher is open, the indicator stays at the bottom so you can keep editing. (#2426)
- Repeated managed-checkout launches spend less time copying cached Git history. An occasional launch takes longer while Git consolidates the cache for later checkouts. (#2508)
- Signing in again after a browser session expires now reloads the page from the helm's saved state. Open dialogs and unsaved drafts are lost in that reload. (#2614)
- A setting the app could not save no longer returns later through a silent retry after signing in again. It remains in effect until the app next reads your saved settings, then disappears; failed moves of a template's quick-launch mark also show the mark where it was actually saved. (#2623)
- Retrying a session creation with the same key after deleting its session now starts a fresh attempt, with agent approval still required. Refused attempts keep their answer for 24 hours before the key can be used again. (#2497)
- The helm can finish an authenticated action after its client disconnects while the request is arriving. Uploads, downloads and operations meant to stop when their caller leaves keep that behavior. (#2458)
- Refused host uninstalls now explain version and identity problems and offer Remove to forget the host without changing it. When another entry reaches the same machine, the explanation names that entry and how to uninstall through it. (#2491, #2605)

### 🔧 Fixes worth highlighting

- Starting a session, checking or recovering a new GitHub checkout, and opening or reconnecting a terminal tab no longer pause typing in other sessions on that host while waiting for another session operation. (#2409, #2456, #2457)
- Localhost tunnels on the Mac now always use a locally chosen port, preventing a remote service from occupying the browser helm's address and reading its saved sign-in. Remote apps that put their own localhost port into links or redirects now need to be opened through the tunnel's link. (#2364, #2635)
- On Linux, the helm now rejects certificates from the eMudhra intermediate authorities whose keys leaked in October 2026, even before the system's certificate package is updated, through the [upstream certificate-validation fix](https://github.com/rustls/webpki/pull/546). macOS already blocks them through the operating system. (#2464)
- Session confirmation buttons keep focus when a terminal reconnects or a terminal tab disappears, so Enter intended for the question no longer goes to the terminal. (#2357)
- Starting or restarting an agent, replacing a session, or opening a terminal tab now reports an error if its folder cannot be entered, instead of silently using the home folder. Agent launches also return to the session folder if shell startup files change directories; terminal tabs keep normal shell startup behavior. (#2363)
- An agent that exits before it starts now leaves an error showing the failed startup step, exit code and available output, including on macOS hosts. (#2493, #2499)
- Host uninstall refuses while anything is mounted on or inside the folder it would delete, preventing files from another mounted folder from being deleted with Farhelm. (#2646)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- A different folder placed at an old managed checkout's path no longer inherits its automatic agent trust, and an agent spawning into an ordinary folder no longer carries that trust from its parent. Launch and Restart approval cards now show when checkout hooks, settings and commands will be trusted. (#2349, #2353, #2354)
- Session attachments are restored after an interrupted deletion when the session itself survives, instead of being thrown away at the next startup. (#2640)
- The trash's delete buttons briefly pause when its list moves, preventing a click from permanently deleting a different checkout that moved under the pointer. (#2651)
- Saving or renaming a template no longer overwrites one an agent or the command line created under that name after the dialog opened. The dialog refuses the save and says the name is taken. (#2658)
- Changing template shortcuts in an already-open Templates dialog no longer restores assignments changed elsewhere. A failed number-key save now reports uncertainty and rereads the assignments instead of silently retrying later and potentially launching the wrong template. (#2431, #2583, #2679)
- Retrying Replace after a lost authentication reply or reapplying unchanged launcher choices no longer starts an extra session when the first launch succeeded. (#2393, #2398, #2536)
- A terminal finishing loading no longer takes keyboard focus from a button you moved to after selecting the session, preventing Enter intended for that button from reaching the agent. Selecting a session and typing immediately still types into its terminal. (#2656)
- Dialogs keep Tab within their controls and prevent interaction with the page behind them, while agent approval cards remain answerable. Closing a dialog releases the page before focus returns or another dialog opens. (#2534, #2535)
- Host setup, uninstall and refusal questions wait for another open dialog to close and then appear one at a time, preventing overlapping questions from ignoring clicks and keys. (#2408)
- Approval answers, host dialogs and session outage explanations stay reachable in short windows. Long outage explanations can be scrolled with the pointer or keyboard while sessions and hosts in the sidebar remain clickable. (#2406, #2411, #2419, #2654)
- The session launcher's checkout-folder field keeps your draft and keyboard focus when an unrelated settings change arrives while you type. (#2394)
- Saving an unchanged checkout folder or post-clone command in Settings no longer overwrites a change made elsewhere or strips a trailing space from an existing folder name. An edited checkout folder still has surrounding whitespace removed. (#2397, #2663)
- Rerunning the Mac installer repairs a damaged program for that version instead of reporting success over a copy that cannot start. (#2662)
- Updating a host refuses before changing anything when a newer build has upgraded its saved data beyond what the update can read. This needs database-version reporting in the newer build; older development builds without that reporting are still not detected. (#2649)
- Retrying an uninstall while a host cannot connect now refuses if its supervisor is still running, preserving sessions Farhelm cannot check. (#2648)
- Quitting and quickly reopening the desktop app no longer lets the old supervisor's unfinished cleanup delete the new supervisor's launch files. The reopened app waits for cleanup and reports that the previous supervisor is still shutting down if it takes longer than about 20 seconds. (#2637)
- Links work again in the frozen terminal screen kept after a refused reconnect or takeover. (#2403, #2597)
- Right-clicking a terminal no longer copies an old selection over newer clipboard contents. (#2399)
- Session and host menus, notification lists, template number menus and the desktop update menu close when updates move their buttons or rows, instead of floating beside a different item. Session menus also close when a failed session list recovers, preserving any pending Delete or Replace question for the next opening. (#2379, #2430, #2544, #2545, #2547, #2548, #2550, #2552, #2555, #2556, #2652)
- Terminal connection notices and upload errors display invisible and direction-changing characters visibly, so host text cannot hide or reorder the explanation. (#2388)
- Session action names for assistive technology spell out hidden formatting characters in titles, matching the visible title. (#2359)
- The warning after copying a session's command or folder continues to describe the copied value if the details refresh. (#2358)
- The Templates editor shows invisible formatting in names visibly and preserves existing names when saving other edits. (#2428)
- Cloning a session shows invisible formatting in its repository name visibly throughout the launcher, and keeps such an inherited name read-only until cleared. (#2480)
- Shortened folder suggestions no longer show broken fragments of the markers for invisible characters; the full path remains in the tooltip and available to screen readers. (#2473)
- Native startup errors display hidden characters in reported versions and installation identities visibly. (#2471)
- Farhelm refuses to start its supervisor from a program folder containing a colon, which could make sessions search unintended folders for commands. (#2361)
- Agent-requested links using IPv6 forms of local IPv4 addresses, or IPv6 addresses reserved for local use, now need local-network approval rather than counting as public links. (#2630)
- Terminal links refuse clicks while a tooltip, quick-launch indicator or tunnel-error notice covers their destination preview, and the explanation stays above the covering surface. Refusal explanations also stay visible when terminal output redraws the link. (#2348, #2392, #2596)
- Repeated copies of a web link on consecutive terminal rows no longer show a false destination warning. (#2401)
- Bare filenames such as `backup.7z` and `backup.001` now offer file hover and download without a directory prefix. (#2396, #2575)
- A modified click in the desktop app opens a downloaded file only when its hover offered opening, even if another window changed that file type's setting. (#2351)
- Quitting the desktop app during a download removes its hidden partial files from Downloads; files left by a crash, force-quit or an older build remain untouched. (#2440)
- Closing a tunnel still finishes and updates other clients if the client that closed it disconnects during shutdown. (#2445)
- Saving managed-checkout agent trust or dismissing its hint still updates other clients if the saving client disconnects before completion. (#2443)
- Updating a host first added with an incompatible Farhelm no longer shows a false **host changed** warning after reconnecting. Real destination or identity changes show both values and advice. (#2501, #2504, #2571)
- Host uninstall works when the home folder is reachable at two paths, while still refusing shared installations and keeping the host's data. (#2551, #2574, #2668)
- Uninstall refuses before confirmation when the host's default data path contains control characters or invalid text, instead of stopping after disabling its supervisor. (#2650)
- Setting up, updating or removing a host stops waiting after a few seconds if a local SSH helper keeps output open after the remote command finishes. Sending files during setup or update can still wait that way. (#2415, #2664)
- Removing a host and confirming its setup, update or uninstall act on the host and plan shown in that confirmation, even if input was queued while the question changed. (#2586, #2590)
- Focus stays on a usable control when a host setting finishes saving or SSH help finishes loading, and closing SSH help returns focus to Add host. (#2407, #2424)
- Dialog text remains reachable with Tab while a request leaves no usable controls, and a delayed SSH help reply preserves focus on an agent approval answer. (#2537)
- Automatically closing a notification list returns focus to its bell when the list held focus. (#2427)
- Menu arrow keys no longer take focus back after you have moved it elsewhere. (#2438, #2569)
- When an update installs while its check button has focus, focus moves to the restart control. (#2405)
- The help for **Run farhelm commands without asking** now says that it also permits agents to delete sessions and templates. (#2661)
- The session hover summary includes observed YOLO as well as the stored launch setting. (#2378)
- A queued quick-launch sequence uses the template names shown when Enter was pressed, even if another client changed the shortcut assignments. (#2355, #2598)
- Incomplete quick launches explain what still needs completing without asking you to repeat a prefix already entered, and pick up changed shortcuts and deleted templates. (#2425)
- Opening the template list refreshes shortcut labels changed by an agent; changes while it stays open still appear at the next opening. (#2382)
- The `farhelm agent templates` table shows custom permission flags with quoting that keeps separate arguments visible. (#2433)
- The Templates dialog keeps edits when a stale Discard click arrives after **keep editing**. (#2593)
- Choosing a custom model keeps a compatible reasoning effort while custom permission flags are empty or unfinished. (#2391)
- Selecting the current agent again keeps custom permission flags, including unfinished quotes and spacing. (#2389)
- Reset choices discards custom permission flags so choosing another agent cannot bring the old flags back. (#2523)
- Editing custom permission flags while a launch is in progress no longer changes the pending setup or its retry. (#2515)
- New, Clone and Replace with can retry after a refused launch's folder is restored, without editing or reopening the launcher. (#2390)
- Applying a template that changes a launch clears its previous YOLO question. (#2538)
- Replace from the sidebar and the top of a session can no longer leave two YOLO questions for the same session. (#2410)
- Replace with's recent-setup rows say **replace** and announce the same running-session warning as the replace button. (#2653)
- In the desktop app, Replace with preserves the old session if it starts running between your action and the launch; the launcher reports when both sessions now exist. (#2595)
- A retry of an interrupted session creation no longer removes, stops or relaunches a session that has since been restarted. (#2570, #2638)
- Farhelm clears temporary launch files after refused session creation and avoids repeating completed cleanup when stopping an agent that could not start. (#2518)
- Existing repositories appear in launcher suggestions when the host selects a separate Git configuration file. (#2412)
- With conversation hooks disabled, Restart with forgets the previous conversation when choosing another, so a later Restart cannot reopen the one you left. Plain Restart remains unavailable until Farhelm learns the current conversation; Restart with can still use a conversation you name. (#2636)
- A second Grok or OMP running inside an existing session no longer takes over which conversation Restart resumes when the outer agent uses an unfamiliar Grok program name or runs OMP's entry file directly through Bun. Unrecognized Grok launches leave Restart unavailable. (#2639, #2641)
- Recovering an interrupted Delete no longer leaves an intact checkout missing from the trash list. (#2374)
- The trash keeps unknown archive sizes marked partial and no longer says it is empty when some folders could not be inspected. (#2402, #2404)
- On filesystems without folder creation times, session deletion leaves checkout folders where they are and the trash refuses to delete them, because Farhelm cannot distinguish a replacement folder at the same path. Common Linux and macOS filesystems are unaffected. (#2634)
- Farhelm's private Linux tmux now finds terminal definitions in normal system locations, fixing manual attachment from a terminal and avoiding reads from its vanished build folder. Sessions in the app were unaffected. (#2657)

## v0.30.0 - 2026-10-18

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#2192, #2206, #2227, #2255, #2257, #2265, #2271, #2273, #2325)
- Workspace trust, which lets Codex, Muse and Pi load a project folder's own settings and extensions without asking first, is no longer chosen in the session launcher. It now comes from separate Settings switches, off by default, that apply only to managed checkouts. The `--trust` command-line option is gone, so scripts that pass it need it removed, and the trust saved in older templates is ignored. Codex and Muse show a hint beside their trust question that opens the matching setting. (#2255, #2256)

### 🚀 Added

- You can now give a new session an initial prompt in the session launcher, in a launch template or on the command line, and the agent receives it once when it starts. Goose, Pi and custom commands do not take prompts. (#2200, #2202, #2203, #2238, #2295)
- You can now set a wrapper prefix, a command that runs the agent for you (for example `nice -n 10`, to run the agent at a lower priority), in the session launcher or a launch template, and keep Farhelm's agent status, conversation tracking and Restart. Agents can pass `--wrapper` too; on hosts that ask before YOLO launches, a wrapper an agent supplies needs your approval. (#2271, #2272)
- You can now combine launch templates from the keyboard: Cmd+X in the Mac app, or Ctrl+Shift+X elsewhere, followed by their number keys and Enter. A template that leaves some choices open can have a number key too; pressed alone, it opens the session launcher. (#2225, #2228)
- Your template shortcuts now also work while the session launcher is open: each press fills in that template's choices, and nothing starts until you choose Launch. (#2310)
- Cmd+J on a Mac, or Ctrl+Shift+J elsewhere, opens a list of your templates: type a name and press Enter to start from that template. Browsers may keep the key for their own shortcut; the desktop app does not. (#2316)
- Quick launch now offers to name the new session once it has already started, so naming never holds up the launch. Enter or Escape keeps the default name, and a Settings switch turns the offer off. (#2233, #2234)
- Cmd+W in the Mac app, or Ctrl+Shift+Backspace in a browser, now deletes the open session, with the same confirmation as its Delete button. Cmd+L, or Ctrl+Shift+L in a browser, renames it. Cmd+W no longer closes the Mac app; the close button and Cmd+Q still do. (#2221, #2230)
- In the session launcher, you can now type `guarded` to pick Guarded permissions, `perms:` to find the approval modes your agent offers, and `effort:default` to go back to the agent's default effort. (#2297, #2301)
- Agents can now delete other sessions with your approval, and stop their agent first when they ask to. (#2192)
- Agents can now assign the ⚡ quick-launch mark and number keys when they create or edit launch templates; the approval card names the template a shortcut moves from. (#2273, #2274)
- Your Mac can now have its own icon and color, like a remote host. A Settings switch, off by default, colors each terminal's thin frame to match its host, and the session launcher's host list shows each host's mark. (#2266, #2269)
- In the Mac app, Cmd-clicking a localhost link in a remote session, or choosing **Tunnel and open** on its link card, now opens that service through a tunnel to the host. Tunnels are off until you accept a security warning, last until you close them, delete the session or quit the app, and can be turned off again in Settings. (#2227, #2229, #2231)
- In the desktop app, Cmd-click (Ctrl-click on Linux) can now open downloaded JSON files, alongside Markdown and plain text, and Settings lets you choose which file types open this way. (#2296, #2299)

### 🔄 Changed

- When you add, update or uninstall Farhelm on a remote host, the confirmation now lists every step it will run, and the host row shows the same steps while they run. If Farhelm cannot plan the work or refuses it, a dialog shows the reason. After an uninstall, a short notice names the removed host and where its data remains. (#2298, #2303, #2305, #2307, #2311, #2317)
- The session's name, host, directory and command now sit in a slim bar under the terminal, and the terminal tabs and action buttons share one row at the top. (#2253)
- Hovering a session in the sidebar now shows one summary with its full name, host, directory, agent, status and activity times. (#2300)
- When a session's host is unreachable, one calm card now explains why, and an open terminal keeps its last screen dimmed and reattaches by itself when the host returns. (#2198)
- Once Farhelm sees an agent running without safety checks, its shield now stays YOLO until that agent is restarted, even if the agent later asks before acting. (#2251)
- Links on pages served from other local ports can no longer open the browser helm; opening it from the address bar or a bookmark still works. (#2219)

### 🔧 Fixes worth highlighting

- You can now press the same quick-launch key several times in a row to start several sessions from one template, even when the template clones into a managed checkout. Each new session gets its own checkout and the template's name with a number added, such as `review-2`; before, the second press was refused because the folder was taken. This applies to existing templates too; a template set to a fixed name still reports the clash. (#2325, #2328, #2330, #2332)
- Sessions in fresh GitHub checkouts failed to start on hosts where Git's `safe.bareRepository` setting is `explicit`, a security setting that stops Git from using a bare repository unless it is named outright. Farhelm keeps a bare copy of each repository to clone from, and now names it outright, so these sessions start without you having to relax the setting. (#2199)
- Retrying Replace from another button, or after reopening the session, no longer starts an extra agent when the first attempt had already created the replacement. (#2205)
- Terminal links whose destination hover is covered by an approval card, or cut off by the window, now refuse to open, so you always see where a link goes before it opens. (#2254)
- On a Mac with a Force Touch trackpad, dragging the window by its header now works every time. (#2318)
- You can now move the Mac app's window by dragging anywhere along its top edge, and double-click there to zoom it, like any other Mac window. (#2319)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- After Replace fails because the session's folder is missing, restoring the folder and trying again now works from both the sidebar and the top of the open session. (#2206)
- Escape now cancels the Restart, Replace and Delete questions at the top of an open session and returns to its terminal. (#2218)
- Clicking empty space in the session launcher or another dialog no longer loses your place, and Enter uses the dialog's main action when the dialog itself has focus. (#2267, #2294)
- Open menus now keep keyboard focus when a session's terminal appears, which also stops the help menu closing by itself in narrow desktop windows. (#2315)
- Menu arrow keys now follow focus more reliably during a quick burst of presses. (#2232)
- Host setup and uninstall plans, the trash list, SSH connection help, host removal details and a few other panels can now be scrolled with the keyboard in the Mac app and Safari. (#2190, #2191, #2222)
- In the Mac app and Safari, pressing Enter or Escape to finish typing with an input method less often submits or closes the dialog. (#2194)
- The template editor now shows invisible and direction-changing characters in older templates' session names. (#2204)
- Starting Farhelm no longer waits on Claude's settings lock to tidy up its managed-checkout trust entries. (#2201)
- Cancelling a terminal file download before it starts no longer holds on to a little helm memory. (#2197)

## v0.29.0 - 2026-10-16

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#1992, #1995, #2012, #2070)
- The permission choice when you start a session is now **guarded** or **YOLO**, replacing **default** and **YOLO**. Default left permissions to the agent's own configuration, which could itself be set to skip every check. Guarded instead passes each agent the flags for a mode that checks its actions (`--permission-mode auto` for Claude and Grok, `-a on-request -s workspace-write` for Codex, `--permission-profile :auto-review` for Muse), so a guarded session should not be YOLO even if your agent is configured that way. Farhelm cannot guarantee it: these modes can still approve some actions on their own, your agent's own allow rules still apply, and the agent can be switched to another mode after it starts. Sessions started before this release without a permission choice count as YOLO until you relaunch them with Clone, Replace with or Restart with. (#1992)

### 🚀 Added

- You can now get [ntfy](https://ntfy.sh/) alerts, set up in settings, when a session needs you, even away from Farhelm. In the desktop app, alerts are sent only while its window is open. Anyone who knows an ntfy.sh topic can read its alerts. (#1986, #2098, #2013)
- You can now keep a session above your other sessions with **Pin to top** in its menu. (#2064)
- You can now mark one template with ⚡ and start it with Cmd+P on a Mac, or Ctrl+Shift+P elsewhere, without opening the session launcher. (#1994, #2062)
- You can now give a template a number key in Templates and start it with Cmd+0–9 in the Mac app, or Ctrl+Shift+0–9 elsewhere. (#2008, #2013)
- You can supply your own permission flags for Claude, Codex, Grok, Muse, Cursor and OMP. Farhelm does not check them and always treats such sessions as YOLO. (#1995, #2163)
- You can now start, restart or clone a session in a specific agent conversation by giving its session ID. This is useful to adopt a session you started outside Farhelm, or when Farhelm had trouble tracking which conversation your agent is in. (#2012)
- In the desktop app, you can now Cmd-click a file path in a terminal (Ctrl-click on Linux) to save it and open it in its default app; only .md and .txt files open. File hovers now show a file icon, a clearer path and a readable size. (#2034, #2085, #2092, #2095)
- The session shield now tries to notice when Claude, Grok, Muse or Cursor switches itself into a no-checks mode, and turns to YOLO with the observed mode named on hover. This is best effort. (#2063)
- If you turn it on in Settings, Farhelm answers Claude Code's question about whether you trust the folder for each new managed checkout ahead of time, so Claude does not stop to ask. It is off by default. (#2070, #2089)
- Settings has a new **skip session confirmations** option, off by default, so delete, replace, restart and closing a shell tab act on the first click. YOLO, host and trash questions still ask. (#1993, #2054)
- A welcome card points you to Get started and to private feedback the first time you open Farhelm, and once after this update. Dismissing it applies to all your windows; **welcome** in the ? menu brings it back. (#2014, #2015)
- The ? menu has a new **release notes** item, which opens the release notes in your browser. (#2006)
- For hosts that ask for a second factor on every ssh login, **? → ssh needs 2FA?** shows the two commands to start Farhelm's connections yourself. The Add host dialog links to the same help. (#2018)
- In the desktop app, you can now click the version in the sidebar to check for updates. (#1988)
- The desktop app shows a failed automatic update beside its version, with the reason on hover, and warns after three days of failed update checks. (#1989, #2105)
- The Mac app warns when a Farhelm release has been revoked by the maintainer, and does not install a revoked release as an update. This is intended to minimize the impact if a release ever ships with a serious bug. (#2010)

### 🔄 Changed

- New OMP sessions also start in Guarded mode. Farhelm cannot tell when OMP is waiting for approval, so such a session shows as running or idle and sends no waiting alert. Switching agents in the session launcher now warns, with Undo, when the switch makes the permission mode riskier. (#2055)
- Session, host and trash confirmations now let you press Enter to go ahead. The YOLO question and the Restart with dialog still start on Cancel. (#1990)
- The **terminal links** choices in settings explain each option on hover. (#2013)

### 🔧 Fixes worth highlighting

- The helm starts again on a Linux machine with no CA certificates installed. Adding or updating a host still needs them: install the `ca-certificates` package and restart the helm. (#2116)
- Dragging across a link or file path in a terminal no longer opens the link or downloads the file when the program in the terminal handles the mouse. (#2078)
- Web links that wrap across terminal rows no longer show a false mismatch warning on hover. (#2156)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- An agent on one host can no longer finish creating a session in a managed checkout by reusing an approval you gave to another host's session, including after the helm was recovered with a fresh database. An agent request that was being retried while you upgraded asks for approval again. (#2086, #2172)
- Emptying the trash now warns that entries Farhelm could not check can be deleted for good, losing any work in them that was never committed or pushed. Before, the confirmation said they would stay in place. (#2080)
- Removing a remote host now also works, as a best-effort improvement, on Linux hosts whose basic command-line tools come from uutils or BusyBox; BusyBox hosts remain unsupported. A removal that was interrupted part-way can be finished with Retry. (#2096, #2100)
- While one host updates, Settings for your other hosts stays usable. (#2032)
- Stopping a session while its managed checkout was still being cloned, or while its post-clone command ran, now shows it as stopped instead of as an error. (#2117)
- An open notification list no longer closes and marks its entries read when a session's terminal finishes loading in the background. (#2132)
- In the session launcher, picking a repository in the repository field now clears an earlier `gh:` search so Launch becomes available, and arrow keys keep the highlighted repository in view. (#2161, #2164)
- Clearing the checkout folder elsewhere brings the checkout setup back in a session launcher that is already open. (#2162)
- Retrying a launch from a template that resets the agent's permissions, after its reply was lost, no longer asks the YOLO question again or starts a second session. (#2160)
- Closing and reopening Settings while a post-clone command is still saving can no longer let that older save overwrite a newer one. (#2062)
- Settings refuses to save a post-clone command containing a carriage return, instead of silently turning it into a newline. Change such a command with `farhelm helm checkout-config set-post-clone`, or clear it in Settings. (#2053)
- The template editor shows hidden and direction-changing characters in a template's model, folder, repository and commands as visible codes such as `<U+200B>`. Such a field, and an older template's command containing a newline, can no longer be edited in place, which could save something different; remove it with ✕ and add it again. (#2051, #2087)
- Deleting an older template that can no longer be saved under current rules says up front that it is deleted permanently, instead of offering an Undo that always failed. (#2052)
- Downloading a file from a terminal path no longer fetches an old target after the path on screen was partly redrawn, and is refused when the window cuts off the file details. File details show hidden characters and repeated spaces. (#2085, #2092, #2095)
- Downloading a file whose very long name already exists in Downloads no longer fails; the copy's name is shortened and keeps its extension. (#2114)
- The notice that a drag in a terminal copied nothing stays readable when you narrow the window. (#2111)
- In the trash, each host's summary counts the entries Farhelm could not check and marks its size as partial. Deleting permanently acts only on the entries the confirmation showed. (#2118, #2171)
- The prompt to adopt a changed host installation keeps different installation identities visibly distinct. (#2083)
- When a new checkout's folder cannot be used on a host, the error also says how to change a folder set for just that host (`farhelm helm checkout-config`). (#2119)
- After `farhelm helm setup` with `XDG_STATE_HOME` set only for that command, the sign-in command it prints names the right state directory. (#2110)
- When an update you started fails to install, hovering **check failed** says what went wrong. (#2105)
- Pressing Escape to dismiss an input-method candidate while naming a template in **save as template** no longer closes it. This does not yet work in the Mac app or Safari. (#2115)
- Screen readers now hear the folder of a session in a managed checkout. (#2113)
- In the host picker, typing İ repeatedly cycles through matching hosts. (#2107)
- Popup menus' arrow keys step from the item that actually has focus after you move focus with the mouse or a screen reader. (#2176)

## v0.28.2 - 2026-10-13

### 🔧 Fixes worth highlighting

- Creating a session in a managed checkout no longer fails at the clone step with "unable to parse commit" on hosts with Git older than 2.55. The failure was common with the Git built into macOS and rare, but possible, on Linux. The cause is a bug in Git itself, fixed in Git 2.55 ([upstream fix](https://github.com/git/git/commit/3d8e4004c604b206d70240a087816907cce70a08)). Farhelm still uses the Git already on the host and works around the bug by turning off one Git optimization (the commit-graph) for that clone, so you do not need to upgrade Git. (#1968)

## v0.28.1 - 2026-10-13

### 🔧 Fixes worth highlighting

- Clicking a web link in a terminal opens one browser tab instead of two when the program in it, such as Codex, also opens links. Farhelm now keeps that click from reaching the program; if a program needs link clicks, choose **open in Farhelm and also pass the click on** or **pass the click on only** under **terminal links** in settings. (#1962)

## v0.28.0 - 2026-10-13

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#1948, #1950)

### 🚀 Added

- On remote hosts, agents and new terminal tabs now get a `BROWSER` setting, so programs that open web links through it open them in your browser once you approve the link. Agents already running get it at their next launch. Login flows that call back to `localhost` on the remote host still need another way to reach it. (#1950)
- Agents can also ask to open a link with `farhelm agent open-url`. Host settings can allow public links without asking, with a separate permission for links to your own machine or network. (#1948)

### 🔄 Changed

- Adding or updating a host, checking for app updates and sending feedback now trust the certificates your operating system trusts and, on macOS, follow its proxy settings, so they work behind a proxy with its own certificate. On Linux, the helm does not start unless its machine has CA certificates installed (usually the `ca-certificates` package). (#1909)
- In the Mac app, checking for updates shows its progress beside the version number. A failed check stays until you dismiss it, with the reason on hover; automatic checks stay quiet. (#1889)
- App settings keeps its heading and close button in view while you scroll, and groups its settings into sections for hosts, managed checkouts, sounds and, in the Mac app, updates. (#1949)

### 🔧 Fixes worth highlighting

- After the helm is updated, a window you have not reloaded no longer takes terminals away from your other windows; new terminals wait for you to take control. (#1932)
- Codex sessions started through your own `codex` wrapper, or another launcher that keeps running alongside Codex, now have their conversation tracked, so Restart resumes them. Before, Farhelm never learned which conversation such a session was in, and Restart was unavailable. (#1945)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- Retrying Replace or a launch after a lost reply no longer starts a second agent. (#1936, #1908)
- When a paste leaves out an image because it looks like the clipboard's copy of another file, the terminal now says which item it left out and why. (#1936)
- The session launcher's `tl:` search shows a template that failed to load with a **Retry** button, instead of an empty list or a claim that the template was deleted. (#1908)
- Selecting text in a terminal snapshot kept after a failed reconnection copies it again. (#1908)
- After the helm is updated, Restart and Replace at the top of an open session refresh the session list. (#1932)
- Marking a session read or unread always saves your latest choice. (#1932)
- Host menus stay reachable in a narrow sidebar, and ended-session actions in a narrow window. (#1932)
- Repeated failures to refresh sessions now say that what is shown may be out of date. (#1932)
- Host settings waits while an uninstall plan is being prepared, and puts a switch back when a permission change is refused. (#1932)
- Rename shows hidden characters in a title without changing an untouched one. Saving a template whose session name contains hidden characters, including joined emoji, is now refused; existing templates still launch. (#1932)
- Approvals-only templates keep every approval choice without an agent type, and deleting a template waits for its saved version to finish reloading. (#1932)
- While the reload notice is showing, closing a session's notification list turns its bell grey, **Clear** removes the bell, and mark read / mark unread update the row without a reload. (#1907)
- Session status stays current while Farhelm cleans up a terminal tab whose programs have exited. (#1933)
- When reading Pi's conversation fails, Farhelm's reporter inside Pi skips that report quietly instead of passing the error to Pi. The helm also closes its host connections cleanly when it shuts down. (#1934)
- The Mac installer refuses to update the app when a file it replaces has become a folder, instead of reporting success with a broken app. An install without a pinned version refuses an incomplete answer about the latest version, instead of possibly installing an older release. (#1906)
- The web UI and Mac app now include the full license texts for the bundled terminal font and clipboard add-on. (#1906)
- The send feedback window matches the rest of the app, and its buttons stay in view in short windows. (#1946)

## v0.27.0 - 2026-10-11

### 🚀 Added

- Agents can start a session in a fresh GitHub checkout with `farhelm agent create --gh owner/repo`. The approval card shows the repository and the folder the checkout goes in. (#1886)
- Set the command that runs in each fresh GitHub checkout before the agent starts, in Settings. A change applies to checkouts made after it. (#1858)
- The trash shows which hosts are still deleting, so a slow cleanup no longer looks stuck. (#1864)
- Delete a single checkout from the trash with its own delete button. It deletes at once, without asking. (#1888)

### 🔄 Changed

- The session launcher's folder field now offers your recent folders, and your home folder on the host or on this machine, in a dropdown. Typing filters the list. (#1874)
- Dialogs leave space above and below them, even in short windows. Host settings and the trash keep their heading and buttons in view while you scroll. (#1860, #1862, #1863)
- The dialogs for adding, setting up and removing a host, and for uninstalling Farhelm from it, are laid out more clearly, with their answers always in view. Two answers are renamed: **set up, don't ask again** and **remove, don't ask again**. (#1866, #1867)

### 🔧 Fixes worth highlighting

- Text fields across the app, such as template commands, no longer spell check or autocorrect what you type. (#1859)
- Hovering a file path in a terminal no longer flickers while the terminal updates. (#1879)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- When a host confirmation opens, its cancel button no longer shows a tooltip over the other answers. (#1868)
- The **Save** button for where fresh GitHub checkouts go, and its **Retry** button, now explain themselves on hover. (#1859)

## v0.26.1 - 2026-10-10

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#1787, #1769)
- If a Codex session was already running when you update, and you start a new conversation in it with `/clear`, relaunch that session once so that **Restart** can resume the new conversation later. (#1738)

### 🚀 Added

- Click a file path in a terminal to download that file from the session's host. Files up to 100 MB can be downloaded. (#1769, #1771, #1773)
- Sessions working in a fresh GitHub checkout are now marked in the session list. When you delete the last session in such a checkout, the checkout goes to a new trash next to **New**, where you can see how much space it takes and delete it for good. (#1785, #1786, #1787, #1788)
- Choose where fresh GitHub checkouts go, in Settings or right in the session launcher. Farhelm creates the folder if it does not exist yet. (#1828, #1830, #1831)
- Give each remote host its own icon and color, so you can tell its sessions apart at a glance. (#1770, #1775)
- Farhelm can play a sound when a session is waiting for your answer or an agent asks for approval, and optionally when an agent finishes. Each sound can be turned off in Settings. (#1768)
- Save the session launcher's current setup as a template. (#1717)
- Drag the edge of the session list to make it wider or narrower. (#1759)
- In the Mac app, hovering over **New** shows its ⌘N shortcut. (#1714)

### 🔄 Changed

- Agent approval requests now show as a compact card at the top of the window, instead of covering the sidebar and the terminal. (#1760)
- Pressing Enter on a choice in the session launcher or in **Restart with** now launches or restarts right away. If the agent is busy, restarting stops it first. (#1735, #1737)
- When the session launcher cannot launch, it now says why next to **Launch**. (#1729)
- A fresh GitHub checkout of a repository you have checked out on that host before is faster. Farhelm keeps a copy of each repository on the host to make this work. (#1720)
- Farhelm uses less CPU while sessions sit idle. Some updates, such as **Restart** becoming able to resume, can take a couple of seconds to show. (#1761)
- Farhelm picks up which conversation an agent is in sooner. (#1776)
- The warning that Farhelm does not know a session's conversation now says what to check. (#1723)
- Uninstalling Farhelm from a remote host now also stops the tmux it ran that host's sessions in. (#1781)
- Hovering the version number now tells you in plain words which Farhelm you are running and whether an update is waiting. (#1733)
- In the Mac app, when an update is waiting, **what's new** in the red version number's menu now opens the release notes on the Farhelm website instead of GitHub. (#1709)
- The hint shown when dragging in a terminal copied nothing is easier to see and to dismiss. (#1731)
- Settings and host settings use switches, and host settings are laid out more clearly. (#1765, #1826)

### 🔧 Fixes worth highlighting

- Text pasted into a terminal can no longer smuggle in hidden keystrokes. Templates whose commands contain hidden characters still launch, but must be fixed before you can save changes to them. (#1811)
- Claude sessions show as Running while Claude compacts its conversation. (#1774)
- In the Mac app, session rows with a notification bell no longer show garbled characters. (#1724)

### 🩹 Misc fixes

*Fixes that would normally be summed up as a single "various bug fixes" line. In the interest of transparency, the complete list is included.*

- Starting a session in a fresh GitHub checkout can no longer change a different repository on the host, which could happen with some shell setups. (#1798)
- Opening or replacing a session no longer occasionally closes it again right away. (#1832)
- Template search puts an exact name first, and selecting text inside a link in the terminal no longer opens the link. (#1832)
- Closing the page while feedback is sending no longer cancels it, and closing it during a host update no longer leaves the update half done. (#1813)
- With a custom state folder, the sign-in command Farhelm suggests after setup now points at the right helm. (#1813)
- A Codex message you have typed but not sent no longer makes the sidebar say the session needs an answer. (#1813)
- Clicking in a terminal no longer copies an old selection again, and arrow keys in the session menu no longer skip around. (#1812)
- The warning that Farhelm does not know a session's conversation now still works after Farhelm restarts, and no longer comes too early after you answer an agent's own question, such as Codex asking whether to trust a folder. (#1722, #1725)
- OMP sessions started with a custom command no longer risk offering to resume the wrong conversation. (#1779)
- Adding or updating a remote host no longer hangs forever when the upload stalls on some ssh setups. (#1728)
- Setup refuses to install Farhelm in a folder whose path contains `$`, instead of setting up a service that cannot start. The advice for clearing a stuck install lock now works with unusual folder names. (#1817)
- On Linux, setup and uninstall no longer misjudge which Farhelm a hand-edited service belongs to. On a Mac, agents with very large environments no longer keep **Restart** from resuming. (#1796)
- Text from a host can no longer use hidden characters to disguise itself in a session's status or folder. (#1797)
- Session names in approval cards no longer wrap needlessly. (#1824)
- The save-as-template checkboxes line up with their labels. (#1825)
- Checkout notes in the session launcher now match its other help text. (#1827)
- On the Farhelm website, headings are readable in light mode. (#1809)

## v0.25.0 - 2026-10-07

### 🚀 Added

- Press Cmd+K on a Mac, or Ctrl+Shift+K elsewhere, to find a session on any host by typing part of its name and jump to it, even while a terminal has focus. Sessions whose name matches come before ones that match by host or folder, and recently active sessions come first. Escape takes you back to where you were. Type a name for a new session, or `tl:` and part of a template's name, to open the session launcher already filled in; check it and press **Launch** to start it. (#1691, #1692, #1699)
- In the Mac desktop app, Cmd+N opens the session launcher, the same as **New**, even while a terminal has focus. It does nothing while a dialog is open or **New** is unavailable. In the web UI, Cmd+N still opens a new browser window. (#1675)
- **Send feedback** can remember how to reach you, so you do not have to type it again next time. The contact is kept by your helm, so the desktop app and the web UI share it. **Re-use for future feedback** starts checked; unchecking it, or emptying the field, forgets the contact once the feedback is sent. A send that fails changes nothing. (#1689)
- A fresh install now ends by inviting you to send private feedback from the app's **?** menu, or to open a public GitHub issue. Updates end with the same message as before. (#1674)

### 🔄 Changed

- **Clone** on a session that works in a GitHub checkout now makes a fresh checkout of the same repository for the copy, instead of sharing the original's folder. The new checkout is named after the original with `-clone` added, then `-clone-2`, `-clone-3` and so on if that name is taken. Choose **use existing folder** to share the original's folder and name as before. **Replace with**, **Replace**, and `farhelm agent clone` still use the existing folder. (#1684)
- A session's warning that its conversation has gone missing, or that its agent never said which conversation it is in, now stays in the bell's list marked resolved once **Restart** can resume the conversation again, and no longer turns the bell red. If the same problem comes back before the agent is relaunched, the warning shows as new and unread again, even if you had cleared it. (#1690)
- The **Templates** dialog now shows your templates in a list beside the one you are editing. Its settings are labeled fields you can add or remove, the approval choices offered follow the agent type, changes are saved only when you press save, and closing with unsaved changes asks what to do. Templates can be duplicated, and after deleting one you can undo it for about ten seconds while the dialog stays open. (#1687)
- When an agent creates a template that says how a session launches (an agent type, whether a command runs without approval prompts, or a resume command), applying that template now switches the session launcher to the matching tab. Templates you already have behave as before. (#1678)

### 🔧 Fixed

- Terminal tabs opened beside a session that works in your home folder now start in `~` rather than `~/` in shells that show the path they started in. Existing sessions whose folder was stored with a trailing slash are fixed too. (#1673)

## v0.24.0 - 2026-10-05

### 🚀 Added

- Hosts whose SSH server allows only one session per connection and asks for an interactive approval (a second factor, say) on every new login can now be added and updated while Farhelm is connected to them, on a best-effort basis. Adding or updating a host now goes over an SSH connection of its own, separate from the one Farhelm keeps open to the host, so the two no longer compete for that single session. Farhelm cannot answer an approval prompt itself, so on such a host you start both connections by hand before Farhelm needs them. If you already start Farhelm's connection by hand for such a host, updating it now needs the second connection as well, even for an update the app requires after you upgrade it, which used to work with the one connection. On an ordinary host this means one more SSH login when a host is added or updated; if your key asks for a touch or a confirmation on every login, expect one more prompt. (#1664)

### 🔧 Fixed

- Cancelling the "Confirm YOLO launch" question now always cancels it, in the session launcher, in **restart with**, and when you replace a session from the session list. Clicking **cancel** and then, in quick succession, **start YOLO session anyway** or **start, and don't ask again on this host** could still start the agent with no approval prompts: a replaced session was deleted, a restarted agent was stopped first if it was working, and the second answer could stop the host from asking before YOLO launches. In **restart with**, an answer now applies only to the settings the question asked about: if you change the settings after the question appears, restart again to be asked about the new ones. While Farhelm records "don't ask again" for the host, the question goes away, and it comes back with the reason if that fails. (#1658, #1659, #1660)
- Cancelling the setup question when adding a host now always cancels it. Clicking **cancel** (or pressing Escape) and then, in quick succession, **yes** or **yes, and don't ask in the future** could still set up Farhelm on the remote machine. On a host already in the list, cancelling its setup question and then quickly answering **yes, and don't ask in the future** set nothing up but still turned the question off for every host you add later. (#1663)
- Saving a new template, or renaming one, while the Templates panel's list was still loading or had failed to load could silently replace an existing template with the same name. The panel now refuses such a save until the list has loaded, says why, and offers **retry** when loading the list failed. Saving changes to the template you opened under its own name works as before. (#1652)
- Closing the **send feedback** dialog right after pressing **send**, with **cancel** or Escape before the dialog had switched to "sending…", could close it while the message was still on its way, losing your text without saying whether it arrived. The dialog now stays open until the send succeeds or fails, and a failed send keeps your text. (#1662)
- On a Mac, the installer now refuses to update Farhelm.app in place when the app, or one of the folders inside it that the update writes into, is a symbolic link or not a folder at all, and changes nothing. Before, an update followed such a link and could write the new program or icon into whatever folder it pointed to. Replace the link with a real folder, or move the app aside, and run the installer again. (#1656)
- A session created from a template that names its host could, in a narrow window, start on a different machine than the one the template was made for: when that host entry had just been pointed at another machine and the new installation adopted while the request was being handled. Such a request is now refused, saying the host now reaches a different installation, and nothing is started. A request that names its host with `--host` is unaffected. (#1653)
- Uninstalling a remote host now refuses when the machine answering at its address reports an identity while Farhelm has none recorded for that host, the same way it already refused a machine reporting a different identity or none at all. Uninstall removes files, so it only goes ahead when it can tell it reached the machine whose sessions it just checked. (#1655)
- When letting a remote host's supervisor keep running after you log out (linger) fails while adding or updating the host, the host's error output is now written to the helm's log with terminal control characters escaped, so a remote host can no longer put sequences into that log that redraw your terminal or change your clipboard when you read it. (#1654)

## v0.23.0 - 2026-10-05

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#1608, #1609, #1617)
- After upgrading, you cannot go back to an earlier release. The helm and each host's supervisor update their databases when they first start, and an older Farhelm then refuses to start, saying its database has a newer schema version than it understands. If you may want to go back, copy Farhelm's data folder (usually `~/.local/state/farhelm`) before upgrading, while Farhelm is not running, on this machine and on each remote host, and restore it together with the older version; anything that changed after the copy is lost. (#1606, #1620, #1621, #1627)
- Farhelm is now installed from get.farhelm.io instead of GitHub. Install this release, and any later one by hand, with `curl -fsSL https://get.farhelm.io/install.sh | sh`. Releases from before this one are not published there, so `FARHELM_VERSION` can no longer install them. The helm now also downloads the files it puts on a remote host from get.farhelm.io, so the machine the helm runs on must be able to reach get.farhelm.io when you add or update a host; those files are still checked against the release's signature before they are used. (#1628, #1629, #1633)
- Farhelm now asks you before an agent's `farhelm` command changes anything. When an agent (or anything else running in a session) runs `farhelm spawn` or `farhelm agent create`, `clone`, `rename`, `stop` or `restart`, a card appears in the corner of the Farhelm window showing what it would do, with **allow**, **always allow from** the agent's host, and **deny**. The agent waits up to nine minutes for your answer; with no Farhelm window open, the command is refused at once. Listings never ask. To stop being asked for a host, turn on **run farhelm commands from this host without asking** in that host's settings, or answer a card with **always allow**. Agents can no longer start YOLO sessions, or sessions that run a command line, on a host that asks before YOLO launches; turn on **start YOLO sessions here without asking** for a host to allow that. The `--confirm-yolo` flag is gone, and `farhelm spawn --inherit-agent` now needs the session to be open in Farhelm, like every other spawn. (#1606, #1607, #1608)
- Retrying `farhelm agent create`, or `farhelm spawn` with launch flags, with the same idempotency key, host, templates and flags now returns the session the first attempt started however long ago that was. Before, this held only for 30 days when a template the create names had been edited in between, and a later retry was refused as a reused key. Retrying `farhelm agent clone` the same way now also returns the first copy when the session it copied has changed since. `farhelm agent create` now needs `--host` whenever it is given an idempotency key, because the key is kept on the host the first attempt reached and a host taken from a template could change between attempts. Refusals about an idempotency key no longer quote the key back. A retry whose first attempt was cut short before its session started is refused, rather than started, if a template change means it would now start something different from what you approved. (#1617, #1627)

### 🚀 Added

- The Mac app now keeps itself up to date. Shortly after it starts, and about once a day after that, it checks get.farhelm.io for a new stable release and, when there is one, installs it in the background with the same install script you would run by hand. Before installing, it checks that the release is signed with one of the keys built into the app and that the install script matches it, and runs nothing otherwise. When a newer version is installed, the version number at the top of the sidebar turns red with an up-arrow, and its hover says which version is waiting. Select it and choose **restart to update** to restart Farhelm on the new version, or **what's new** to see the releases on GitHub. Your sessions keep running through the restart, and quitting and reopening Farhelm also finishes the update. To check right away, choose **check for updates** in the `?` menu, or **update** in the menu of the local (this machine) host. To stop the automatic checks, untick **install updates automatically** in the settings dialog. If a release cannot be verified, the version number shows a warning that this Farhelm can no longer verify its updates, with the command to reinstall it. Updating to this release itself still means running the install command. (#1600, #1604, #1631)
- A session's row in the session list now shows a bell, just left of its age, when Farhelm notices something about that session you can act on. For now these are problems with following the agent's conversation that would keep **restart** from picking it up again: an agent that has been working for a while without telling Farhelm which conversation it is in, a launch Farhelm could not set up to follow, or a saved conversation Farhelm stopped offering to resume. Until now these were only written to a log. Each notification says what happened and what to do about it, such as starting the session over with **replace with**, or, when nothing can be done, what you lose. The bell is red and filled while something is new; clicking it lists the session's last 10 notifications, closing the list marks them read, and **clear all** removes them. Read and cleared notifications are the same in every window connected to the same helm. (#1620, #1621, #1622)
- Agents can now create, change and delete launch templates with `farhelm agent template create`, `edit` and `delete`, using the same flags as `farhelm agent create`. Unless you have told Farhelm not to ask for the agent's host, each write waits for your approval on a card that shows the whole template, including any command line it carries. An edit only sets the fields it is given, so a command line the agent cannot see is never dropped by accident. (#1609)

### 🔄 Changed

- When Restart is greyed out because Farhelm has not captured the session's conversation yet, its hover text now says, for that agent, when Restart normally becomes available: for Codex, once you submit your first prompt; for Pi and OMP, after the agent's first reply; for Claude, a few seconds after it starts. Once the session has ended it says the conversation was never captured instead. Either way it asks you to send feedback if that is not what happened. The refusal an agent gets from `farhelm agent restart` says the same. (#1618)

### 🔧 Fixed

- Uninstalling Farhelm from a remote host in the hosts list no longer reports success when the host's `~/.local/lib/farhelm` is a symbolic link to a directory elsewhere. Before, uninstall deleted only the link, said it had finished and dropped the host from the list, while the Farhelm program it pointed to stayed on the host. Uninstall now refuses such a host before changing anything, names where the link points, and keeps the host listed. Removing the host from the list without uninstalling still works for it, as for any host. (#1614)

## v0.22.0 - 2026-10-04

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#1441, #1509, #1559, #1560, #1563, #1576)
- After upgrading, you cannot go back to an earlier release. The helm and each host's supervisor update their databases when they first start, and an older Farhelm then refuses to start, saying its database has a newer schema version than it understands. If you may want to go back, copy Farhelm's data folder (usually `~/.local/state/farhelm`) before upgrading, while Farhelm is not running, on this machine and on each remote host, and restore it together with the older version; anything that changed after the copy is lost. (#1496, #1502, #1509, #1542, #1559, #1560, #1563, #1572, #1576)
- Agent profiles are gone. The Profiles button beside New, the profile picker in the session launcher, and the built-in profiles are removed, and the profiles you saved are deleted when you upgrade, with no conversion. If you made profiles of your own, write down their command lines and other settings from the Profiles button before upgrading: afterwards you can recreate them as launch templates (see Added), but templates only exist once you have upgraded, and the profiles cannot be read any more. Sessions you created from a profile keep running; their row no longer shows the profile's name, and they are treated like the other sessions from before this release that the next entry describes. (#1560)
- Every session now starts as one of two kinds of launch, shown as the session launcher's agent and command tabs. An agent launch is an agent you pick, such as Claude or Codex, with its choices, and Farhelm builds its command and its resume command as before. A command launch runs a command line you type, and Farhelm no longer reads the command to decide anything: you say whether it runs without approval prompts (YOLO), which the launcher asks for every new command, and you can say which agent it runs and give the command that resumes its conversation. A command that names its agent must contain `{farhelm_args}` as a separate argument where Farhelm adds its own options, and its resume command needs `{conversation}` and `{farhelm_args}`. A command launch that names no agent gets no conversation tracking, and one without a resume command cannot be restarted. Farhelm no longer guesses from a typed command which agent it runs, whether it is YOLO, or how to resume it. Sessions created before this release keep running. One started by picking an agent in the launcher becomes an agent launch and behaves exactly as before. Any other one, from a typed command or a profile, keeps its old command: Restart still works when it can resume, but Replace, Restart with, `farhelm agent clone` and `farhelm spawn --inherit-agent` refuse it and say what to use instead, Clone and Replace with open the launcher with its command filled in for you to finish, and its permission mark is a question mark, because whether it runs YOLO was never recorded. (#1563, #1571)
- Restart now always continues the session's own conversation. When Farhelm cannot do that, because no conversation was captured for the session or Farhelm cannot follow conversations for that agent at all, Restart and Restart with are greyed out, and hovering over them says why; use Replace to start the session over. Before, Restart then started a fresh conversation or ran a profile's fallback command, and the conversation was lost. Sessions running Cursor, Muse or OpenCode, and command launches without a resume command, can no longer be restarted, and an interrupted session that cannot be resumed offers only Replace. (#1559)
- The commands agents in your sessions use to start and manage sessions changed, so update any scripts or instructions of your own that use them; an agent in a session that is already running gets a refusal that names the replacement. `farhelm agent create` now takes the session launcher's choices as flags: `--agent` with `--model`, `--effort`, `--permissions` and `--trust` for an agent launch, or `--command` with `--yolo` or `--no-yolo` (one of the two is required), and optionally `--agent` and `--resume-command`, for a command launch. `--template <name>` applies one of your launch templates and can be repeated: the templates apply first, in order, the other flags then change the result, and a template can supply the host, folder and title. Nothing is filled in from what you last chose in the launcher, and a launch that is missing something it needs is refused, naming the flag. `--profile`, `--profile-id` and `--invocation` are refused, and so is `farhelm agent profiles`; `farhelm agent templates` lists your templates instead. `farhelm spawn` takes either `--inherit-agent`, as before, or the same launch flags, which need the session to be open in Farhelm; its `--agent` now names an agent type rather than a profile, and a template that sets a host is refused there. A template that sets a fresh GitHub checkout is refused on the command line unless `--cwd` names an existing folder. `farhelm agent restart` no longer takes `--mode`. `farhelm agent sessions` says whether each session can be restarted (`resume`, or why not: `not-captured`, `no-reporting` or `no-resume-command`), and the `--json` schema version of the `farhelm agent` listings is now 6. Retrying a create or spawn with an idempotency key from before the upgrade is refused rather than repeated. (#1559, #1560, #1563, #1576)
- Farhelm now starts Cursor as `cursor-agent` instead of `agent`, so `cursor-agent` must be on the `PATH` of every host that runs Cursor sessions. Cursor installs itself under both names, but other tools install a command called `agent` too. (#1388)
- The install script now runs only on Apple silicon Macs, where it installs the desktop app and the `farhelm` command. It refuses Linux for now: Linux machines are still supported for running a helm and as remote hosts, which the helm sets up over ssh, but an existing Linux installation can no longer be updated with the install script. The install locations are now always `~/Applications/Farhelm.app` and `~/.local/bin`, and `FARHELM_INSTALL_DIR` and `FARHELM_NO_APP_BUNDLE` no longer have any effect. `FARHELM_VERSION` still picks a version, but the install script refuses any release older than this one. (#1524, #1557)
- On a Mac, Farhelm is now installed as a single app, `~/Applications/Farhelm.app`, and can be updated while it is open. Quit Farhelm before you install this release, because this first update converts the installation; after that, running the install script while Farhelm is open is fine, and quitting and reopening it finishes the update, for sessions started before the update too. Before, the install script replaced the program a running Farhelm keeps starting, so until you restarted Farhelm, new sessions could fail to start, agents lost track of their conversations, and `farhelm spawn` failed. `farhelm-desktop` is no longer installed in `~/.local/bin`, and `~/.local/bin/farhelm` is now a link into the app for using `farhelm` from a terminal, so open Farhelm from Spotlight, Launchpad or `~/Applications`. (#1557)
- The desktop app no longer shows its interface to a browser or accepts browser sign-ins with the token `farhelm helm token show` prints. To use Farhelm from a browser, quit the app and run `farhelm helm run` yourself on the same data folder. The app now picks its own private port each time it starts, and the `FARHELM_DESKTOP_PORT` and `FARHELM_DESKTOP_UI_DIST` overrides are removed. (#1516)

### 🚀 Added

- Launch templates are named sets of session launcher choices, which you create, edit and delete in the templates panel beside the new button. A template can set any launcher choice: the agent and its model, effort, permissions and workspace trust, a command with its YOLO answer and resume command, the host, the folder or a fresh GitHub checkout, and the session's name. It holds only the choices you put in it. In the launcher, type `tl:` and a template's name in the search box to apply it; you can apply several in turn, and where two set the same choice, the later one wins. A template that does not fit the launcher as it is, such as one that sets a model while you are on the command tab, or a host in Replace with, is refused with the choice named, and nothing from it is applied. Restart with does not offer templates. Agents in your sessions can apply templates with `farhelm agent create --template`, but cannot create or change them. Sessions do not record which templates made them, so editing or deleting a template never changes a session. Every host your helm manages can read every template, command lines included, so keep secrets out of them. (#1572, #1576)
- Restart with now works for a command launch that names its agent and has a resume command. It lets you change the command, the resume command, and whether it runs without approval prompts, while the agent, host and folder stay as they are. Restart runs the resume command, so a changed command only takes effect the next time the session is cloned or replaced. (#1571)
- You can now remove Farhelm from a remote host: choose **uninstall** in the host's `⋯` menu in the host list. Farhelm first shows what it will remove from the host (its service and program files) and the folder where the host's Farhelm data stays, and does nothing until you confirm. It never stops a session for you: it refuses, naming them, while any session on the host has not ended or still has a terminal tab open, and the host has to be connected. Once it is done, the host leaves the list, and a line above the list says where its data remains; delete that folder on the host yourself if you want it gone. If uninstall fails partway, choosing **uninstall** again finishes the job. (#1565, #1568)
- A remote host running an older Farhelm than the helm now shows an update button beside its name: amber when updating is optional, red when the host cannot connect until it is updated. Hovering over it shows both versions, and clicking it updates the host at once, without another confirmation, with the progress shown in its place. Update is still in the host's menu too. On your own machine's row, **local (this machine)**, update is now greyed out and says to run the install script again; choosing it used to show a refusal under the row that could not be dismissed. (#1518, #1558)
- Partially landed (not yet working): A new **?** button at the top of the sidebar, to the right of the settings gear, opens a menu with **send feedback** and **documentation**. Send feedback lets you tell Farhelm's maintainer something privately, without an account: you type a message and, if you want an answer, how to reach you, and the dialog shows the only other things sent with it, which are the Farhelm version, whether you use the desktop app or the web UI, and your operating system. Nothing is sent until you select **send**, and if sending fails, your text stays in the dialog. Sending does not work yet in this release: every send fails. Your helm sends the feedback to a service the project runs, which sees the IP address of the machine the helm runs on. Documentation opens Farhelm's documentation in your browser. (#1569, #1570, #1598)
- You can now make the text in terminals larger or smaller: press Cmd+Shift with + or − on macOS (Ctrl+Shift on Linux), or use the A− and A+ buttons at the right end of a session's terminal tabs. Every open terminal changes together, and the programs running in them see the new size. Each browser and desktop app remembers its own size. On Linux the shortcut takes over Ctrl+Shift+− inside the terminal, which some shells and editors use as undo. (#1501)
- When dragging over text copies nothing because the program in the terminal handles the mouse itself, as Codex does, or vim with mouse support on, the terminal now says why, once per page: use the program's own copy command, or hold Option (Shift outside macOS) while dragging to select and copy in Farhelm instead. In a Codex session it also says how to copy what you highlighted in Codex's prompt box: press Ctrl+C while the text is still highlighted, since without a highlight Ctrl+C clears your draft. (#1499)
- Every button and every icon that means something now explains itself when you rest the pointer on it or reach it with the keyboard, including the host marks, the buttons that open the session and host menus, the replace, clone and delete buttons at the top of an open session, terminal tabs, and the controls in the session launcher and the host list. Hover text also appears sooner, after about a third of a second instead of the second or more the browser took, in a small box just above what you point at that matches the app's theme, and it shows at once as you move from one control to the next. (#1589, #1590)

### 🔄 Changed

- The session launcher now shows its two kinds of launch as two tabs, agent and command, in place of the "other / command" button among the agents, and typing "command" in the search box no longer offers it. Each tab keeps what you entered on it when you switch to the other, and only the selected tab's launch starts. On the command tab, picking an agent, a model or a recent setup in the search box switches to the agent tab, while picking a folder, a host or a name keeps the command tab. The arrow keys move between the tabs. (#1571)
- OpenCode, OMP and Goose sessions started from the agent tab now run in YOLO mode unless you choose otherwise, as Pi already did. Farhelm passes the setting to the agent explicitly, overriding a configuration of the agent's own that asks for approval, and OpenCode also stops asking about paths outside the project. Choose an approval mode in OMP or Goose to keep their approval prompts; the launcher offers OpenCode no mode other than YOLO. On a host that asks before YOLO launches, which every host does until you tell it not to, these launches now ask you to confirm. Switching from one of these agents to another in the launcher no longer carries YOLO over to it. (#1519)
- Every session row now shows a permission mark: a slashed amber shield for a YOLO session, a green shield for one that asks for approval, and an amber question mark for a session from before this release whose permissions were never recorded. Hovering over the mark explains it, and for a command launch it says that the YOLO answer was given at launch and not checked by Farhelm. The shields replace the open and closed padlocks, which were easy to confuse. (#1520)
- Adding and removing a host now happen in dialogs. Adding a remote host keeps the check of the host, any error, and the setup question in one dialog; when setup is needed, it lists the files and service Farhelm will change on the host, and once you confirm, the dialog closes and the new host's row shows the setup's progress. Removing a host first explains what Farhelm forgets and what keeps running on the host. Each question offers an answer that stops it being asked again on this helm, "yes, and don't ask in the future" and "remove, and don't ask again". To be asked again, untick **set up new hosts without asking** or **remove hosts without asking** in the new settings behind the gear beside the version number at the top of the sidebar; other open windows pick up a change there when they reload. (#1496, #1502, #1521)
- A host's `⋯` menu in the host list now looks and works like a session's menu: it opens to the side, groups its commands, and shows an icon and a short description for each. Its button appears when you hover over the host's row or reach it with the keyboard. (#1472)
- A host entry that reaches the same machine as another entry now says which entry already holds it, by name, and asks you to remove that entry or change this one's destination, then press Retry. This also covers entries that used to offer an "adopt" choice that could never succeed, such as one you pointed at another entry's machine, or the old entry of a reinstalled host you added again. Such an entry no longer checks again on its own every 45 seconds; it waits for Retry, an edit of the entry, or a restart of the helm. (#1378)
- The install script's messages are shorter and easier to scan. It ends with brief instructions for opening and updating Farhelm, the uninstall command with its full path, and, when tmux is missing or too old, how to get it with Homebrew. Run in a terminal, it shows labeled download progress, color, and a clickable Homebrew link; when its output goes to a file or another program, it stays plain. (#1526)

### 🔧 Fixed

- Restart now resumes the conversation an agent is actually in more reliably. When an agent tells Farhelm which conversation it is in, at startup or after `/clear` or `/new`, that report is no longer lost when the host's Farhelm is busy, restarting, or not running at all. On a Mac that means while the Farhelm app is closed: sessions keep running, and a conversation an agent switches to meanwhile is picked up when you reopen the app. Agents also no longer pause for a few seconds at startup or between turns while Farhelm is not running, and a report now takes up to about two seconds to apply. For Claude, Farhelm no longer guesses the conversation from files on the host, which could resume the wrong one: a Claude session whose report never arrives, for example because its Farhelm hook is turned off, cannot be restarted, while conversations recorded before the upgrade stay resumable. If you set up Grok's Farhelm hooks with the 3-second timeout the documentation used to show, raise each timeout to 60 seconds, as the Grok page now says. While the host's Farhelm is not running, an agent's `farhelm spawn` and `farhelm agent` commands still fail. (#1504, #1535, #1540, #1594)
- Typing into sessions no longer freezes on a host where many sessions are being stopped, restarted or deleted at once. Each of those can take several seconds while a session's programs are given time to exit, and once eight were in progress on one host, a session-list refresh, or one more stop, restart, rename, tab, folder-browsing or repository-search request, made every keystroke to every session there wait; a long enough wait dropped the app's connection to the host. The session list now keeps refreshing, and those other requests are turned away at once with "this host is busy with other session operations; try again in a moment" before they change anything, so trying again is safe. (#1483, #1486, #1490, #1493)
- Delete, Replace and Restart confirmations now authorize only what they said. If the session was restarted after the prompt appeared, by the command line, an agent or another window, a delete or Replace whose prompt said nothing was running, or warned only about open terminal tabs, is now refused, nothing is deleted, and the next attempt asks again; a restart whose prompt had come to say there was nothing to stop no longer stops an agent that started working again. Before, confirming acted on whatever was running at the click, including when a Replace stopped for the YOLO confirmation in between. Replace with now also shows Replace's warning about the running agent or open tabs it is about to stop, kept current while the launcher is open; if the source session was restarted after that, the new session is still created, the source is kept, and the launcher says both exist. (#1394, #1396, #1441, #1443)
- A YOLO launch that reached the helm just as its host was being removed could start without the confirmation the host asks for. It is now refused with the same "no such host" error as any launch to an unknown host. (#1390)
- Adopting a host's new identity, after a reinstall, a recycled address, or pointing the entry at another machine, now turns its "start YOLO sessions here without asking" setting off again, and the adopt question says so. Before, the setting carried over to whatever install the entry now reached, so YOLO launches there started without confirmation. (#1391)
- Creating, replacing, restarting, renaming or deleting a session, and marking it read or unread, now finish once started even if the window that asked is reloaded or closed partway; that window only misses the answer. Before, a slow Replace could create the new session and never delete the original, usually with no error shown. A session action an agent starts through Farhelm (creating, cloning, renaming, stopping or restarting a session) likewise finishes when the helm's connection to the agent's host drops or is replaced meanwhile; the agent then gets an "outcome unknown" answer and should check the session list before trying again. (#1404, #1419)
- In the desktop app, the window no longer has to sign in again while the app runs, so `farhelm helm token rotate` now only signs out browsers. Before, the window signed in again after a rotation, which could throw away the action that ran into it, such as a delete, stop, restart, rename or new session, without saying whether it happened, or leave the terminals and the session list unable to connect. If the window ever fails to sign in, the error now has a Retry button instead of needing the app to be quit and reopened. The app also no longer keeps credentials in its state file. (#1357, #1358, #1487)
- The desktop app no longer waits 30 seconds and then fails with "managed local supervisor did not connect" when the supervisor already running in its data folder cannot be used. If that supervisor runs an incompatible Farhelm version, typically one you started yourself before upgrading, the app stops at once, names both versions, and tells you to stop that supervisor and start Farhelm again. If it reports a different identity from the one the app recorded, or none, the app also stops at once and names the likely cause: `supervisor.db` and `helm.db` in the data folder no longer belong together, because one was restored from a backup or replaced without the other, or `supervisor.db` was deleted. It then says to quit Farhelm, make sure no supervisor is still running for that folder, and restore both files from the same backup. (#1410, #1420)
- Reopening the Farhelm app right after quitting it no longer fails to start: it now waits up to about 20 seconds for the Farhelm you just quit to finish closing its sessions' terminal connections. (#1543)
- On a Mac, the desktop app no longer keeps the system busy and drains the battery while sessions are running. The green dot beside a running session pulsed smoothly, which made macOS redraw the whole window at the display's full refresh rate the entire time, even with the window hidden. The dot and the other pulsing and spinning indicators now change in a few small steps per second, and all of them stand still whenever the Farhelm window is not the one you are using. Reduce Motion still turns them off entirely. (#1481)
- In the desktop app, a system clipboard that is slow or stops answering no longer lets copies, or clipboard updates from a program in a terminal, pile up inside Farhelm. A newer copy replaces one that is still waiting, at most a few wait at once, and further copies are dropped until the clipboard recovers, since copying is best effort, so the rest of the app keeps working. (#1400, #1473)
- Farhelm's ssh connections to your hosts no longer forward your ssh agent, X11 display or ports, even when your ssh config turns forwarding on, for example with `ForwardAgent yes` under `Host *`. The connection to a host stays open as long as the helm runs, so such a setting used to give anything running on that host use of your ssh keys the whole time. A host whose ssh config sets `RemoteCommand`, or `LocalCommand` with `PermitLocalCommand yes`, can now be added, set up and connected to. Your ssh config still decides how a host is reached and how you sign in. Farhelm now needs OpenSSH 7.6 or later on the machine the helm runs on. Right after upgrading, if the new version starts within a minute of the old one stopping, ssh can reuse the old version's connection, and port forwards your config set up on it stay until it closes; stopping Farhelm for over a minute closes it. (#1447)
- A supervisor you started yourself with `farhelm supervisor run` now shuts down cleanly when its terminal closes or its ssh connection drops, and so does the desktop app's own supervisor when the terminal the app was started from closes. Before, the hangup killed it on the spot, which can make tmux abort and take every session on that host with it. A supervisor started under `nohup` still ignores the hangup and keeps running. (#1392)
- A Claude Code or Codex session asking you a question now shows as waiting while the question's last answer is highlighted, such as Claude's "Chat about this" or "Back" in Codex's folder-trust question. Before, it showed as idle until the highlight moved up. (#1362, #1364)
- Farhelm now recognizes the "Working (… esc to interrupt)" line Codex shows while it is busy. Before, the check for it never matched what Codex actually draws, so a busy Codex session could show as idle where Codex's terminal title is not available. (#1363)
- A Claude Code session that is waiting for its background tasks now shows as working instead of idle. (#1478)
- Deleting a session whose terminal was open and had shown a lot of output no longer occasionally leaves a stuck background tmux client on that host, retrying every five seconds until Farhelm on that host was restarted. (#1379)
- Folders and paths whose names are not valid UTF-8 are now refused up front with a message saying why. A session whose folder's real location has such a name, for example behind a symbolic link, is refused when you create or restart it; before, it was created, but every later restart reported success while starting the agent in your home folder. A host's Farhelm whose program or state folder sits at such a path now refuses to start, naming the path, instead of starting and then failing every new session and restart with a confusing error. (#1371, #1372)
- A browser tab or app window that disappeared without closing its connection, for example on a laptop that went to sleep or lost its network, now gives up its connection to the helm's live updates within about a minute, even while sessions change often. Before, frequent changes kept postponing that check, and the connection was held until the network itself timed out, which can take many minutes. (#1375)
- Pi sessions on a host that had run Pi with Farhelm v0.12.0 or earlier can be resumed after a restart again, and the agent is told about `farhelm agent` again. Since v0.13.0, Farhelm had quietly started Pi on those hosts without the piece that reports which conversation it is in. (#1367)
- In the browser, the host list no longer leaves the page stuck when you are asked for the sign-in token again while one of its actions on a host is still running. Before, after signing in again, every action in the app refused to start without saying why until you reloaded the page. (#1360)
- Marking a session read or unread can no longer crash the window when the session list goes away before the helm has answered, for example when the browser asks for the sign-in token again at that moment. The choice is still sent; once you are signed in again, the list shows whether it was saved. (#1359)
- If an open session went away while one of its restart controls was in use (the confirmation, the Restart with dialog, or a restart still in progress), for example because another window deleted it, the whole window could stay locked until the page was reloaded: no other session would open, and every action button stayed disabled. The same happened when an interrupted session's Replace confirmation was open and another window restarted that session. The window now stays usable in all of these cases. (#1401)
- A session's menu in the sidebar no longer ends up floating beside the wrong row when a session listed above it ends, comes back, goes stale, or shows or clears an error while the menu is open. The buttons acted on the right session, but the menu looked like it belonged to its neighbour. The menu now closes in that case, as it already did when the list scrolled or reordered. (#1402)
- Dropping or pasting a file into a terminal no longer fails silently when the terminal reconnects or the session restarts during the upload. The terminal now says the upload was interrupted and names the file: if the file was still being checked, nothing was uploaded; if it was already on its way, it may have reached the host, but its path was not inserted. A failure or "path not inserted" message already on screen also stays there through a reconnect instead of disappearing. (#1403)
- Restarting a session no longer occasionally closes it, leaving the main area empty or switching to another session, when the session list refreshes during the restart. A restarting session now stays in the list, showing the state it had before the restart until the new run reports its own. (#1405)
- The session launcher, including Clone, Replace with and recent setups, no longer refuses a choice that names an effort while the list of available models is still loading or failed to load. It used to call the choice "no longer supported" and disable Launch, and after a failed load the only way out was to close the launcher and lose what you had entered; a failed load now says so and offers a retry. Restart with no longer refuses while the list loads either, and the effort row in both now always shows the effort that will launch, selected, instead of an unselected "default". (#1406, #1421)
- When a host's earlier install had failed and a retry of it had just been confirmed, adding the same host again from another window could, in a race lasting a few milliseconds, start a second install or update at the same time, with the two overwriting each other's progress in the host list. The second one is now refused while the first runs. (#1407)
- Changing a host's destination at the exact moment the helm finished refreshing that host's session list, or finished connecting to it, could briefly put the connection to the old destination back into use, so an action sent in that instant could reach the machine you had just stopped pointing at. The old connection now stays withdrawn. (#1408)
- Closing or reloading the page while Farhelm is checking a host you are adding no longer goes wrong. A host that already ran Farhelm could be saved but never connected, missing from the host list until the helm restarted or another host was edited, and a helper process from the check, such as a `ProxyCommand` from your ssh config, could be left running on this machine. The check now always finishes and cleans up after itself, so a host it finds already running Farhelm is added even when the page that asked has gone. (#1409, #1460)
- A terminal that was taken over by another window, or detached for not keeping up with its output, while it was reconnecting could come back as a blank pane, with no Detached notice and no take-control action, after its host stopped answering and then returned; leaving the session and opening it again was the only way out. It now comes back normally, and such terminals no longer keep using memory after they leave the view. (#1411)
- A new session in a fresh GitHub checkout could fail for good when its create was retried after a reboot or remount on setups such as btrfs subvolumes (Fedora's default `/home`), NFS or overlayfs. The retry refused the untouched checkout folder Farhelm had made as "replaced" and left it behind. The retry now recognizes the folder and continues. (#1412)
- A terminal tab no longer takes a session away from the window or device you are using. A tab that started attaching in another window right after you took control in this one, or a tab you opened on another device while a window here was reconnecting after sleep or a network drop, used to silently take the session back and detach the window you were actually using. That other window now shows the tab as "Detached" with take control, like the rest of its terminals. (#1414)
- Update no longer installs an older Farhelm over a newer one. A host running a newer version than the helm used to be offered Update, alone and in "update all", which replaced the newer build with the helm's older one and, across a database change, left the host unreachable until the newer build was reinstalled by hand. Such a host is now labelled "too new" in the host list, where hovering over the label shows both versions; it is not offered Update, and an update request for it is refused. Update the helm instead. (#1418)
- The folder picker in the session launcher now lists folders you reach through a symbolic link, such as a `~/src` that points at another disk; before, it showed only real folders, and you had to type the path. A folder holding an entry whose type cannot be read no longer fails to list as a whole; that entry is left out. (#1450)
- Dropping a file on the web page anywhere but a connected terminal no longer replaces Farhelm with that file. A terminal that is still loading or reconnecting is hidden, so a file dropped on or beside it fell through to the browser, which opened the file in the tab and took every terminal and upload with it. Such a drop on a terminal now shows the same "not connected, nothing was attached" message a disconnected terminal gives, and a drop elsewhere on the page does nothing. Dropping text into a text field works as before. (#1453)
- A host setup or update whose download of a Farhelm release breaks partway, such as when the network drops, no longer leaves the unfinished download in the helm's cache until the helm restarts. (#1454)
- After the helm restarted, a new session started from a page left open since before the restart could, in a rare case, launch on a different machine than the one the page showed, if that host had meanwhile been pointed at another install. Such a stale request is now refused. (#1455)
- A host whose Farhelm kept reporting that its sessions had changed could make the helm, and every open browser and desktop window, reload that host's session list as fast as the network allowed. The helm now acts on those reports at most five times a second per host, which is as often as a working host ever sends them. (#1457)
- In a rare OMP setup, a session started with an extremely long command line that runs another interactive OMP inside it, Farhelm could record the inner OMP's conversation as the session's own, so a restart resumed the wrong conversation. Such a report is now refused, and the session keeps the conversation it had. (#1459)
- On a host without a usable systemd user manager, Stop and Delete no longer report a session stopped or deleted when their look at the running processes silently came back empty, though the session's processes might still be running. They now report that they could not confirm the processes are gone. (#1467)
- A broken or hostile remote host can no longer make Farhelm hold gigabytes of terminal output in memory; Farhelm now detaches that terminal instead. (#1477)
- Cloning a session, or using Replace with, into a fresh GitHub checkout no longer fails with "a directory with that checkout name already exists". Unless you type a name, the new session gets the next free `repo-N`, the same as a new session with no name, instead of the name copied from the original session. This also applies to sessions you renamed and to cloning a session that was not itself a checkout. (#1482)
- With OpenCode selected in the session launcher, you can now type any of its suggested models without the `opencode/` prefix. Before, typing a name such as `gpt-6-luna` either switched the launch to Codex, which offers a model of the same name, or was refused as belonging to another agent. Typing a model name also no longer changes the agent you picked: a model only another agent offers shows a message naming that agent instead, and picking another agent's model from the full model list still switches to it. (#1484)
- Setting up or updating a host whose new supervisor Farhelm refuses now fails at once with the reason and what to do about it, instead of keeping the host busy for 30 seconds and then failing as "timed out". The reasons are the ones the host list already shows: a different protocol version (the message names both), a different identity than the one on record, no identity at all, or an identity that belongs to another host entry. Updating an out-of-date host still works. (#1498)
- Stop and Restart now report an error when a host's supervisor hits an internal fault while carrying them out, instead of waiting until the connection to that host drops. A failed Restart says its outcome is unknown, so check whether the agent is running. (#1512)
- A host's session list no longer briefly fails to refresh, showing "the last session refresh failed" in the host list, while Replace with removes a session that had its own GitHub checkout. (#1523)
- A helm started with `farhelm helm run` no longer answers pages shown by other desktop apps built on the same framework as Farhelm's desktop app; those pages could reach it, though they could not act without a token. The desktop app is unaffected. (#1527)
- The line that shows a renamed host's real ssh destination when **details** is ticked is no longer shown noticeably larger than the text around it. (#1583)

### 🗑️ Removed

- The add host dialog now asks only for the ssh destination: its **remote farhelm (optional)** and **remote state dir (optional)** fields are gone. Farhelm looks for an existing installation where its own setup puts one, and records where setup installed it. A host that runs Farhelm from somewhere else, or with a state folder of its own, is no longer found from the dialog, which offers to set up a fresh copy instead. An `--ensure-hosts` file can still give both paths, but they now have to be absolute, because `~` was never expanded in them. A host already registered with such a path keeps working, the helm logs a warning naming it at startup, and setting the host up again repairs it. (#1452, #1562)

## v0.21.2 - 2026-10-01

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#1325)

### 🚀 Added

- Hovering a link a program printed in the terminal now warns you when the link's text is a web address that does not match where the link actually goes: the usual small display of the destination turns into a large red warning that shows the text next to the real destination. Text that is not a web address, such as a file name or "click here", keeps the usual display, and a difference of only a trailing slash does not count. A long web address that wraps onto a second line can show the warning even when it is honest, because only the hovered line's part of the text is compared. (#1326)

### 🔄 Changed

- Restart and Restart with now ask for confirmation only while the agent is working. An agent that is idle, waiting for your input, or whose status is unknown is stopped and restarted on the first click. Before, Restart asked whenever the agent was running at all, which made the question easy to click through without reading. For agents other than Claude Code and Codex, and for custom commands, Farhelm can only guess whether the agent is working from changes on its screen, so such an agent may be restarted without asking while it is busy but its screen is still. Replace still always asks. `farhelm agent restart` follows the same rule: it needs `--stop-if-running` only for an agent that is working. (#1325)
- The host setting that lets YOLO sessions start without asking, called "allow YOLO launches on this host" in v0.20.1, now reads "start YOLO sessions here without asking", and the refusal message and the documentation use the same wording. It is still off by default, so Farhelm asks before each YOLO launch on a host until you turn it on. The matching command-line option of `farhelm agent create`, `farhelm agent clone`, and `farhelm spawn` is now `--confirm-yolo`; the old `--allow-yolo-on-sensitive-host` still works, so existing scripts keep working, but it no longer appears in the help. (#1323)

### 🔧 Fixed

- Renaming a host in its settings now always finishes even if the browser disconnects or the page reloads partway, as adding, changing, removing, and adopting a host already did. Before, the new name could be saved but not shown: every window kept showing the old name until some other change to a host. (#1319)
- tmux commands typed in a session or terminal tab, such as `tmux new-window` or `tmux split-window`, now reach your own tmux, or report that none is running, as they would in a fresh SSH login. Before, they reached the tmux Farhelm runs every session inside, which is hidden from you, and nothing Farhelm did (Stop, Restart, Delete, closing the tab) cleaned up what they started there. If your shell's startup files start or attach to tmux when they are not already inside one, that now also happens in a new terminal tab, and in shells an agent starts for its own work, as it would in a terminal outside tmux. Sessions and tabs that are already open keep the old behavior until you restart or reopen them. (#1327)
- On macOS, re-running the installer after an interrupted `farhelm uninstall` no longer refuses to rebuild `~/Applications/Farhelm.app` when the install folder has moved since, for example to a different `FARHELM_INSTALL_DIR`, a `~/.local/bin` replaced by a link, or a renamed home folder. It used to mistake the interrupted uninstall's leftovers for another installation's and tell you to finish "that installation's" uninstall, which was this one. `farhelm uninstall` itself still refuses to run after such a move until you re-run the installer from the new folder. (#1329)
- `farhelm uninstall` now stops without removing anything, and says why, while an install or update of the same installation is running, while `farhelm helm setup` is changing Farhelm's services, when what it was about to remove changed after you confirmed, or, on macOS, while the Farhelm desktop app or another Farhelm helm or supervisor using the same data folder is running. Before, it could delete files an update had just installed, or remove a service that setup was rewriting. An install or update started while uninstall runs is now refused instead. Stopping your sessions before uninstalling is still up to you. (#1330)

## v0.20.1 - 2026-09-30

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#1273, #1281)
- Starting a YOLO session (an agent that runs without asking for approval) on a host you have not marked safe for YOLO launches now asks you to confirm first. In the app, creating, cloning, replacing, or restarting a session with a YOLO permission shows a confirmation naming the host, and nothing starts until you confirm. Every Pi launch counts as YOLO, as do `claude --dangerously-skip-permissions` and `codex --yolo`. `farhelm agent create`, `farhelm agent clone`, and `farhelm spawn` refuse such a launch unless you pass `--allow-yolo-on-sensitive-host`, so a script that starts YOLO sessions keeps failing until you either add the flag or mark the host safe in its settings. Every host starts out not marked safe, including this machine. A plain restart of an existing YOLO session does not ask. (#1273, #1288)

### 🚀 Added

- Each host now has a settings dialog, opened from its row's `⋯` menu in the sidebar. It holds the host's SSH destination and alias, which used to be separate "edit destination" and "edit alias" menu entries, and a new "allow YOLO launches on this host" setting. Each value shows in full and is edited in place, and a change Farhelm refuses keeps what you typed and shows the reason right under that setting. (#1269, #1306)
- The confirmation Farhelm asks for before a YOLO launch can now also mark the host safe: "start, and don't ask again on this host" starts the session and stops asking for that host, the same as ticking "allow YOLO launches on this host" in its settings. If marking the host fails, nothing starts and the confirmation stays up with the reason. The confirmation also now says what YOLO means and why this launch counts as one: you picked YOLO, the agent has no mode that asks, or its command line turns asking off. In the session launcher it appears right under the Launch button instead of at the bottom, where you had to scroll to find it. (#1307)

### 🔄 Changed

- The app now shows almost at once, instead of up to three seconds later, when an agent's status changes, an agent exits, an agent starts a new session, or the shell in a terminal tab exits. A tab you open and exit right away no longer lingers in the tab strip. (#1281, #1282)
- A session being deleted now shows it until the delete finishes. While its agent stops, a spinner and "Stopping agent…" (or "Deleting…" when nothing was running) replace its title in the session list, and the top of the open session and an overlay on its terminal say the same, in blue. The terminal's red "Detached" notice no longer appears during a delete; if the delete fails, it shows then. (#1280, #1305)
- Hovering over a host's update progress now lists every step of the update with its status, the current one highlighted, instead of only the step count, the current step, and the elapsed time. (#1277)
- The instructions Farhelm gives agents (`farhelm agent instructions`) now tell them never to pass `--allow-yolo-on-sensitive-host` on their own. An agent whose YOLO launch is refused reports it to you, and retries with the flag only after you explicitly approve that launch. (#1274)
- The install script now refuses a `FARHELM_INSTALL_DIR` that is not a full path. A quoted `~/bin` used to create a folder literally named `~` in whatever folder you ran the script from, where tidying it up with `rm -rf ~` would delete your home folder, and any other relative path installed under the current folder. Use `$HOME` instead, for example `FARHELM_INSTALL_DIR="$HOME/bin"`. (#1189)
- The desktop app shows Farhelm's interface as a built-in web page, the same page the browser version shows, and that page no longer ever receives Farhelm's access token: the token `farhelm helm token show` prints, which can sign in any number of devices. Before, the app gave the page the token each time the page had to sign in again, so anything that managed to run its own code inside the page, for example through text from a host or agent that the page displayed, could have read it. The app now signs the page in itself and gives it only a login of its own. Nothing changes in how you use the app. (#1194)

### 🔧 Fixed

- A Claude Code or Codex session you have not touched no longer jumps up the session list, turns unread, and shows a fresh "last active" time when the agent redraws something on its own while idle, such as Claude's `/clear` suggestion, Codex's recap of the conversation, or Codex's usage counter. A Claude Code or Codex session waiting for your answer, such as a permission prompt or a question, is now reliably shown as waiting and moves up the list when it starts waiting, and its "last active" time is when the question appeared. Other agents keep the old behavior, where any change on screen counts as activity. (#1254)
- When an agent prints something just before it exits, you now see it in the open session. Before, those last lines could be missing until you closed the session and opened it again. (#1265)
- Pasting into a terminal no longer leaves a "clipboard facts" label over the terminal's bottom-right corner, where it hid part of the agent's display and could not be clicked. (#1276)
- Opening a session with many terminal tabs no longer leaves terminals marked as not connected, or retrying, when they had connected fine. (#1292)
- A terminal tab that no longer exists on its host now says so and stops trying to reconnect. Before, it kept retrying as if the connection had dropped, and a session with many such tabs could keep the page busy for tens of seconds. (#1293)
- A session you restart now stays open on screen. Before, it could disappear from view right after the restart, leaving the main area empty until you clicked the session in the sidebar again. (#1310)
- While one session was being stopped, restarted, or deleted, the working, idle, and waiting indicators of every other session on the same host could freeze until it finished. They now keep updating. (#1163)
- Deleting a session that had received large uploaded files no longer freezes typing, resizing, and opening terminals in every other session on the same host while the files are removed. (#1164)
- Deleting a session while a file was being uploaded to it could take about a minute when the browser tab doing the upload had stopped keeping up. The delete now stops the upload straight away. (#1207)
- Stop and Restart no longer say they are done while something the agent started is still running. Before, a program the agent had left running in the background, such as a dev server, could survive a Stop or Restart, and after a Restart the old server could still be using its port when the new agent wanted it. When Farhelm cannot be sure everything has stopped, Stop and Restart now say so, as Delete already did, and you can try again. This applies to Linux hosts that use systemd, which most do. (#1168)
- In rare cases, Stop, Delete, Restart, or closing a tab reported that nothing was left running while the terminal's own processes were still alive. They now report a failure in that case and can be retried. (#1171)
- On a host with systemd, closing a terminal tab could leave its background processes running, with no error, if Farhelm had once failed to reach systemd on that host, for example briefly at startup. Closing a tab now checks again, and reports a failure when it cannot confirm the tab's processes are gone. (#1170)
- On Linux, Farhelm puts each session's processes in their own systemd scope, which is how it makes sure they all stop with the session. A systemd that was merely slow to answer once used to turn this off until Farhelm restarted on that host. Now a session started while systemd is slow runs without its own scope, but later sessions check again, and a systemd that refuses to start a scope is recognized at once instead of after a 15-second wait. (#1279)
- On macOS, deleting a session could leave programs started in its terminal tabs running, such as a backgrounded `ssh -N`, `caffeinate`, or a `nohup` command, while reporting the session deleted, with nothing left in Farhelm to stop them. Delete now stops a tab's processes the way closing the tab does. (#1199)
- Restarting a session now finishes stopping the old run even if the helm loses its connection to the host partway through. Before, the stop could be cut short, leaving the old agent's processes signalled but not confirmed gone, and the session open to another stop or restart while that was still in progress. (#1195)
- When a restart failed in a way that left it unclear whether the new agent had started, the session could keep pointing at its old, closed terminal: opening it showed nothing, and the next restart could stop the new agent without asking. The session now shows no terminal until Farhelm finds the running one again, and a restart asks first, as it does for any session whose agent may be running. (#1198)
- Deleting a session no longer leaves its agent command line, and the command that resumes it, stored on the host. Farhelm still keeps a record that stops the same create request from running twice, but only as a fingerprint. (#1190)
- When an agent starts another session with `farhelm agent create`, `farhelm agent clone`, or `farhelm spawn`, it can pass `--idempotency-key` so that running the same command twice does not start two sessions. That protection now only applies within the session that ran the command. Before, a different session running the identical command, such as a child session repeating its parent's command, got back the session the first one had started instead of starting its own, and could even be told that it was itself the new session. After upgrading, repeating a command that was first run before the upgrade starts a new session instead of returning the old one. (#1191, #1192)
- When you pick a GitHub repository (`gh:owner/repo`) in the session launcher, Farhelm makes a GitHub clone of it: it clones the repository into a new folder, shows you that folder before you launch, and moves the clone into an archive folder once you delete the last session using it. A folder path so long that the clone could never be moved into the archive is now refused before you launch, with a message to pick a shorter folder or session title. Before, such a clone could be created but then never archived. (#1177)
- Deleting a session no longer fails when its GitHub clone cannot be moved into the archive folder, for example because the folder it was cloned into was removed, recreated, or unmounted. The session is deleted, the clone stays where it is and Farhelm stops looking after it, and the session list shows a notice naming the folder and why it was not archived. (#1173)
- When a GitHub clone sits on a filesystem that cannot do the kind of move Farhelm archives with, such as some network filesystems, or the archive folder cannot be written, deleting the clone's last session now says plainly that the clone was not moved. An archive attempt on such a filesystem that a crash interrupted no longer stops the session from being restarted. (#1176)
- Deleting a session whose GitHub clone never finished cloning, for example because Farhelm stopped on the host partway through, now tells you in the session list that the folder was left as it is for you to inspect. Before, only Farhelm's log on the host said so. (#1178)
- A session on a GitHub clone could refuse to restart ever again after a reboot or remount on btrfs (the default `/home` layout on Fedora), NFS, overlayfs, or some device-mapper setups. The folder was unchanged, but the filesystem reported it differently after the remount, so Farhelm no longer recognized it as its own clone. Farhelm now recognizes it by details that survive a remount; on a filesystem that lacks them, the refusal now says that a remount may be the cause. (#1200)
- On macOS, a GitHub clone could not be created when the folder it goes into already held a folder whose name differed from the proposed one only in upper and lower case, such as `Bar-1` next to a proposed `bar-1`: every attempt failed and the launcher kept proposing the same name. The launcher now treats such folders as taken and proposes the next free name. (#1179)
- Remote hosts no longer all fail to connect when your username is long (16 or more characters on Linux, 11 or more on macOS, with the default state folder), or when the helm's state folder is deeply nested. The file ssh uses to share one connection per host had a path too long for the system limit, so ssh gave up before reaching the host, while Farhelm's hint wrongly suggested Farhelm was missing there. Where the path still cannot fit, such as with a macOS username of 18 or more characters, Farhelm connects without connection sharing, which works but makes each new connection slower. (#1188)
- While a host was being set up or updated from the hosts panel, its session list stopped updating, and creating, restarting, renaming, or deleting a session on it seemed to hang for minutes, although the action had already happened. The list and those actions now keep working during the update. Renaming or editing the host itself still waits for the update to finish. (#1165)
- Removing a host while it was being set up or updated from the hosts panel could hang as long as the update took, or indefinitely if its download or upload had stalled. Removing a host now answers at once: while an update is running it refuses with a message saying the host is busy, and the host can be removed once the update finishes. (#1167)
- Confirming "add host" for a host that is already being updated is now refused before anything changes. Before, the refusal came only after the host's connection settings had been rewritten, which could break the running update and leave the host unable to connect. (#1182)
- Adding, changing, removing, or adopting a host in the hosts panel now always finishes even if the browser disconnects or the page reloads partway. Before, the change could be saved without the helm acting on it: a new host that never connected and could not be added again, a host still connected to its old address, a removed host still connected, or a host that kept asking you to confirm an identity change you had already confirmed. (#1196)
- Reloading the page just as a host update started could leave the host showing an update stuck as running, and refusing every later setup or update until the helm restarted. The update now starts and runs whether or not the page is still waiting for the answer. (#1197)
- Adding or updating a host from the hosts panel no longer fails when Farhelm cannot turn on systemd's linger setting, which lets Farhelm start at boot rather than when you log in, for a reason it did not recognize, such as `loginctl` missing. That step is now marked as degraded, Farhelm on that host starts at login instead, and an update still moves it to the new version. (#1181)
- For developers: `farhelm helm run --payload-dir`, an unsupported option that makes Farhelm install hosts from a folder of release files instead of downloading them, no longer needs to write to that folder. Before, a read-only folder, one owned by root, or one shared with other users made every host setup and update fail with a permission error. Hidden `.farhelm_extract_tmp` or `.extracted` folders that older versions left there are no longer used and can be deleted. (#1202)
- After an upgrade, Farhelm no longer fails to start when it cannot delete leftover files an older version kept, for example because one of them is owned by root. It now starts anyway and leaves them for you to delete; they are in the `embedded-payloads` folder inside Farhelm's data folder (usually `~/.local/state/farhelm`). (#1204)
- When the configuration folder systemd uses for your account (its `XDG_CONFIG_HOME`) contained a space or another character systemd prints escaped, which is common on systemd 255 and later, the hosts panel refused automatic setup with a false "relative XDG_CONFIG_HOME" reason, `farhelm helm setup` refused with a wrong message, and `farhelm uninstall` could look for Farhelm's services in the wrong place and leave them behind. Farhelm now reads that setting exactly. On a host without a user D-Bus session, where it cannot be read that way, such a value is refused with a message that says why. (#1205)
- `farhelm helm setup`, which makes Farhelm start automatically on a Linux machine, could fail halfway and leave Farhelm half set up. If you were changing its data folder or which `farhelm` it runs, the two background services it installs could then use different ones after the next reboot. Setup now checks that it can finish before changing anything, and undoes its first change if the second one fails. (#1187)
- `farhelm helm setup` no longer refuses an installed `farhelm` whose path merely contains a folder named `target`, such as `/opt/target/bin`. It still refuses a `farhelm` run straight out of a Cargo build folder (`target/debug` or `target/release`). (#1206)
- On macOS, installing after the install folder moved (a different `FARHELM_INSTALL_DIR`, `~/.local/bin` replaced by a link, or a renamed home folder) no longer refuses `~/Applications/Farhelm.app` and leaves it on the old version, the known issue listed in v0.19.0. The installer now recognizes the app as its own and rebuilds it. An app that belongs to another installation that still exists is still refused, and the message now says which folder that installation is in. (#1278)
- On macOS, the install script now builds and replaces `~/Applications/Farhelm.app` one install at a time, and moves the old app aside instead of deleting it in place. Two installs running at once can no longer produce an app mixing two versions or one app nested inside another; one of them stops and asks you to run it again. Interrupting the installer no longer leaves a half-deleted app that later installs and uninstall refuse to touch. (#1184)
- Two runs of the install script started at the same time after an interrupted install could both try to undo the interrupted one, and the second could delete the `farhelm` the first had just put back. Only one run now does that; a run that starts while another is recovering stops and asks you to try again. (#1183)
- On macOS, if `farhelm uninstall` was interrupted at the very end and you then installed a different version, every later uninstall refused with advice to run the installer again, which did not help. The installer now removes the file the interrupted uninstall left next to `Farhelm.app`, when it belongs to that installation. (#1185)
- If an install or update was interrupted at the very end, `farhelm uninstall` could refuse with a bare "does not match its recorded SHA-256 digest", which read like tampering. It now says to run the installer again, which records the files it installed, and then run uninstall again. (#1186)
- On macOS, `farhelm uninstall` refused to run at all when `~/Applications/Farhelm.app` had no record from Farhelm's installer, which is the case for an app built by installers from before those records existed, or one you built yourself. Uninstall now leaves such an app in place, removes the rest of the installation, and says it kept the app. (#1203)
- In the desktop app, copying text, or a terminal program setting the clipboard, could freeze terminals and the session list for as long as the system clipboard took to accept the text. Clipboard writes no longer hold anything else up. (#1166)

## v0.19.0 - 2026-09-29

### 🚀 Added

- Open sessions now have a red Delete button at the top, next to the other buttons, so you can delete the session you are looking at without hunting for it in the sidebar. It always asks you to confirm first, right under the button, even when the session has already ended. (#1174)
- When you delete a session, you can now see that it is happening. Until the session is gone, its row in the sidebar is dimmed and says it is stopping (or deleting, if nothing was running), and if the session is open, the top of it says the same where its buttons were. Stopping an agent can take a few seconds, and before this it looked as if your click had been ignored. (#1175)
- Hovering over a clickable link that a program prints in the terminal now shows where the link really goes, with the website's name highlighted. A program can print a link that shows one address but opens another, and before there was no way to see the real one before clicking. Clicking still opens the link directly. (#1158)

### 🔄 Changed

- The session list no longer reorders itself while your mouse is over it, so a session does not jump away just as you go to click it. The new order shows up once the mouse leaves the list or has been still for five seconds. In the meantime, a session you create appears at the bottom of the list, and one you delete disappears right away. (#1193)
- The `⋯` menu on a session or host now closes when you click anywhere else, such as in the terminal, instead of staying open until you click `⋯` again. If the menu was asking you to confirm a delete or replace, clicking elsewhere cancels it, so the question is not still waiting the next time you open the menu. (#1172)
- While a host is updating, its status in the sidebar is shorter, so more of the current step fits in the row. Hover over it to see the whole step, how far through the steps it is, and how long it has been running. (#1169)
- When the shell in a terminal tab exits, the tab now closes right away instead of up to two seconds later. (#1180)
- The session launcher now offers `gpt-6.1-sol` in place of `gpt-6-sol` for Codex, Goose, Pi, OMP, and OpenCode. (#1236)

### 🔧 Fixed

- Deleting a session that looks stopped in the sidebar can no longer kill its agent when the agent was in fact running again, for example because it was restarted from another window or by an agent, or Farhelm had not yet noticed a restart. Farhelm now checks at the moment you delete and refuses if the agent or any terminal tab is still running: you see a delete error, and your next Delete asks you to confirm. Replace makes the same check when its confirmation said nothing was running. This needs the host updated too; a host that is not updated yet deletes as before. (#1152)
- Clicking Cancel and then Replace in quick succession on the Replace prompt at the top of an open session no longer replaces the session you just cancelled, which also deleted it. More generally, clicking confirm and cancel at almost the same moment on the Replace, Restart, close-tab, and remove-host prompts can no longer disturb an action that is already under way. (#1153)
- After you delete a session, a `⋯` menu you had opened meanwhile on a session further down the sidebar now closes. Before, the menu stayed where it was while the rows below the deleted session moved up, so it ended up next to a different session, and its Delete could remove a session other than the one it seemed to belong to. (#1154)
- Deleting a session whose agent has stopped now asks you first when the session still has terminal tabs open, and says how many tabs will close. Before, one click on Delete quietly killed whatever was running in those tabs, such as a dev server or a build. The Replace confirmation now mentions open tabs too, since replacing deletes the old session. (#1151)
- Farhelm runs every session inside tmux, and `farhelm helm setup` records which `tmux` program to use for all of them. Setup no longer picks that program up from whatever folder you happen to run it in. If your `PATH` included entries such as `.` or `node_modules/.bin`, which point somewhere different depending on where you are, setup could find a program named `tmux` there, and Farhelm would then run every session through it from then on. Setup now only looks in `PATH` entries that are full paths, and when it finds no usable tmux it tells you about any it skipped. You can still choose one with `--tmux /path/to/tmux`. (#1149)
- On macOS, the installer now makes sure only you can change the Farhelm app's settings file (`Info.plist`). Before, if your account's default file permissions let other users write to files you create (a umask such as `002`), another user on the same Mac could change that file and make their own code run inside Farhelm the next time you opened it. Running the installer again fixes an existing install. (#1148)
- The installer no longer uses the helm's download-mirror setting, `FARHELM_RELEASE_BASE_URL`. If that was set in your shell, the installer downloaded Farhelm from the mirror, possibly unencrypted and without the signature check the helm does, instead of from GitHub. It now always downloads from GitHub over HTTPS. (#1146)
- On macOS, the installer no longer deletes a `~/Applications/Farhelm.app` it did not build itself, such as one you built or changed, just because its settings mention Farhelm. It now stops and asks you to rename that app. It also now rebuilds its own app when an interrupted uninstall had already removed part of it, which it used to refuse to do. An app built by an installer from before early September 2026, which did not yet keep track of what it installed, is still recognised and replaced. Known issue: if the folder Farhelm is installed in has moved since the app was built, for example because `~/.local/bin` is now a link to another folder, the installer refuses its own app too; delete `~/Applications/Farhelm.app` and run the installer again. (#1145)
- The installer no longer deletes an existing `farhelm` file (or `farhelm-desktop` on macOS) that it did not install itself, such as a wrapper script of your own. It now keeps that file next to the new one, renamed to `farhelm.replaced-<time>`, and says so when it finishes. The first update of a Farhelm installed before the installer kept track of what it installed is handled the same way, which leaves one old copy behind that you can delete. (#1144)
- Adding or updating a remote host no longer changes the permissions of existing folders that Farhelm only puts a file into, such as `~/.config/systemd/user` or the folder holding a `farhelm` you pointed the helm at, which can be your home folder. Before, it made them readable by every account on that host, exposing whatever else was in them. Folders that belong to Farhelm alone still get the permissions they should have. (#1142)
- Setting up or updating a host added by IPv6 address (such as `fe80::1`) or as `ssh://user@host:port` now works. Copying Farhelm to the host used a separate file-transfer tool, `sftp`, that read those addresses as a different host, so the copy always failed, and in rare setups could go to a machine you never added. The copy now goes over the same ssh connection as everything else, so hosts also no longer need sftp enabled. (#1143)
- Adding or updating a host from the hosts panel no longer overwrites the Farhelm service that `farhelm helm setup` installed on that machine. The panel now refuses and says setup manages Farhelm there. Before, after such an overwrite, `farhelm helm setup` and `farhelm uninstall` on that machine refused to manage the service. (#1141)
- When a Claude session starts another `claude`, for example a sub-agent it runs from its shell, that second `claude` can no longer change which conversation Restart resumes; only the session's own Claude decides that. If you start Claude through a wrapper script, keep it to one layer: when a wrapper runs a script that in turn runs `claude` (without `exec`), Farhelm now finds the conversation by looking through Claude's saved history instead of being told by Claude directly. (#1137)
- The top of an open session now shows its title, folder, and command with hidden characters, including ones that reverse the direction of text, as visible codes such as `<U+202E>`, and does the same in their hover text. A host or agent therefore cannot make a command look different from what the copy button copies. Copying still gives you the exact original text, and the "copied" note now warns you when that text contains hidden characters. (#1155)
- Session titles in the sidebar and in the delete and replace confirmations now show hidden characters as visible codes too. Before, an agent could give a session a title that looked exactly like another session's, or make a confirmation name a different session than the one it would delete or replace. (#1156)
- More characters that normally display as nothing now show as visible codes wherever Farhelm displays text from a host or agent, such as session titles and host details. When the hosts panel asks you to confirm that a destination is a different Farhelm installation, the installation IDs now show every character other than plain English letters, digits, and punctuation as a code, so two different IDs cannot look the same. Emoji in session titles still look normal, except the flags of places such as England, Scotland, and Wales, whose hidden parts now show as codes too. (#1157)

## v0.18.0 - 2026-09-27

### 💥 Breaking

- The web UI now only works at `http://127.0.0.1:<port>`. Opening `http://localhost:<port>` or `http://[::1]:<port>` redirects you there, and anything else that talks to the helm at those two addresses is refused, so update bookmarks and scripts that use them. On a machine shared with other users, this makes it slightly less likely that another user's program on the same port could end up serving the page your browser opens. (#1035)

### 🔧 Fixed

- Stopping or restarting Farhelm on a host (restarting its service, updating it, pressing Ctrl-C on a foreground `farhelm supervisor run`, or quitting the desktop app) no longer risks ending every session on that host. The risk comes from a tmux bug that can crash its whole server when a terminal connection closes mid-output; Farhelm already worked around it elsewhere and now does so on these stops too. Farhelm being killed outright (out of memory, `kill -9`) still carries that risk. (#1043)
- If your shell startup files run `systemctl --user import-environment` (or `dbus-update-activation-environment --systemd --all`), opening a terminal tab could hand that tab's details to systemd, and Farhelm's service on the host picked them up on its next restart. Deleting that session or closing that tab then stopped the service itself, which could end every session on the host. `farhelm helm setup` and host updates now write a service definition that prevents this. A remote host gets it the next time it is updated, and Farhelm started by hand is not covered. (#1032)
- A tmux that stops responding can no longer freeze every terminal on a host. Resizing a terminal, which also happens each time one opens, now gives up after a short wait and leaves that one terminal at its old size. (#1064)
- Sessions and terminal tabs in a folder whose name contains `#`, such as `C#Samples`, now start in that folder. tmux reads `#` in a folder name as the start of one of its own formatting codes, so before, the agent quietly started in your home folder while Farhelm showed the folder you picked, and a folder name containing `#(…)` ran the text inside as a command every time the session was created, restarted, or got a new tab. Farhelm now escapes the `#` for tmux. (#1040, #1041, #1042)
- When you delete the last session using a fresh GitHub checkout Farhelm created, Farhelm moves the checkout folder into `farhelm-archived-working-copies`, after checking that the folder is still the one it created. That check could be fooled: if you had removed the checkout yourself and cloned or created a new folder at the same path, the filesystem often gave the new folder the same internal id number, so deleting the old session moved your new folder into the archive. Farhelm now also compares the folder's creation time. Checkouts created before this version have no recorded creation time and are still checked the old way. (#1046)
- A fresh GitHub checkout could end up named `farhelm-archived-working-copies`, the same name as the folder Farhelm moves deleted checkouts into, for example from a title like "archived working copies" on a repository called `farhelm`. Deleting other sessions then moved their checkouts inside it, and its own session could never be deleted or restarted. That name is now refused. If you already have a checkout with that name, other deletes no longer move anything into it, and deleting its own session tells you to move or rename the folder by hand. (#1044, #1045)
- Updating a remote host could put Farhelm's own copy of tmux in the same folder as `farhelm`, such as `~/.local/bin` where the install script puts it. If you had your own `tmux` there, it was overwritten; if not, typing `tmux` on that host could start Farhelm's copy instead of the one you installed. Updates now keep Farhelm's tmux in `~/.local/lib/farhelm`, off your PATH. A copy an earlier update left behind is not removed: if there is a `tmux` in that folder you did not put there, delete it. (#1072)
- A remote host can no longer sign your browser out of the web UI. When a host turned down an action on one of its sessions with a "not authorized" error, the web UI took that as its own sign-in expiring and showed the token prompt, for every host. Such refusals now show as an ordinary error on that one action. A host also can no longer make the session launcher throw away a launch you were setting up by wording its error a particular way. After updating, reload any browser tab that was open during the update. (#1036)
- The session launcher's remembered choices (permission mode, workspace trust, and recent setups) now come only from launches you made yourself in it. Before, a remote host's reply to a new session could make "yolo" with workspace trust the preselected default for every host, sessions started by agents showed up among your recent setups, and pressing Replace on a session recorded that session's settings or profile as if you had chosen them. (#1053, #1055, #1060, #1063)
- Starting a session whose command begins with the `{conversation}` placeholder is now refused. Such a session stopped Farhelm on its host from starting after the next restart, upgrade, or reboot, until the session was removed from Farhelm's database by hand. (#1065)
- Running the install script twice in quick succession can no longer delete, or quietly undo, the `farhelm` that was just installed. (#1075)
- Stopping or deleting a session no longer sometimes leaves one of its processes frozen instead of ended, still holding on to things like a dev server's port. This could happen to a process that had just started a program such as `sudo`. (#1068)
- Deleting a session on a Linux host no longer sometimes leaves a background process running, from an earlier run of that session or from one of its closed terminal tabs. (#1066)
- On Linux hosts, interrupting a restart at the wrong moment, for example by closing the browser, can no longer leave Farhelm on that host unable to stop, delete, restart, or open terminals for any session until Farhelm itself is restarted. (#1067)
- Adding a remote host where you already installed Farhelm with the install script now finds that installation. Before, the helm did not look in `~/.local/bin`, concluded Farhelm was missing, and offered to install a second copy. An installation in a custom `FARHELM_INSTALL_DIR` is still not found this way. (#1073)
- If `XDG_STATE_HOME` is set to a relative path, Farhelm now ignores it and uses `~/.local/state/farhelm`. Before, the helm service and commands you ran by hand, such as `farhelm helm token show`, could end up reading different folders, so `token show` could print a token the running helm did not accept. If you set a relative `XDG_STATE_HOME` on purpose, use `--state-dir` instead. (#1113)
- `farhelm helm token rotate` now refuses when it finds no helm in the folder it is pointed at, and says which folder it checked. Before, a mistyped `--state-dir`, or a shell with a different `XDG_STATE_HOME` than your helm, created a new, empty helm there and printed a new token, while your real helm kept the old token and every browser stayed signed in. If you rotated a token that way to lock someone out, rotate it again against the right folder. (#1034)
- `farhelm helm token rotate` now waits up to 15 seconds for the running helm to answer, instead of 2. Before, a rotation that was merely slow could be reported as a timeout even though it went through and signed every browser out, without showing you the new token. If it still times out, the error tells you to run `farhelm helm token show`. (#1098)
- The helm, including the one built into the desktop app, no longer fails to start with "another process owns token control" when `farhelm helm token show` or `farhelm helm token rotate` runs at the same moment, as it easily can right after `farhelm helm setup`. (#1070)
- Starting a second helm on the same state folder as one that is already running, for example the desktop app next to the helm service, is now refused straight away. Before, the second helm first upgraded the shared database and connected to every host before giving up, and if it was a newer version, the older running helm could then fail and be unable to start again. (#1069)
- A terminal you close and reopen right away is no longer sometimes closed again immediately with "session terminal ended", "output stream failed", or a stalled message. (#1056)
- Opening the same session from two browser tabs or windows at the same moment can no longer leave one of them waiting forever when tmux stops responding; the slower one now shows an error and you can try again. (#1054)
- Typing in one of a session's extra terminal tabs no longer affects which agent conversation Farhelm connects to the session. Before, using a tab before your first message to the agent could make restart stop offering to resume the conversation, or pick up a conversation you ran in the tab instead. This affected agents whose conversation Farhelm finds by looking on disk, such as Claude. (#1057)
- With many sessions, the web and desktop UI no longer jumps away from the session you just opened to the one you had open on your last visit. (#1078)
- The Restart and Replace confirmations at the top of a session now say what will happen to the agent. Replace warns that a running agent is killed and its conversation thrown away, and neither claims the agent is "still running" when Farhelm does not know. (#1079, #1080)
- After you replace a session on a remote host, the session launcher again defaults to that host and the session's folder, instead of the local machine with an empty folder. (#1124)
- Renaming the open session from the session list now updates the name at the top of the session straight away, and in the Clone and Replace with forms it fills in. (#1121)
- A session you delete no longer briefly reappears in the list, with a working Delete button, if the list was refreshing at that moment. (#1123)
- Error messages in the session view, "failed to load sessions", and the folder and host tooltips in the session list now show hidden and text-direction characters as visible codes, like the rest of the interface, so such characters in a folder name, host name, or error cannot hide or reorder part of the text. (#1126)
- Clicking a copy button at the top of a session twice in quick succession no longer cuts the second "copied" confirmation short. (#1122)
- Marking a session as read from its row menu now always shows an error on the row if it fails, and clears an earlier error when it works. (#1125)
- In the browser, entering the access token again while a session action was still running no longer leaves the Restart, Replace, and "+ terminal" buttons refusing to work until you reload the page. (#1120)
- In the desktop app, the first thing you do after rotating the helm's token no longer fails with "authentication is required". (#1077)
- The desktop app no longer sits on "Starting Farhelm…" forever when its built-in helm starts but never answers; after 5 seconds it shows an error. (#1118)
- When the desktop app fails to start, it now shows the actual reason instead of only "embedded helm stopped unexpectedly". On macOS this also avoids a second, misleading alert. (#1119)
- `farhelm helm setup` and the desktop app no longer hang at startup when your `tmux` is, for example, a wrapper script that leaves a program running in the background; they now report that it did not answer like tmux. (#1091)
- If an earlier `farhelm helm setup` failed before restarting Farhelm's services, the next run restarts them. When it could not read its note about that pending restart, it used to skip the restart and report success while the services kept running the old setup; it now stops with an error. (#1114)
- `farhelm agent` commands no longer sometimes wait 30 seconds and time out, or report that the outcome is unknown, after the helm has reconnected to a host. (#1062)
- A `farhelm agent` command that changes something (stop, restart, rename, create, or clone) no longer waits up to ten minutes when an earlier such command from the same session has not been answered yet. It now gives up after about half a minute and says it is safe to try again later. Before, the waiting command could still take effect minutes after the agent had given up on it. (#1061)
- `farhelm agent restart` no longer kills the agent of a session whose start was never confirmed (shown as unknown, so its agent may still be running) unless you pass `--stop-if-running`. Restarting a session that was interrupted by a reboot or has exited still needs nothing extra. (#1030)
- The `agent` column of `farhelm agent sessions` no longer shows text copied from a session's command line. A session started as `API_KEY=… claude` showed the key itself there, to every agent on every host. The column now shows the profile's name, the agent Farhelm recognized, or `custom`. Until a remote host is updated, its sessions that were not started from a profile show `custom`. (#1038)
- When an agent's request to start another session is turned down, the agent's own session is no longer left stuck, unable to be stopped or deleted and blocking new sessions on that host, if the agent stopped listening for the answer. (#1058)
- A session started with `farhelm spawn --inherit-agent` that re-runs its parent's spawn command with the same `--idempotency-key` no longer gets itself back as the "new" session, which made stopping or restarting "its child" hit itself. That spawn is now refused and nothing is created. (#1059)
- When `farhelm spawn --agent` or `--profile-id` fails because no helm is connected to the session, the error now tells you to use `--inherit-agent`, instead of suggesting to leave out `--agent`, which the command rejects. (#1082)
- `farhelm agent clone --cwd ""` is now refused straight away with a hint to leave `--cwd` out, instead of failing later with a confusing error on the destination host. Clone's errors about the source session now name its real flag, `--source-session`. (#1083, #1084)
- If a host answers a new session request with a session id that another host already uses, the helm now reports an error naming that host, instead of success. Before, opening, typing into, or stopping that "new" session could act on the other machine's session. Only a faulty or compromised host answers this way. (#1052)
- The helm now rejects a host's reply to a rename or restart that is about a different session than the one you acted on, instead of showing that other session's details. Retrying a session in a fresh GitHub checkout now also rejects a malformed session id from the host, which used to give you a session the interface could not open. (#1128, #1129)
- When adding a host fails, the helm now also drops any connection it had already opened to it. Before, a host the helm said it had not added could still show up in the host list, possibly connected, and could not be removed. (#1103)
- A remote host removed while it was connected could, in some cases, stay in the host list as connected. It now disconnects and leaves the list at the next refresh. (#1104)
- When the helm's connection to a host crashes and is restarted (on Retry or after you change the host), the old connection is now always closed. Before, it could keep answering `farhelm agent` commands for that host for a short while. (#1105)
- Renaming a host, or editing or retrying one while its sessions are refreshing, now shows up in your other open windows straight away instead of after a later refresh. (#1106, #1107)
- On a host that does not report an identity to the helm, a session you create right after the host connects now works straight away instead of answering "no such session" for a while, and a session id that another host also has is listed once rather than twice. (#1100, #1102)
- Adding a remote host with an empty or invalid remote state folder is now refused. Such a host used to be added and then never connect, and the only way out was to remove it and add it again. (#1071)
- Updating a remote host where the `farhelm` program or its service file is a symlink no longer changes the permissions of the file it points to on every update, or fails when that file belongs to another user. (#1074)
- If the connection to a host drops at the start of installing or updating Farhelm there, the large file already uploaded is now removed instead of left behind on the host. (#1111)
- Updating a host that was added with a relative path to `farhelm` now fails with a message saying to use a full path, instead of an error that looked like a connection problem. (#1109)
- Creating a fresh GitHub checkout without a title no longer keeps suggesting, and then refusing, the name of a checkout folder that was removed from disk but still belongs to a session in your list. (#1130)
- If tmux fails partway through starting a new session, the session now opens normally. Before, its agent could be running while the session had no terminal to open until Farhelm on that host was restarted. (#1094)
- If starting a session fails and Farhelm also cannot clean up afterwards, the session now shows in the list with an unknown status so you can delete it. Before, it was invisible, and stopping or deleting it said "not found" until Farhelm on that host was restarted. (#1092)
- In the rare case where a restart fails and Farhelm cannot restore the session's earlier status, the session now shows as unknown straight away, instead of showing its old status and changing to unknown later on its own. (#1093)
- If Farhelm cannot work out a new session's folder at the moment it creates it, for example because part of the path is being changed, the create now fails and you can try again. Before, the session was created, but restarting it could be refused for as long as it existed. (#1095)
- Two Codex, Goose, Pi, OMP, or Grok sessions started in the same folder within about a minute of each other no longer log a warning that their conversations cannot be captured, and are no longer marked that way. That rule is for agents whose conversation Farhelm finds by looking on disk, such as Claude; these agents tell Farhelm their conversation directly. (#1089)
- When Goose does not tell Farhelm its session id, the hook log now says so instead of staying empty, which helps figure out why a Goose session cannot be resumed. (#1115)
- If Farhelm crashed on a host while starting or restarting a session, the temporary files it left behind, which can contain the session's command line and access token, are now removed the next time Farhelm starts there instead of staying until the session is deleted. (#1127)
- The helm now only accepts browser requests from its own `http://` page. When it ran on port 80, it also accepted requests from a page served by a different local web server at `https://127.0.0.1`, although those requests still had to pass the helm's sign-in check. (#1099)
- The install script no longer refuses forever with "another farhelm install/update is already running" when an earlier, killed run left its lock behind and the new run happens to get the same process id, which is common in containers. (#1116)
- The install script now explains why it stopped when it cannot read the downloaded archive's contents, instead of stopping without a message. (#1117)
- Downloading a release now follows up to five redirects, as documented, instead of failing with "too many redirects" at the fifth. (#1112)
- On a Mac with two Farhelm installations in different folders, `farhelm uninstall` run for the one that does not own `~/Applications/Farhelm.app` now tells you which installation owns the app and to uninstall that one first, or move the app aside. It used to suggest rerunning the installer, which would have taken the app away from the other installation. (#1076)

## v0.17.0 - 2026-09-27

### 💥 Breaking

- This release *requires* you to update your remote hosts. (#970, #977)

### 🚀 Added

- `restart with` in a session's header restarts the session with a different model, effort, permissions, or workspace trust, and continues the same conversation. The session's harness, host, and folder cannot be changed this way. (#977, #978)
- The session launcher's search now takes `yolo`, `perms:yolo`, and `perms:default` to set the launch permissions. (#964)
- The Farhelm wordmark now appears at the top left of the window, above the session list. (#963)

### 🔄 Changed

- Host updates now show their current step and elapsed time in the host row, so you can follow an update without opening the row. A failed or uncertain update still opens the row with its details. (#975)
- The session `⋯` menu now opens beside the session list, with the session's name and details at the top and a short explanation for each action that creates, replaces, stops, or deletes a session. (#974)
- The profiles button now sits beside the new session button at the top of the session list, in the same compact shape. (#962)
- "+ terminal" and the session launcher's "reset choices" now look like buttons, and the session's action buttons (restart, replace, clone, replace with) are lowercase like the rest of Farhelm's controls. (#957, #958, #959)

### 🔧 Fixed

- Cloning a session that was started from a profile could pick the profile you last launched with instead of the session's own, if you chose "other / command" before the launch dialog had finished loading your profiles. The dialog now picks nothing in that case and asks you to choose. (#1023)
- While renaming a session or using the session launcher, a terminal tab closing in the background could move keyboard focus to the agent's terminal, so the rest of what you typed went to the agent. Focus now stays in the dialog. (#1014)
- The folder and command shown at the top of an open session now use the available width before being cut off. Previously they were cut off after a handful of characters even in a wide window. (#961)
- A profile's resume command is now split into arguments the same way as its invocation. Previously a backslash inside double quotes was dropped only in the resume command, so `--append-system-prompt "match \d+"` restarted the session with `match d+`. Saved profiles are unaffected until you edit their resume command. (#995)
- Sessions now start when the path to Farhelm or its state folder contains characters such as `{}` or `!`. Previously the shell that starts the session could mangle the path. (#971)
- A session whose tmux session you renamed, or whose pane you moved, by hand was recorded as exited even though its agent was still running. It now shows as unknown. A permission problem on the tmux socket could, in rare cases, also make a live session look like it had lost its terminal; that is fixed too. (#968, #996)
- The session launcher now refuses `{codex:trusted-cwd}` and `{codex:untrusted-cwd}` as a custom model id, as it already did for `{cwd}` and `{conversation}`. Previously they were accepted, and the launch then failed. (#997)
- The session launcher now spells OMP as "OMP" everywhere, instead of "Omp" in some places. (#1000)
- If the host's supervisor went away while `farhelm spawn` was starting a session, spawn now says the outcome is unknown and to check before retrying, since the session may already be running. (#985)
- The instructions Farhelm gives agents now explain how the restart options listed by `farhelm agent sessions --json` map to `farhelm agent restart --mode`. Agents following the old instructions got a usage error instead of a restart. (#998)
- `farhelm agent` tables now show invisible characters in titles, paths, and errors as visible escapes such as `\u{200b}`, so two titles that look identical can be told apart. (#966)
- Several error messages are clearer: an unexpected reply from a supervisor no longer dumps the whole reply into the error, a host identity mismatch no longer names the two identities the wrong way round, and refusing an unknown remembered permission lists all four accepted ones. (#972, #1005, #1011)

## v0.16.0 - 2026-09-25

### 🔧 Fixed

- Restarting a session whose agent had died could kill all of the session's extra terminal tabs and the shells running in them, while the session went on listing those tabs as open. The tabs and their shells now survive the restart. (#919)
- Changing a host's destination while Farhelm was connecting to it could briefly keep Farhelm talking to the old machine, so something you did right after the change could land there instead. Changing the destination of a host marked as a duplicate now connects to the new destination right away, instead of staying stuck until you changed it a second time. (#920, #924, #954)
- Deleting a session behaves better when the delete does not go through. A delete that hit an internal error no longer blocks every later attempt to delete that session until the supervisor restarts. If a delete fails at its very last step, the session's attached files are put back, instead of becoming unreachable and then being erased at the next supervisor restart while the session itself stays. And a delete that is turned down because the session is not yet safe to delete no longer destroys an attachment that is still uploading. (#911, #914, #916)
- Stopping, restarting, or deleting a session could in rare cases stop an unrelated program: if the session's process had already exited and the system had since given its process ID to something else. Farhelm now checks that it is still the same process before stopping it. (#915)
- Farhelm no longer mistakes a session's agent window for one of its extra terminal tabs. A program running in the session could relabel the agent's tmux window so that it showed up as a tab; closing that tab, or Farhelm removing it on its own, then stopped the agent along with it. Farhelm now recognizes the agent window from its own record of the session instead of from that label. (#921)
- If starting a session was interrupted partway (for example by a supervisor crash) and the retry then failed a safety check, such as the session's folder having changed in the meantime, Farhelm now deletes the files left by the interrupted attempt right away. They can contain credentials and secrets passed on the command line, and previously stayed on disk until the supervisor restarted. (#918, #953)
- If Farhelm could not tell whether a restart had actually started the agent, the session was shown as exited, with the exit code of the run before the restart, and could flip between exited and unknown every time the supervisor restarted. It is now shown as unknown. (#917)
- Using Browse on a saved folder in the session launcher could erase the name you had most recently used for that folder, so searching for it by that name stopped finding it. In some cases it also left duplicate entries in the saved folders and logged a warning on every visit. Both are fixed. (#889, #890)
- For generic sessions, a restart command containing a conversation placeholder was accepted even though it could never work, so every restart quietly started over with a fresh conversation. Farhelm now refuses to create the session with such a command, and suggests removing the placeholder or picking a supported harness. (#895)
- If a host's user database answered Farhelm's login-shell lookup with malformed output, starting a session there failed with a misleading error. Farhelm now ignores the malformed answer and finds the shell another way. This has not been seen to happen in practice. (#896)
- An interrupted host install or update left full-size copies of the Farhelm binary hidden on the host, where nothing ever removed them, so repeated failures over a flaky connection could slowly fill its disk. The next install now removes those leftovers, and nothing else. The same goes for half-unpacked files the helm leaves in its own cache if it crashes while provisioning with `--payload-dir`. (#905, #909)
- Closing a terminal tab while the connection to its host was stuck could tie up the helm for about a minute. Cleanup now stops waiting after five seconds. (#900)
- An attachment upload that stalled in one particular way could, in principle, keep a CPU core on the helm busy indefinitely. It is now aborted like any other stalled upload. It is not known whether this can actually happen. (#898)
- When a host kept failing to connect or refresh with the same error, the helm's log output stopped mentioning it after the first few times. Those errors are now logged every time they repeat. (#887)

## v0.15.0 - 2026-09-24

### 🔄 Changed

- The session header keeps Restart, Replace, Clone, and Replace with visible together in one row. The session's directory and command line are shown in the header too; long values are shortened, hovering shows the full text, and clicking copies it. Confirmations for these actions are clearer. (#928, #932)
- When a host restart interrupts a session, the session now shows a centered card explaining what happened, with Restart and Replace buttons, instead of the previous notice. (#927)
- Buttons now look the same wherever they appear according to what they do: blue for the main action, gray for secondary actions, and red for confirming something that cannot be undone. (#926)

### 🔧 Fixed

- Maybe: On macOS, typing in a terminal could insert words you never typed, such as `SPECIALLY` after typing `SPE` in Codex, apparently because macOS inline predictive text completed words in the terminal's input. Farhelm now turns inline predictions off for terminal input. The corruption has always been inconsistent in how easily it can be reproduced, so this is a *somewhat likely* fix but not confirmed. Will see after more use. (#912)

## v0.14.0 - 2026-09-23

### 🚀 Added

- Grok is now a supported harness. Launch it from the session launcher, and Farhelm tracks its conversation so a restarted session can resume it. There is no model or effort picker for Grok. (#845, #861)
- The session launcher can set "workspace trust", avoiding the "do you want to trust this project?" prompts, for Codex, Muse, and Pi sessions with `trust:true` or `trust:false`. The choice applies to that launch only, is remembered as the default for the next new session, and never changes the harness's own trust settings. Claude, Goose, OMP, and Cursor have no such switch. (#863, #869)
- The session launcher's search now takes `name:foo` to set the session name and `host:foo` to pick a host; `host:local` picks this machine. (#864)
- The Hosts header has an `update all` action for remote hosts whose individual Update action is available. Each host shows its own progress and result, and a failure on one does not stop the others. Hosts already busy with setup or another update are skipped, and the local host is never included. (#894)
- The Hosts panel shows the binary upload as its own progress step during setup and updates, so you can tell when Farhelm is still transferring over the network. (#891)

### 🔄 Changed

- After a host reboot interrupts a session, Farhelm now explains what happened and waits for your choice: restart the session with its existing conversation, or replace it with a fresh conversation using the same settings. (#897)
- The desktop app remembers its window size and position, and reopens maximized if it was maximized when closed. If the display layout changed, it picks a safe placement instead of reopening off-screen. (#899)
- OMP session tracking is more reliable: Farhelm only accepts a conversation reported by the session's own interactive OMP, not by subagents or nested OMP processes. OMP sessions started before this version offer only a fresh restart until they are relaunched. (#814)

### 🔧 Fixed

- Selecting a GitHub repository in the session launcher now shows the folder the checkout will be created in, instead of a stale path from earlier. `use existing folder` switches back to editing the path yourself. (#865)
- OpenCode, Goose, Pi, and OMP sessions can be launched without picking a model; the harness then uses its own configured default. (#866)
- After a supervisor restart, sessions keep their last known status instead of briefly showing as running. A session with no known status asks for confirmation before Restart. (#867)
- The destination picker and Browse button in the session launcher line up again. Hovering a session's status dot shows its status, and the unlock icon on YOLO sessions explains the permission mode. (#862)
- Remote host updates no longer abort an upload after 60 seconds while it is still making progress. A stalled upload still times out and leaves the installed binary intact. (#888)
- Host rows show compatible supervisors running an older Farhelm build as `old version` instead of `needs update`, and they stay connected and usable. Hosts whose supervisor is actually incompatible still show `needs update`. (#893)

## v0.13.0 - 2026-09-22

### ✨ Highlights

#### Session archiving is removed

The concept of session archival is removed. No use for it. Might add back in the future if useful.

On upgrade, any archived sessions return to the session list. (#834)

#### More reliable session id tracking for codex

This version should more reliably be able to resume codex sessions. The bug was that sub agents and shelled out sub harnesses were able to report a session id back to farhelm as the currently active session. This should now be prevented.

Other harnesses have similar problems which is planned to be addressed in future releases. (#811)

### 💥 Breaking

- As stated above, session archival is removed. (#834)

### 🚀 Added

- The cursor CLI agent is now a partially supported harness. There is no session tracking yet, so restarts won't resume sessions properly. (#844)
- Better icons for the various harness types. Official ones where allowed by terms of use; otherwise something reasonable. (#847)
- Going forward, releases will have curated release notes, such as the ones you are reading now. (#858)

### 🔄 Changed

- More reliable codex session tracking as mentioned above. (#811)
- Replace gpt-5.6 luna+sol models with their gpt-6-* counterparts. (#859)

### 🔧 Fixed

- The examples in `$farhelm help` are now clearer and no longer include unrelated restart caveats. (#828)
- Rare edge case could cause a helm to inappropriately claim a browser is still attached when attempting to re-attach. (#843)
- The icons indicating harness type in the session list, and the permission lock icon for yolo sessions, are now properly displayed in two fixed columns. Previously they would not be aligned when some sessions were in yolo and others were not. (#850)

## v0.12.0 - 2026-09-21

### ✨ Highlights

#### The session launcher looks like the rest of Farhelm

Previously the session launcher had a considerably different look and feel from the rest of Farhelm. It now uses the same colors, corners, and selection style as the main window, and its "recent-setup" rows, which show recent launches, only show what those launches explicitly override relative to default values. (#819, #820)

### 🔄 Changed

- The session launcher uses the main window's colors, corners, and selection style, and its "recent-setup" rows, that show recent launches, only show what those launches explicitly override relative to default values. (#819, #820)

### 🔧 Fixed

- Buttons, inputs, and selects in the session launcher render in Farhelm's typeface instead of the platform's sans-serif. (#818)
