"""Declare captures for new release-note entries here.

For v1.2.3, define an `open_control(bridge)` that opens the feature and waits for its stable `id:` target. Add
`Shot("v1-2-3-new-control", open_control, ["id:new-control"])` to SHOTS and list `release-notes/v1-2-3-new-control`
in `website/src/release-notes/v1.2.3.json`. The listing supplies the entry's PR number and alt text.

If the shot needs another host, session or template, extend `docs/docs-shots/scenario.json5` with invented data
that preserves the existing shots. If the engine cannot stage that state yet, extend its staging against the
private fleet before adding the shot. The capture skips images that are already published.
"""

import json
import socket

from docs_shots import Callout, Shot

LAUNCHER_PARK = "id:launcher-destination-heading"


def open_session_actions(bridge):
    """Use the staged session's visible title because each capture gets a new session ID."""
    bridge.click("text:Session actions for fix flaky attach test")


def new_group(bridge):
    """Show the naming dialog with a draft name so the shared fleet stays as staged."""
    open_session_actions(bridge)
    bridge.click("id:session-menu-group")
    bridge.click("id:session-menu-group-new")
    bridge.wait("id:rename-title")
    bridge.fill("id:rename-title", "Release preparation")


def mute_choices(bridge):
    """Show the duration choices at the point where the session is still unmuted."""
    open_session_actions(bridge)
    bridge.click("id:session-menu-mute")
    bridge.wait("id:session-menu-mute-indefinite")


SHOTS = [
    Shot("v0-41-0-session-groups", new_group, ["id:rename"], park="id:rename-frame-title"),
    Shot("v0-41-0-session-mute", mute_choices, ["id:session-menu-mute", "id:submenu"]),
]

# --- v0.42.0 --------------------------------------------------------------------------------------------------------

OPEN_SESSION = "fix flaky attach test"
LOOSE_SESSION = "Review terminal links"
GROUP_NAME = "Release preparation"


def grouped_sessions(bridge):
    """Drag a loose row into the open session's group and show the resulting indentation.

    The first member is seeded through the staged helm so the shot can demonstrate the drag itself. The returned
    cleanup removes the temporary group from the shared fleet before another shot uses these rows.
    """
    request = bridge.gui.helm_request
    open_key = bridge.session_key(OPEN_SESSION)
    loose_key = bridge.session_key(LOOSE_SESSION)
    group = request(bridge.run, "POST", "/api/session-groups", {"name": GROUP_NAME, "sessions": [open_key]})["id"]

    def remove_group():
        """Restore the loose rows and wait for the sidebar to receive the removal."""
        request(bridge.run, "DELETE", f"/api/session-groups/{group}")
        bridge.wait_gone_text(GROUP_NAME)

    def member():
        """Confirm the helm accepted the drop before framing the resulting rows."""
        rows = request(bridge.run, "GET", "/api/sessions")["sessions"]
        row = next(row for row in rows if row["id"] == loose_key)
        return (True if row.get("group") == group else None), f"the moved session's group is {row.get('group')}"

    try:
        toggle = f"id:session-group-{group}-toggle"
        grip = f"id:session-pin-grip-{loose_key}"
        bridge.wait(toggle)
        bridge.hover(f"id:session-item-{loose_key}")
        bridge.wait(grip)
        bridge.drag(grip, toggle)
        bridge.gui.poll("the session to join the illustrated group", member, 10, 0.2)
    except Exception:
        remove_group()
        raise
    return remove_group


def settings_search(bridge):
    """Find settings across sections with one plain search, leaving the results open."""
    bridge.click("id:app-settings-toggle")
    bridge.wait("id:settings-search")
    bridge.fill("id:settings-search", "ssh")
    bridge.wait("id:settings-search-results")


def antigravity(bridge):
    """Show Antigravity in the session launcher with its conversation field, before starting anything."""
    bridge.click("id:new-session-button")
    bridge.wait("id:launcher-harness-Antigravity")
    bridge.click("id:launcher-harness-Antigravity")
    bridge.scroll_into_view("id:launcher-more-options")
    bridge.click("id:launcher-more-options")
    bridge.scroll_into_view("id:launcher-conversation")
    bridge.wait("id:launcher-conversation")


