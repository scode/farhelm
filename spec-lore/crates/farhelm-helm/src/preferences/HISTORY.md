# History: crates/farhelm-helm/src/preferences

Read before changing or removing a cited rule; nothing here is a current rule.

## Provenance

- 2026-12-30 (R-PD0XZ): The maintainer chose one helm-wide opt-in for Claude (Farhelm), independent of folder trust and
  disabled even for existing Claude users.

- undated (R-0SDB4, R-ZV6NH, R-183AG, R-X6DX6, R-ZRV3J): the shared-preference rules lived in the Dioxus GUI's section
  until that app was deleted in the GPUI migration; they describe the helm, which still enforces them, and the old
  client-side mechanics around them went with the Dioxus app; source: I0470.1.

## Decisions

- 2026-11-13 (R-52KCK, R-4ZP04): the maintainer decided that the seven settings the old app kept per device become
  ordinary shared preferences with the new desktop app and start at their defaults: the migration leaves every column
  unset and copies nothing from the old app's per-device storage; source: I0489.2.

## Schema changelog

- undated (R-7TNHT): helm schema 30 added the nullable `remembered_workspace_trust` column, since retired; source:
  I0503.1.
- undated (R-XVKZJ): helm schema 46 added the nullable `terminal_link_click` preference; source: I0472.1.
- undated (R-FG5PA, R-87X6Q, R-KG4WS, R-EQ2GR): helm schema 50 added `template_shortcuts`; source: I0473.1.
- undated (R-VC9S9): helm schema 51 added `welcome_seen` to the shared preferences for the old startup card; Welcome
  later moved to the empty pane; source: I0474.2.
- undated (R-RQ0T4): helm schema 56 added nullable `preferences.name_session_on_quick_launch`; source: I0476.1.
- undated (R-WP06H): helm schema 59 added nullable `preferences.color_terminal_frames`; source: I0477.1.
- undated (R-5KF5P): helm schema 60 added `preferences.remembered_wrapper_prefixes`, an empty JSON map on upgrade;
  source: I0478.1.
- undated (R-XKYDT, R-093R3, R-65KQ9): helm schema 64 migrated `preferences.last_selected` alongside the public ID
  switch; source: I0561.1.
- undated (R-FVEH4, R-V3GXH): helm schema 66 added `preferences.visit_history`; source: I0480.1.
- undated (R-FK99M, R-V3GXH): the shared visit-history migration started existing installations with no visits, while
  retaining their legacy last selection; the new history column followed the normal one-way schema migration; source:
  P0712.1.
- undated (R-4ZP04, R-52KCK, R-XNSEJ): helm schema 85 added seven nullable preference columns for the settings the old
  app kept per device; source: I0489.1.
