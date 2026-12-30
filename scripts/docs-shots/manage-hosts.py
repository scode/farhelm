"""The Manage hosts page's shots (website/src/content/docs/docs/using/manage-hosts.mdx).

Ported from the browser UI's `e2e/docs-shots/manage-hosts.spec.ts` (deleted in #3401; `git show
4aec73c6cdd8:e2e/docs-shots/manage-hosts.spec.ts`), keeping its shot names and placement. Menus and dialogs are opened
and photographed, never used: no host is renamed, updated or removed, and no setting changes. The remote host shown is
the scenario's build-box, whose invented destination the run's private sshd answers, so its destination shows as is.
"""

from docs_shots import Callout, Shot

REMOTE = "build-box"


def host_menu(bridge):
    """Show the host list and open build-box's menu from its `⋯`, without choosing anything in it."""
    bridge.click("id:hosts-panel-toggle")
    bridge.click(f"id:host-menu-toggle-{{host:{REMOTE}}}")
    bridge.wait("id:host-menu-remove")


def host_settings(bridge):
    """Open build-box's settings from its menu on its default Connection section, with the section sidebar beside it."""
    host_menu(bridge)
    bridge.click("id:host-menu-settings")
    bridge.wait("id:host-settings-sections")
    bridge.wait("id:host-settings-edit-destination")


def remove_dialog(bridge):
    """Choose Remove in build-box's menu, which asks first on a fresh helm; the question stays unanswered."""
    host_menu(bridge)
    bridge.click("id:host-menu-remove")
    bridge.wait("id:prompt-alternative-0")


def app_settings(bridge):
    """Open Settings from the navigation rail's gear and choose its Hosts section, without changing a switch."""
    bridge.click("id:app-settings-toggle")
    bridge.click("id:settings-section-hosts")
    bridge.wait("id:settings-skip-host-remove")


def details(bridge):
    """Expand the hosts for this capture and restore the compact rows for the rest of the shared run."""
    bridge.click("id:hosts-panel-toggle")
    bridge.click("id:host-details-toggle")

    def restore_compact_rows():
        """Hiding Hosts leaves Details on, so reset the toggle while Hosts is still open."""
        bridge.click("id:host-details-toggle")

    try:
        bridge.wait(f"id:host-detail-{{host:{REMOTE}}}-0")
    except Exception:
        restore_compact_rows()
        raise
    return restore_compact_rows


SHOTS = [
    Shot(
        "host-menu",
        host_menu,
        [f"id:host-row-{{host:{REMOTE}}}", "id:host-menu"],
        annotations=[
            # Retry and Update explain themselves in the menu's own descriptions. Two boxes stack down the right, each
            # level with its item, and Remove's sits in the empty host list left of the menu.
            Callout("id:host-menu-settings",
                    "Connection, appearance, checkout folder, permissions, credentials, and tunnels.", side="right"),
            Callout("id:host-menu-uninstall",
                    "Previews what will be removed first; requires sessions on this host to be stopped.",
                    side="right", dy=20),
            Callout("id:host-menu-remove", "Remove from your list. Running sessions on the host keep going.",
                    side="left"),
        ],
        max_width=930,
    ),
    Shot(
        "host-settings",
        host_settings,
        ["id:host-settings"],
        park="id:host-settings-heading",
        annotations=[
            # The sidebar callout sits above the dialog so the picture stays compact, Destination and Alias sit down
            # the right margin level with their Edit buttons, and Tailscale sits in the open space below its card.
            Callout("id:host-settings-sections",
                    "Switch sections: Connection, Appearance, Checkouts, Permissions, Credentials, and Tunnels.",
                    side="top", dx=-40, dy=-80),
            Callout("id:host-settings-edit-destination", "Change the SSH destination for this host.",
                    side="right", dy=-30),
            Callout("id:host-settings-edit-alias", "Display name shown across Farhelm.", side="right", dy=20),
            Callout("id:host-settings-tailscale",
                    "Resolve Tailscale names and verify the SSH key through Tailscale.", side="bottom", dx=45, dy=45),
        ],
        max_width=980,
    ),
    Shot(
        "remove-dialog",
        remove_dialog,
        ["id:prompt"],
        # The question's middle is its plain explanation, which has no hover reaction; the capture's own search for a
        # spot finds none while the question covers the window.
        park="id:prompt",
        annotations=[
            Callout("id:prompt-alternative-0",
                    "Remove this host and skip this confirmation for future hosts.",
                    side="bottom", dy=20),
        ],
        max_width=930,
    ),
    Shot(
        "app-settings",
        app_settings,
        ["id:settings"],
        park="id:settings-frame-title",
        annotations=[
            # Both boxes above the dialog, as the old shot had them: beside it they would make the picture far wider
            # than the docs' text column, and the dialog leaves room above it at the scenario's height.
            # Aimed at the Hosts button itself rather than the whole section list, whose top is now the Search field;
            # dy keeps the box where it sat above the list, so the arrow runs down past Search to Hosts.
            Callout("id:settings-section-hosts",
                    "Open Settings → Hosts for host update, confirmation, and auto-suspend defaults.",
                    side="top", dx=-80, dy=-385),
            Callout("id:settings-skip-host-setup",
                    "Toggle confirmation prompts for setting up or removing hosts.", side="top", dx=25,
                    dy=-325),
        ],
        max_width=930,
    ),
    Shot(
        "details",
        details,
        # The list runs to the window's foot; its three hosts end well above that.
        ["id:host-list", "id:host-details-toggle"],
        annotations=[
            Callout("id:host-details-toggle", "Expand rows to show version, destination, and session count.",
                    side="right", dx=230, dy=-30),
            # The evidence line under build-box's Destination line (its detail lines number from 0).
            Callout(f"id:host-detail-{{host:{REMOTE}}}-1",
                    "Shows SSH destination (when aliased), Farhelm version, and active session count.",
                    side="right", dy=40),
        ],
        max_width=930,
        max_height=400,
    ),
]