def remote_updates(bridge):
    """Show the default remote update setting in a fresh staged helm."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-hosts")
    bridge.wait("id:settings-auto-update-remote-hosts")


def ssh_sign_in_sound(bridge):
    """Show the new SSH sign-in sound setting without sending an authentication request."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-notifications")
    bridge.wait("id:settings-sound-ssh-sign-in")
    bridge.scroll_into_view("id:settings-sound-ssh-sign-in")


def hover_mute(bridge):
    """Open Mute's duration menu by resting the pointer on Mute, without picking a duration."""
    open_session_actions(bridge)
    bridge.hover("id:session-menu-mute")
    bridge.wait("id:session-menu-mute-indefinite")


def new_session_help(bridge):
    """Show the toolbar tooltip below New session, where it leaves the controls beside it visible."""
    bridge.hover("id:new-session-button")
    bridge.wait_text("New session: start an agent or a command on any host")


SHOTS += [
    Shot(
        "v0-42-0-group-membership",
        grouped_sessions,
        ["id:session-order", f"id:session-item-{{session:{OPEN_SESSION}}}",
         f"id:session-item-{{session:{LOOSE_SESSION}}}"],
        annotations=[
            Callout(f"id:session-item-{{session:{LOOSE_SESSION}}}",
                    "Group members are indented. Drag a session by the grip that appears on hover.", side="right"),
        ],
    ),
    Shot(
        "v0-42-0-settings-search",
        settings_search,
        ["id:settings-search-field", "id:settings-search-heading", "id:settings-search-results"],
        park="id:settings-frame-title",
        annotations=[
            Callout("id:settings-search-field", "Find settings by name or description.", side="left"),
        ],
        max_height=400,
    ),
    Shot(
        "v0-42-0-antigravity",
        antigravity,
        ["id:launcher-harness-row", "id:launcher-conversation-row"],
        # Revealing the conversation can scroll Destination away. Its row stays in the visible form.
        park="id:launcher-conversation-row",
        annotations=[
            Callout("id:launcher-harness-Antigravity", "Choose Antigravity to start an agy session.", side="top",
                    dy=-95),
        ],
    ),
    Shot(
        "v0-42-0-automatic-remote-updates",
        remote_updates,
        ["id:settings-section-hosts", "id:settings-heading", "id:settings-auto-update-remote-hosts"],
        park="id:settings-frame-title",
        annotations=[
            Callout("id:settings-auto-update-remote-hosts", "Turn this off to update remote hosts yourself.",
                    side="right"),
        ],
    ),
    Shot(
        "v0-42-0-ssh-sign-in-sound",
        ssh_sign_in_sound,
        ["id:settings-sounds"],
        park="id:settings-frame-title",
        annotations=[
            Callout("id:settings-sound-ssh-sign-in", "Farhelm can chime when a remote host needs you to sign in.",
                    side="right"),
        ],
    ),
    Shot(
        "v0-42-0-hover-submenu",
        hover_mute,
        ["id:session-menu", "id:submenu"],
        park="id:session-menu-mute",
        annotations=[
            Callout("id:session-menu-mute", "Hover over Mute to see the durations.", side="right", dy=-135),
        ],
    ),
    Shot(
        "v0-42-0-tooltip-placement",
        new_session_help,
        ["id:new-session-button", f"id:session-item-{{session:{OPEN_SESSION}}}"],
        park="id:new-session-button",
        annotations=[
            Callout("id:new-session-button", "The tooltip opens below the button.", side="right", dx=150, dy=24),
        ],
    ),
]

# --- v0.43.0 --------------------------------------------------------------------------------------------------------


def shell_sessions(bridge):
    """Show both shell choices together as they appear before a session starts."""
    bridge.click("id:new-session-button")
    bridge.wait("id:launcher-shells-Bash")
    bridge.wait("id:launcher-shells-Zsh")


SHOTS += [
    Shot(
        "v0-43-0-shell-sessions",
        shell_sessions,
        ["id:launcher-shells-row"],
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:launcher-shells-Zsh", "Start a shell session.", side="right"),
        ],
        max_width=480,
    ),
]

# --- v0.44.1 --------------------------------------------------------------------------------------------------------

SETTINGS_PARK = "id:settings-frame-title"


