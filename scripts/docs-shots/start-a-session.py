"""The Start a session page's shots (website/src/content/docs/docs/using/start-a-session.mdx).

Ported from the browser UI's `e2e/docs-shots/start-a-session.spec.ts` (deleted in #3401; `git show
4aec73c6cdd8:e2e/docs-shots/start-a-session.spec.ts`), keeping its wording and placement where the desktop app still
does the same thing. Nothing here launches a session or changes a setting: every shot stops at the state it photographs
and the engine's reset dismisses it. The YOLO shot does press Launch, which the helm refuses with the YOLO question
because the staged hosts still ask; the engine's session guard fails the shot should that ever stop being true.

Most launcher crops name the launcher's labelled rows (`launcher-<field>-row`) or its Destination block
(`launcher-destination-section`) rather than the controls inside them, because the controls start at the control
column and a crop around them alone would cut the labels ("Where", "Harness", "Effort", ...) off.
"""

from docs_shots import Callout, Highlight, Shot

# A remote host whose destination is a plain invented name (docs/docs-shots/scenario.json5), so its menu and settings
# show nothing the capture's leak check refuses.
HOST = "build-box"
# The command field replaced the static title. The Destination label gives the pointer a place to rest without
# showing help or changing the focus that the shot's steps left in the launcher.
LAUNCHER_PARK = "id:launcher-destination-heading"


# --- Steps -----------------------------------------------------------------------------------------------------------


def nothing(bridge):
    """The session list as the engine's reset leaves it, with + (New session) in its heading."""


def open_launcher(bridge):
    """Open the session launcher from + (New session), as a person would; it opens with no agent chosen."""
    bridge.click("id:new-session-button")
    bridge.wait("id:launcher-search")


def codex(bridge):
    """Open the launcher and choose Codex, which fills in the agent's own choices and makes the launch complete."""
    open_launcher(bridge)
    bridge.click("id:launcher-harness-Codex")
    bridge.wait("id:launcher-model")


def folder_list(bridge):
    """Open the directory list under the Folder field with a click and ↓, as the old shot showed it."""
    open_launcher(bridge)
    bridge.click("id:launcher-folder")
    bridge.press("down")
    bridge.wait("id:launcher-folder-list")


def checkout_setup(bridge):
    """Choose Managed checkout on a helm with no checkout directory yet, the staged fleet's state, and type one.

    Stops before Save, so the directory stays unset for every other shot.
    """
    open_launcher(bridge)
    bridge.click("id:launcher-destination-Managed checkout")
    bridge.wait("id:checkout-folder")
    bridge.fill("id:checkout-folder", "~/src")


def search_claude(bridge):
    """Type a plain word into the search box, which has the focus when the launcher opens, and wait for its results."""
    bridge.click("id:new-session-button")
    bridge.type_into_focused("id:launcher-search", "claude")
    # A result's id names its choice, with the length of each name in front; the Claude agent type leads the results.
    # The recent setups that match arrive later, with the launch history, so wait for their group too.
    bridge.wait("id:launcher-search-option-agent-6-Claude")
    bridge.wait("id:launcher-search-group-Recent setups")


def search_name(bridge):
    """Type the same word behind name:, which turns it into a session name instead of the Claude agent."""
    bridge.click("id:new-session-button")
    bridge.type_into_focused("id:launcher-search", "name: claude")
    # The name group's one row, Set session name: claude.
    bridge.wait("id:launcher-search-option-name-6-claude")


# Recent setup rows carry content-hashed ids (`launcher-recent-<16-hex>`), so `recent_setups` resolves the live rows
# in order and fills these shared lists before capture reads them (like `session-list.py` reorders `STATUS_CALLOUTS`).
RECENT_REGIONS = ["id:launcher-command-navigation", "id:launcher-recents"]
RECENT_ANNOTATIONS = [
    Callout("id:launcher-command-navigation",
            "With search empty, press ↓ to browse Recent setups and Enter to launch.",
            side="left", dy=-22),
]