def hook_setup_prompt(bridge):
    """Show the choices offered on a first Grok pick without saving consent or launching."""
    bridge.click("id:new-session-button")
    bridge.click("id:launcher-harness-Grok")
    bridge.wait("id:hook-setup-consent")
    bridge.wait("id:prompt-confirm")


def tailscale_host(bridge):
    """Show the Tailscale route on an Add host draft before Farhelm contacts the destination."""
    bridge.click("id:host-rail-add")
    bridge.fill("id:add-host-destination", "build-node")
    bridge.click("id:add-host-tailscale")


def antigravity_trust(bridge):
    """Show the trust switch with the selected navigation row so readers can find it in Settings."""
    bridge.click("id:app-settings-toggle")
    bridge.scroll_into_view("id:settings-section-antigravity")
    bridge.click("id:settings-section-antigravity")
    bridge.wait("id:settings-antigravity-trust")


def launcher_layout(bridge):
    """Show the wide launcher before typing, with the form and recent setups visible together."""
    bridge.click("id:new-session-button")
    bridge.wait("id:launcher-search")
    bridge.wait("id:launcher-recent-0")


def settings_layout(bridge):
    """Use Appearance to show the new navigation, pinned page heading and side-by-side theme previews."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-appearance")
    bridge.wait("id:settings-appearance-Light")


SHOTS += [
    Shot(
        "v0-44-1-conversation-hooks",
        hook_setup_prompt,
        ["id:launcher-launch", "id:prompt"],
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:prompt-confirm", "Lets Restart resume Grok conversations on all hosts.", side="bottom",
                    dy=34),
        ],
    ),
    Shot(
        "v0-44-1-tailscale-host",
        tailscale_host,
        ["id:add-host"],
        park="id:add-host-frame-title",
        annotations=[
            Callout("id:add-host-tailscale", "Verifies the SSH host key that this node advertises on your tailnet.",
                    side="left"),
        ],
    ),
    Shot(
        "v0-44-1-antigravity-trust",
        antigravity_trust,
        [SETTINGS_PARK, "id:settings-section-antigravity", "id:settings-antigravity-trust"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:settings-antigravity-trust", "Answers Antigravity's workspace trust question for new sessions.",
                    side="right"),
        ],
    ),
    Shot(
        "v0-44-1-session-launcher",
        launcher_layout,
        ["id:launcher"],
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:launcher-search", "Start here to find a host, agent, directory or template.", side="top"),
            # The form starts beside Recent. Keep the callout on the far side of that column.
            Callout("id:launcher-recent-0", "A recent setup fills in the form.", side="left"),
        ],
    ),
    Shot(
        "v0-44-1-settings",
        settings_layout,
        ["id:settings"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:settings-appearance-Light", "Compare color themes here before choosing one.", side="bottom"),
        ],
        max_height=620,
    ),
]

# --- v0.45.0 --------------------------------------------------------------------------------------------------------

YOLO_SESSION = "bench tokenizer"


def custom_agent_draft(bridge):
    """Show the registration fields on an unsaved draft so the shared agent list stays empty."""
    bridge.click("id:app-settings-toggle")
    bridge.scroll_into_view("id:settings-section-add-custom-agent")
    bridge.click("id:settings-section-add-custom-agent")
    bridge.wait("id:custom-agent-name")

    def discard_draft():
        """Close Settings even when the input failed before making a draft."""
        question = "Save changes before closing?"

        def closing_state():
            """After Escape, identify the discard question or confirm Settings closed cleanly."""
            entries = json.loads(bridge._call("snapshot", "-a", "--json", "--no-source"))["entries"]
            if any(entry.get("name") == question for entry in entries):
                return "dirty", None
            if not any(entry["key"]["path"].endswith("/settings-heading") for entry in entries):
                return "closed", None
            return None, "Settings is open and its close question has not appeared"

        bridge.press("escape")
        if bridge.gui.poll("Settings to close or offer Discard", closing_state, 5, 0.25) == "dirty":
            bridge.click("id:prompt-alternative-0")
            bridge.wait_gone_text(question)

    try:
        bridge.fill("id:custom-agent-name", "Review Agent")
        bridge.fill("id:custom-agent-command", "review-agent")
    except Exception as error:
        # Once the name is filled, Escape opens a question that the next shot's reset cannot dismiss.
        try:
            discard_draft()
        except Exception as cleanup_error:
            raise RuntimeError(f"{error}\nCould not discard the custom-agent draft: {cleanup_error}") from error
        raise

    return discard_draft


def announcement_settings(bridge):
    """Show the switch in its default on state without changing it or fetching an announcement."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-notifications")
    bridge.wait("id:settings-check-announcements")


def guarded_replace_offer(bridge):
    """Show the question a plain Replace reaches on a host that still asks before YOLO launches.

    Check both premises before confirming Replace so a later scenario change cannot make this shot launch a session.
    The shot stops at the Guarded alternative without choosing an answer.
    """
    session = next(session for session in bridge.plan["sessions"] if session["title"] == YOLO_SESSION)
    host_id = bridge.host_id(session["host"])
    hosts = bridge.gui.helm_request(bridge.run, "GET", "/api/hosts")["hosts"]
    host = next((host for host in hosts if str(host["id"]) == host_id), {})
    if not session["yolo"] or host.get("yolo_without_asking") is not False:
        raise RuntimeError("guarded Replace needs a YOLO session on a host that asks before YOLO launches")
    bridge.click(f"text:Session actions for {YOLO_SESSION}")
    bridge.click("id:session-menu-replace")
    bridge.wait_text("Confirm replace")

    def cancel_offer():
        """Cancel the question left by Replace, including if Confirm did not reach the app."""
        bridge.wait("id:prompt-cancel")
        bridge.click("id:prompt-cancel")
        bridge.wait_gone_text("Replace confirmation")
        bridge.wait_gone_text("Confirm YOLO launch")

    try:
        bridge.click("text:Confirm replace")
        bridge.wait("id:prompt-alternative-0")
        bridge.wait_text("Replace as guarded instead")
    except Exception as error:
        # The question is inline, so resetting dialog layers will leave it on the row.
        try:
            cancel_offer()
        except Exception as cleanup_error:
            raise RuntimeError(f"{error}\nCould not cancel the guarded Replace offer: {cleanup_error}") from error
        raise

    return cancel_offer


SHOTS += [
    Shot(
        "v0-45-0-custom-agent",
        custom_agent_draft,
        ["id:settings-heading", "id:custom-agent-command"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:custom-agent-command", "This command must be available on any host where you launch this agent.",
                    side="right"),
        ],
    ),
    Shot(
        "v0-45-0-announcement-setting",
        announcement_settings,
        ["id:settings-section-notifications", "id:settings-heading", "id:settings-check-announcements"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:settings-check-announcements", "Turn off automatic checks for urgent announcements.",
                    side="right"),
        ],
    ),
    Shot(
        "v0-45-0-guarded-replace",
        guarded_replace_offer,
        [f"id:session-item-{{session:{YOLO_SESSION}}}", "id:prompt"],
        annotations=[
            Callout("id:prompt-alternative-0", "Replace this session with the agent's approval prompts enabled.",
                    side="right"),
        ],
    ),
]

# --- v0.46.0 --------------------------------------------------------------------------------------------------------

STOPPED_SESSIONS = ("release notes", "review deployment logs")


def blocked_alerts(bridge):
    """Show the waiting and blocked switches together without configuring an ntfy destination."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-notifications")
    # The form is below the sounds and notification switches on this page.
    bridge.scroll_into_view("id:ntfy-heading")
    bridge.scroll_into_view("id:ntfy-blocked-criteria")
    bridge.wait("id:ntfy-blocked")


def mark_stopped_session(bridge, title):
    """Send the modifier click to this run's private bridge. Its CLI only exposes ordinary clicks."""
    target = f"id:session-row-{{session:{title}}}"
    bridge.wait(target)
    box = json.loads(bridge._call("get", "box", bridge.resolve(target), "--json"))
    window, = json.loads(bridge._call("windows", "--json"))
    position = {"x": box["x"] + box["w"] / 2, "y": box["y"] + box["h"] / 2}
    events = [
        {"type": event, **position, "modifiers": {"control": True}}
        for event in ("mouse_move", "mouse_down", "mouse_up")
    ]
    request = {"cmd": "input", "window": window["window"], "events": events}
    session_dir = bridge.run / "agent" / bridge.gui.SESSION
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as app:
        app.settimeout(5)
        app.connect(str(session_dir / "app.sock"))
        app.sendall((json.dumps(request) + "\n").encode())
        with app.makefile("r") as replies:
            reply = json.loads(replies.readline())
    if "ok" not in reply:
        raise RuntimeError(f"could not mark {title!r}: {reply}")