def recent_setups(bridge):
    """Open the launcher and wait for the recent setups that match its starting directory."""
    bridge.click("id:new-session-button")
    rows = bridge.wait_matching_ids(r"launcher-recent-[0-9a-f]{16}", count=3)
    first, third = f"id:{rows[0]}", f"id:{rows[2]}"
    RECENT_REGIONS[:] = ["id:launcher-command-navigation", first, third]
    RECENT_ANNOTATIONS[:] = [
        Highlight(first, pad=3),
        Callout("id:launcher-command-navigation",
                "With search empty, press ↓ to browse Recent setups and Enter to launch.",
                side="left", dy=-22),
        Callout(first, "Click any recent setup to fill the form.", side="left", dy=80),
    ]


def yolo_question(bridge):
    """Choose Codex and YOLO and press Launch: the host asks before a YOLO launch, so the question appears instead."""
    codex(bridge)
    bridge.click("id:launcher-permissions-YOLO")
    bridge.click("id:launcher-launch")
    bridge.wait("id:prompt-confirm")


def host_menu(bridge):
    """Open the Hosts panel and the remote host's ⋯ menu, without choosing anything in it."""
    bridge.click("id:hosts-panel-toggle")
    bridge.click(f"id:host-menu-toggle-{{host:{HOST}}}")
    bridge.wait("id:host-menu-settings")


def host_settings(bridge):
    """Open the remote host's settings from its menu and switch to its Permissions section."""
    host_menu(bridge)
    bridge.click("id:host-menu-settings")
    bridge.wait("id:host-settings-section-permissions")
    bridge.click("id:host-settings-section-permissions")
    bridge.wait("id:host-yolo-without-asking")


# --- Shots, in page order --------------------------------------------------------------------------------------------