def restart_replace_bar(bridge):
    """Mark two stopped sessions so the bar offers Restart/Replace. Clear the marks after the shot."""
    def clear_marks():
        """Restore the unmarked sidebar shared by the other captures."""
        bridge.click("id:session-marked-clear")
        bridge.wait_gone_text("2 marked")

    for title in STOPPED_SESSIONS:
        mark_stopped_session(bridge, title)
    bridge.wait_text("2 marked")
    bridge.wait("id:session-marked-start")
    return clear_marks


def right_click_session(bridge):
    """Open the session's actions at the pointer without making it the current session."""
    row = bridge.resolve(f"id:session-row-{{session:{LOOSE_SESSION}}}")
    bridge._call("click", row, "--right")
    bridge.wait("id:session-menu")


def replace_held_destination(bridge):
    """Show what Replace with holds fixed before choosing an agent or confirming the replacement."""
    open_session_actions(bridge)
    bridge.click("id:session-menu-replace-with")
    bridge.wait("id:launcher-folder-held")
    bridge.scroll_into_view("id:launcher-folder-held")


def terminal_tab_close(bridge):
    """Show the close button with its confirmation open so it remains visible when the pointer is parked."""
    bridge.click(f"id:session-row-{{session:{OPEN_SESSION}}}")
    bridge.wait("id:session-terminal-add")
    request = bridge.gui.helm_request
    path = f"/api/sessions/{bridge.session_key(OPEN_SESSION)}/tabs"
    tab = request(bridge.run, "POST", path, {})["tab"]["id"]

    def close_tab():
        """Remove the staged shell before the next capture."""
        bridge.press("escape")
        request(bridge.run, "DELETE", f"{path}/{tab}")
        bridge.wait_gone_text("Terminal 1")

    try:
        tab_target = f"id:session-terminal-tab-{tab}"
        bridge.wait(tab_target)
        bridge.hover(tab_target)
        bridge.click(f"id:session-terminal-close-{tab}")
        bridge.wait("id:prompt")
        bridge.wait_text("Confirm close")
    except Exception:
        close_tab()
        raise
    return close_tab


SHOTS += [
    Shot(
        "v0-46-0-blocked-alerts",
        blocked_alerts,
        ["id:ntfy-waiting", "id:ntfy-blocked", "id:ntfy-blocked-criteria"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:ntfy-blocked", "Turn on alerts when an agent says it cannot finish what you asked.",
                    side="right"),
        ],
    ),
    Shot(
        "v0-46-0-bulk-restart-replace",
        restart_replace_bar,
        ["id:session-marked-bar", *[f"id:session-item-{{session:{title}}}" for title in STOPPED_SESSIONS]],
        annotations=[
            Callout("id:session-marked-start", "Resume the marked sessions that can restart and replace the others.",
                    side="bottom", dx=245, dy=34),
        ],
    ),
    Shot(
        "v0-46-0-right-click-session",
        right_click_session,
        [f"id:session-item-{{session:{LOOSE_SESSION}}}", "id:session-menu"],
        annotations=[
            Callout(f"id:session-row-{{session:{LOOSE_SESSION}}}", "Right-click a session to open its actions here.",
                    side="top"),
        ],
    ),
    Shot(
        "v0-46-0-replace-with-destination",
        replace_held_destination,
        ["id:launcher-destination-heading", "id:launcher-host-row", "id:launcher-folder-held"],
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:launcher-folder-held", "Replace with keeps this host and directory.", side="bottom", dy=15),
        ],
    ),
    Shot(
        "v0-46-0-terminal-tab-close",
        terminal_tab_close,
        ["id:session-terminal-tabs", "id:session-terminal-add", "id:prompt"],
        annotations=[
            Callout("id:session-terminal-add",
                    "New terminal stays on the right. Hover a shell tab to see its close button on the left.",
                    side="bottom"),
        ],
    ),
]

# --- v0.47.0 --------------------------------------------------------------------------------------------------------


def experimental_antigravity(bridge):
    """Show the distinction between the two launcher choices before starting a session."""
    bridge.click("id:new-session-button")
    bridge.click("id:launcher-harness-Antigravity (ACP)")
    bridge.wait("id:launcher-experimental-note")


def transfer_settings(bridge):
    """Keep credentials out of the export and stop short of opening either file picker."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-transfer")
    bridge.wait("id:settings-transfer-import")


def ssh_credentials(bridge):
    """Show where to assign saved credentials on an ordinary SSH host without storing a token."""
    bridge.click("id:hosts-panel-toggle")
    bridge.click("id:host-menu-toggle-{host:build-box}")
    bridge.click("id:host-menu-settings")
    bridge.scroll_into_view("id:host-settings-credentials")
    bridge.wait("id:host-credentials-github")
    bridge.scroll_into_view("id:host-credentials-codex-mode")


def ntfy_form(bridge):
    """The blocked agent instructions sit above the ntfy form. Scroll past them to reach the alert controls."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-notifications")
    bridge.scroll_into_view("id:ntfy-heading")
    bridge.scroll_into_view("id:ntfy-server")


def quiet_hours(bridge):
    """The test button below the priority choices keeps the whole row clear of the footer."""
    ntfy_form(bridge)
    bridge.scroll_into_view("id:ntfy-send-test")
    bridge.wait("id:ntfy-quiet-priority-Off")


def alert_grace(bridge):
    """Keep the explanation of when Farhelm skips an alert in view with the delay choices."""
    ntfy_form(bridge)
    bridge.wait("id:ntfy-grace-10 s")


def overflowing_tabs(bridge):
    """Give the staged session enough shells to overflow at the docs viewport, then leave it as we found it."""
    bridge.click(f"id:session-row-{{session:{OPEN_SESSION}}}")
    bridge.wait("id:session-terminal-add")
    request = bridge.gui.helm_request
    path = f"/api/sessions/{bridge.session_key(OPEN_SESSION)}/tabs"
    tabs = []

    def close_tabs():
        """The later Work in a session shots expect the agent tab alone."""
        for tab in reversed(tabs):
            request(bridge.run, "DELETE", f"{path}/{tab}")
        bridge.wait_gone_text("Terminal 1")

    try:
        for _ in range(12):
            tabs.append(request(bridge.run, "POST", path, {})["tab"]["id"])
        bridge.wait("id:session-terminal-all-tabs")
        bridge.click("id:session-terminal-all-tabs")
        bridge.wait("id:session-terminal-all-tabs-menu")
    except Exception:
        close_tabs()
        raise
    return close_tabs


SHOTS += [
    Shot(
        "v0-47-0-antigravity-acp",
        experimental_antigravity,
        ["id:launcher-harness-row", "id:launcher-experimental-note"],
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:launcher-harness-Antigravity (ACP)",
                    "Choose Antigravity (ACP) to try the direct integration.", side="top"),
        ],
    ),
    Shot(
        "v0-47-0-transfer",
        transfer_settings,
        ["id:settings-transfer"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:settings-transfer-credentials",
                    "Leave this off unless you want your credentials in the file, unencrypted.", side="left"),
        ],
    ),
    Shot(
        "v0-47-0-ssh-credentials",
        ssh_credentials,
        ["id:host-settings-credentials", "id:host-credentials-github", "id:host-credentials-codex-mode"],
        park="id:host-settings-status",
        annotations=[
            Callout("id:host-credentials-github",
                    "Choose a token you saved in Settings → Credentials for this host.", side="right"),
        ],
    ),
    Shot(
        "v0-47-0-quiet-hours",
        quiet_hours,
        ["id:ntfy-quiet-hours", "id:ntfy-quiet-priority-Off", "id:ntfy-quiet-priority-Urgent"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:ntfy-quiet-priority-Off", "Choose Off to silence ntfy alerts during these hours.",
                    side="left"),
        ],
    ),
    Shot(
        "v0-47-0-tab-overflow",
        overflowing_tabs,
        ["id:session-terminal-overflow-controls", "id:session-terminal-all-tabs-menu"],
        annotations=[
            Callout("id:session-terminal-all-tabs", "Jump to any tab, including those scrolled out of view.",
                    side="left", dy=90),
        ],
    ),
    Shot(
        "v0-47-0-grace-period",
        alert_grace,
        ["id:ntfy-blocked", "id:ntfy-grace", "id:ntfy-grace-note"],
        park=SETTINGS_PARK,
        annotations=[
            Callout("id:ntfy-grace", "Choose how long Farhelm waits before sending the ntfy alert.",
                    side="left"),
        ],
    ),
]