SHOTS = [
    Shot(
        "new-button",
        nothing,
        ["id:new-session-button", "id:session-status"],
        annotations=[
            # Above the button's row, over the terminal, so it covers neither the neighbouring controls nor the list.
            Callout("id:new-session-button", "Open the session launcher (Cmd+N).", side="right",
                    dy=-70),
        ],
    ),
    Shot(
        "launch-button",
        codex,
        ["id:launcher-cancel", "id:launcher-launch"],
        park=LAUNCHER_PARK,
        annotations=[
            Highlight("id:launcher-launch", pad=3),
            Callout("id:launcher-launch",
                    "Starts the session with the choices in the form. If Launch is grey, hover over it to see "
                    "what is missing.", side="top"),
        ],
    ),
    Shot(
        "destination",
        folder_list,
        ["id:launcher-destination-section", "id:launcher-folder-list"],
        park=LAUNCHER_PARK,
        annotations=[
            # Three callouts down the left margin, nudged apart so the arrows stay level with their controls; the
            # host's sits to its right, in the empty space beside the host menu.
            Callout("id:launcher-destination",
                    "Folder uses an existing folder; Managed checkout clones a GitHub repo into a fresh one.",
                    side="top", dx=-60, dy=-15),
            Callout("id:launcher-host",
                    "Host to run on. Defaults to the host of the session you have open.", side="left", dy=-20),
            Callout("id:launcher-folder",
                    "Starting folder on the chosen host. ~ is your home folder on that host, not your Mac.",
                    side="right", dx=90, dy=80),
            Callout("id:launcher-folder-list",
                    "Click or press ↓ for recent folders on this host. Type to filter; Local home jumps back to ~ on "
                    "your Mac.", side="left", dy=100),
        ],
    ),
    Shot(
        "checkout-setup",
        checkout_setup,
        ["id:launcher-destination-section"],
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:checkout-folder",
                    "Asked once: default folder for managed checkouts on hosts without their own. Farhelm creates it "
                    "on first use.", side="left"),
            Callout("id:checkout-folder-save",
                    "Saves the default. Change it later in Settings → Checkouts, or override it per host.",
                    side="left", dy=40),
        ],
        max_width=930,
    ),
    Shot(
        "harness-and-model",
        codex,
        ["id:launcher-harness-row", "id:launcher-model-row"],
        park=LAUNCHER_PARK,
        annotations=[
            # In the empty margin right of the launcher: dx keeps the arrows visible, dy keeps the boxes, each taller
            # than its row, from touching.
            Callout("id:launcher-harness",
                    "Choose an agent. The model, effort, and permission options below update for that agent.",
                    side="right", dx=60, dy=-60),
            # Below the controls so the callout leaves the Model, Effort and Permissions row readable.
            Callout("id:launcher-model-row",
                    "Leave blank for the agent's default, type a family name like sol for its latest model, or enter "
                    "any model ID.", side="bottom", dy=50),
        ],
    ),
    Shot(
        "effort-and-permissions",
        codex,
        ["id:launcher-effort-row", "id:launcher-permissions-row"],
        park=LAUNCHER_PARK,
        annotations=[
            # Arrows to the choices themselves rather than the rows' blank space; the boxes share the margin right of
            # the launcher.
            Callout("id:launcher-effort-High", "Reasoning effort. Default leaves it to the agent.",
                    side="right", dx=160, dy=-130),
            Callout("id:launcher-permissions",
                    "Guarded keeps safety checks on. YOLO skips approval prompts so the agent runs freely. Custom "
                    "passes your own flags (treated as YOLO).", side="right", dx=600, dy=120),
        ],
    ),
    Shot(
        "search",
        search_claude,
        ["id:launcher-search", "id:launcher-search-results"],
        # In the staged wide viewport the results are beside the form, leaving its Destination label clear.
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:launcher-search",
                    "Search hosts, agents, models, folders, templates, or recent setups.",
                    side="left"),
            Callout("id:launcher-search-option-agent-6-Claude",
                    "Press Enter to apply the highlighted match. When the field is empty, Enter launches.",
                    side="left", dy=75),
        ],
        max_width=900,
        max_height=520,
    ),
    Shot(
        "search-name",
        search_name,
        ["id:launcher-search", "id:launcher-search-results"],
        park=LAUNCHER_PARK,
        annotations=[
            Callout("id:launcher-search",
                    "Prefix with name: to set the session name even if the word matches an agent.", side="left"),
        ],
        max_width=900,
        max_height=280,
    ),
    Shot(
        "recent-setups",
        recent_setups,
        RECENT_REGIONS,
        park=LAUNCHER_PARK,
        annotations=RECENT_ANNOTATIONS,
        max_width=900,
    ),
    Shot(
        "yolo-confirmation",
        yolo_question,
        ["id:prompt", "id:launcher-launch"],
        park=LAUNCHER_PARK,
        annotations=[
            # Side by side below the answers, clear of the question's text.
            Callout("id:prompt-confirm", "Launch YOLO once. This host will still ask next time.", side="bottom",
                    dx=-40, dy=40),
            # Alternative 0 is Start guarded session instead, which Codex offers; 1 is the host-wide answer.
            Callout("id:prompt-alternative-1", "Launch YOLO and stop asking on this host.", side="bottom",
                    dx=-110, dy=40),
        ],
        max_width=930,
    ),
    Shot(
        "host-menu",
        host_menu,
        # Remove, the last item, too: the panel's own box can end above its last items.
        [f"id:host-row-{{host:{HOST}}}", "id:host-menu", "id:host-menu-remove"],
        park="id:host-count",
        annotations=[
            Callout("id:host-menu-settings",
                    "Open host settings, including YOLO and agent-request permissions.", side="right"),
        ],
    ),
    Shot(
        "host-yolo-setting",
        host_settings,
        ["id:host-settings-sections", "id:host-settings-permissions"],
        # Rest on the section heading so the pointer stays clear of hover reactions across the switches and sidebar.
        park="id:host-settings-heading",
        annotations=[
            Highlight("id:host-yolo-without-asking", pad=4),
            # Push past the dialog's right edge so the callout sits in the right margin and leaves the setting's copy
            # readable.
            Callout("id:host-yolo-without-asking",
                    "On: YOLO launches on this host start without asking. Off: Farhelm asks every time.",
                    side="right", dx=190),
        ],
    ),
]