def voice_settings(bridge):
    """Show the shortcut and input choices without starting a recording."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-voice")
    bridge.wait("id:settings-voice-device")


def ssh_tunnel(bridge):
    """Map a port in a draft so the picture shows which end is local without exposing a service."""
    bridge.click("id:hosts-panel-toggle")
    bridge.click("id:host-menu-toggle-{host:build-box}")
    bridge.click("id:host-menu-settings")
    bridge.click("id:host-settings-section-tunnels")
    bridge.click("id:host-tunnel-add")

    def discard():
        """An unsaved tunnel would leave the next shot at a confirmation prompt."""
        bridge.click("id:host-tunnels-discard")

    try:
        bridge.fill("id:host-tunnel-1-remote-port", "8080")
        bridge.fill("id:host-tunnel-1-host", "127.0.0.1")
        bridge.fill("id:host-tunnel-1-port", "3000")
    except Exception:
        discard()
        raise
    return discard


def new_terminal(bridge):
    """Give the plus button a shell tab to sit beside. Leave the staged agent in view."""
    bridge.click(f"id:session-row-{{session:{OPEN_SESSION}}}")
    bridge.wait("id:session-terminal-add")
    request = bridge.gui.helm_request
    path = f"/api/sessions/{bridge.session_key(OPEN_SESSION)}/tabs"
    tab = request(bridge.run, "POST", path, {})["tab"]["id"]

    def close_tab():
        """Later shots expect the agent tab alone."""
        request(bridge.run, "DELETE", f"{path}/{tab}")
        bridge.wait_gone_text("Terminal 1")

    try:
        bridge.wait(f"id:session-terminal-tab-{tab}")
    except Exception:
        close_tab()
        raise
    return close_tab


def wrapped_link(bridge):
    """The terminal review transcript embeds the staged file name in a long URL. The hover action uses
    the name to locate a cell, and the terminal recognizes the whole URL under it.
    """
    bridge.click(f"id:session-row-{{session:{LOOSE_SESSION}}}")

    def restore_session():
        """Work in a session starts on the original terminal and hovers the file name on its own."""
        bridge.click(f"id:session-row-{{session:{OPEN_SESSION}}}")

    try:
        if bridge.gui.terminal_text(bridge.run, bridge.record, ["--wait", "Terminal review ready."]):
            raise RuntimeError("the terminal review transcript did not appear")
        bridge.hover("text:Recently active")
        bridge.action("farhelm_agent::HoverStagedTerminalFile")
    except Exception:
        restore_session()
        raise
    return restore_session


SHOTS += [
    Shot(
        "v0-48-2-voice",
        voice_settings,
        # The Sessions row starts just above the shortcut label. End at the microphone selector, before
        # the capture machine's own dictation availability message.
        ["id:settings-section-sessions", "id:settings-section-voice", "id:settings-voice-device"],
        park=SETTINGS_PARK,
        max_height=224,
        annotations=[
            Callout("id:settings-voice-device", "You can switch microphones while recording.", side="right", dy=-50),
        ],
    ),
    Shot(
        "v0-48-2-tunnel",
        ssh_tunnel,
        ["id:host-settings"],
        park="id:host-settings-heading",
        annotations=[
            Callout("id:host-tunnel-1", "Port 8080 on build-box connects to port 3000 on your Mac.",
                    side="bottom", dy=32),
        ],
    ),
    Shot(
        "v0-48-2-new-terminal",
        new_terminal,
        ["id:session-terminal-tab-agent", "id:session-terminal-add"],
        annotations=[
            Callout("id:session-terminal-add", "Open another terminal in this session's folder.", side="right"),
        ],
    ),
    Shot(
        "v0-48-2-wrapped-link",
        wrapped_link,
        ["id:session-terminal-tab-agent", "id:terminal-grid"],
        max_height=260,
    ),
]
