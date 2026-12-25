+++
summary = "The shared preferences singleton behind a sparse per-field patch, its field semantics (unset vs null vs value), helm-written fields, ranges refused not clamped, the what's-new record, visit history."
depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/store","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch"]
implements = ["settings-and-preferences","session-view","launch-agent-options","templates-quick-launch","destructive-consent","terminal-links","open-url-and-tunnels","file-links","hosts-provisioning","terminal-core","app-updates","feedback-announcements-help","desktop-chrome-and-ui","agent-integration","notifications-alerts","agent-cli-launch","session-identity"]
implements_rules = ["R-AM9XZ","R-655AB","R-AM5N4","R-CTAZT","R-PPJJJ"]

[[owns]]
path = "crates/farhelm-helm/src/preferences.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "The field summaries together exceed the 2.5 KB summary cap for a module CONTRACT."
+++

# Shared preferences

What clients and the rest of the helm may rely on from the shared preferences row and its routes
(`crates/farhelm-helm/src/preferences.rs`; the row itself is stored by the helm store). Each preference's product
meaning is in the part of the feature it belongs to; this file holds how the row is shared, written and read, and each
field's stored semantics. A field's default, validation or migration that changes a feature's behavior concerns that
feature's part too.

## Summary

**The row and its writes**

- R-0SDB4: Shared GUI preferences are one singleton `preferences` row in `helm.db` behind device-authenticated
  `GET`/`PUT /api/preferences`; nothing is kept per client.
- R-ZV6NH: A preferences write is a sparse per-field patch: an absent field is untouched and an explicit `null` clears
  it, so concurrent writers of different fields do not clobber each other.
- R-183AG: The helm writes the remembered permission field and the wrapper-prefix map for built-in agents after a
  successful user agent launch; no client PUTs them.
- R-XNSEJ: After decoding, unknown appearance words and out-of-range widths, text sizes or idle auto-suspend timeouts
  get HTTP 400. Live reads treat these values as unset. Bundle loading refuses an invalid idle timeout. Never clamp.

**Session list and selection**

- R-X6DX6: The session-list sort is stored as the bare `?sort=` word, validated at write; a client reads an absent or
  unknown word as `activity`.
- R-ZRV3J: The remembered selection is a full entry-bound session reference, so it cannot follow a removed host's bare
  session ID to another entry.
- R-093R3: New `last_selected` writes require full-reference syntax but may name stale references; null and sparse
  updates keep their meanings.
- R-FVEH4: `visit_history` holds at most 32 full session references, newest first, no duplicates, updated with each
  non-null `last_selected` write in one transaction; a null `last_selected` clears it too; clients cannot PUT it.

**Feature fields**

- R-563PC: The shared idle auto-suspend timeout for billed environments defaults to 30 minutes. Zero disables it.
  Explicit durations are 5 through 1440 minutes. The choice travels in configuration bundles.
- R-XVKZJ: Nullable `terminal_link_click` decides who handles a click on a terminal web link: `intercept` (default),
  `both`, or `program`; file downloads and agent URL forwarding ignore it.
- R-FG5PA: `template_shortcuts` is a JSON map from one ASCII digit to one valid template name, initially empty; each
  template holds at most one key.
- R-87X6Q: A preferences write that carries `template_shortcuts` replaces the whole map, so concurrent writers can lose
  an edit to that same map; this is accepted.
- R-KG4WS: Both template-deletion paths clear matching key bindings and the quick-launch mark inside the deletion
  transaction; restoring the template does not restore them.
- R-RQ0T4: `name_session_on_quick_launch`: unset or true enables quick-launch naming, only false disables; null restores
  the default and omission keeps the stored choice.
- R-WP06H: `color_terminal_frames`: unset and false leave frames uncolored on fresh and upgraded helms; null restores
  off; omission keeps the stored choice.
- R-5KF5P: Each accepted user launch of a built-in agent sets or clears its agent type's `remembered_wrapper_prefixes`
  entry in the launch-recording transaction; custom agents keep theirs on the catalog row (R-1V5XT); agent-origin
  launches, command launches and Replace answers that copy a listed session leave the map alone.
- R-4ZP04: Seven nullable preference columns hold the former per-device settings, unset by default with fixed defaults
  (columns, ranges and defaults in detail).
- R-BJJ4N: The SSH question sound has its own nullable `sound_ssh_sign_in` boolean; unset means on.
- R-D864S: PUT rejects invalid voice fields (R-TQJ0F) without checking mic presence. Invalid stored fields read as unset
  independently. Only the shortcut and preamble travel (R-BP6YV).

**Upgrade highlights**

- R-XN6RH: Upgrade highlights are on unless `show_whats_new` is exactly false.
- R-RSZHH: `last_whats_new_release` is a SemVer string that a dismissal only advances, under the patch-merging write
  lock; a delayed dismissal from an older build cannot roll it back, and an explicit `null` still clears it.
- R-A7Q87: A new release-build database seeds the highlights record with its creation version; a database upgraded from
  before the record leaves it unset so the client can offer highlights for the running release once.
- R-D6BKX: Closing What's new updates only the record; Don't show again adds the opt-out to the same patch; Settings
  writes the running release with a toggle.

## Rules

### R-0SDB4: One shared row

Beyond R-6R5W6 (no client keeps its own copy of shared preferences): the `Preferences` type in
`farhelm_proto::ui_channel` lists the row's fields. The routes are device-authenticated like every other route, and one
answer is shared by every client.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::the_preference_routes_read_and_merge_one_shared_row

### R-ZV6NH: Sparse per-field writes

enforced_by: test:crates/farhelm-helm/src/store.rs::the_preference_row_merges_per_field_and_null_clears,
test:crates/farhelm-helm/src/preferences.rs::the_preference_routes_read_and_merge_one_shared_row

### R-183AG: Helm-written fields

Beyond R-XTM9M (the last wrapper prefix of a successful user agent launch is remembered per agent type): no client PUTs
these fields. The route still validates and accepts a `remembered_permissions` word a client sends, so for that field
this is a rule on clients; the wrapper-prefix map is not part of the patch.

Why: remembered permissions describe accepted launches rather than one client's claim.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_successful_structured_launch_remembers_its_permissions_choice,
test:crates/farhelm-helm/src/sessions_tests.rs::remembered_defaults_follow_the_submitted_launch_not_the_reply, review

### R-XNSEJ: Refused, not clamped

The appearance, width and size fields (R-4ZP04) and `idle_auto_suspend_minutes` (R-563PC) have no database CHECK. The
live read treats a stored value outside the route's range as unset. Loading a configuration bundle checks the raw idle
timeout and refuses the bundle for an invalid value.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::former_device_settings_are_sparse_validated_preferences,
test:crates/farhelm-helm/src/preferences.rs::idle_timeout_is_sparse_validated_and_announced,
test:crates/farhelm-helm/src/store/config_bundle.rs::invalid_idle_timeout_refuses_the_bundle, review

### R-X6DX6: The stored sort word

Why: the row outlives the build that validated it.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::the_preference_routes_read_and_merge_one_shared_row, review

### R-ZRV3J: Entry-bound selection

The reference's entry UUID is what keeps the selection on its own host entry.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::selection_requires_full_syntax_but_allows_stale_references,
review

### R-093R3: Selection writes

enforced_by: test:crates/farhelm-helm/src/preferences.rs::selection_requires_full_syntax_but_allows_stale_references

### R-FVEH4: Visit history

Beyond R-M95F6 (the helm keeps the 32 most recent distinct visits): each non-null `last_selected` write prepends its
reference, removes its previous occurrence and caps the list, in the same database transaction as the sparse preference
write. A null `last_selected` clears both the selection and the visits; omission changes neither. Deleted references
remain until later visits age them out.

enforced_by: test:crates/farhelm-helm/src/store.rs::selection_visits_prepend_deduplicate_cap_and_persist,
test:crates/farhelm-helm/src/preferences.rs::selection_requires_full_syntax_but_allows_stale_references

### R-563PC: Idle auto-suspend timeout

`preferences.idle_auto_suspend_minutes` starts unset on both fresh and upgraded helms. Omitting it in a patch preserves
the current choice. An explicit null restores the default. A committed edit bumps the fleet feed even if the client
disconnects before reading the reply. The setting is portable. The time and cause of a particular suspension stay with
that installation.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::idle_timeout_is_sparse_validated_and_announced,
test:crates/farhelm-helm/src/store.rs::schema_113_preserves_the_timestamp_without_guessing_a_cause,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_keeps_per_install_preferences_and_resets_tunnel_consent,
review

### R-XVKZJ: Terminal web-link clicks

Beyond R-4B7DD (program-initiated URL forwarding is independent of the link click settings): `both` keeps Farhelm's
activation plus the program's mouse reporting; `program` turns Farhelm's web activation off.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::terminal_link_click_validates_and_clears_independently,
test:crates/farhelm-helm/src/store.rs::terminal_link_click_migration_and_sparse_round_trip, review

### R-FG5PA: Template number keys

Beyond R-W02KS (a template has at most one key and each key at most one template): names need not exist at write time,
just as the quick-launch mark may be stale.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::template_shortcuts_validate_replace_and_clear,
test:crates/farhelm-helm/src/store.rs::schema_50_adds_durable_template_shortcuts

### R-87X6Q: Number keys are one map

enforced_by: test:crates/farhelm-helm/src/preferences.rs::template_shortcuts_validate_replace_and_clear,
test:crates/farhelm-helm/src/store.rs::schema_50_adds_durable_template_shortcuts

### R-KG4WS: Deleting a template clears its shortcuts

Beyond R-XXCZZ (template deletion clears its bindings through the shared delete path).

enforced_by: test:crates/farhelm-helm/src/store.rs::template_shortcuts_follow_both_delete_paths_not_undo,
test:crates/farhelm-helm/src/store.rs::quick_launch_mark_follows_template_deletion_not_undo

### R-RQ0T4: Quick-launch naming

Beyond R-6NG9A (naming is on by default, even when the helm never stored a choice). Helms older than the step that added
the column (helm schema 56) refuse the database.

Why: so upgraded helms have the same default as fresh ones.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::quick_launch_naming_is_a_sparse_boolean_preference,
test:crates/farhelm-helm/src/store.rs::quick_launch_naming_migration_and_sparse_round_trip

### R-WP06H: Terminal frame color

Beyond R-64VZZ (Color terminal frames by host starts off). Helms older than the step that added the column (helm schema
59) refuse the database.

enforced_by: test:crates/farhelm-helm/src/store.rs::terminal_frame_color_migration_and_sparse_round_trip

### R-5KF5P: Remembered wrapper prefixes

Beyond R-TN5FC (agent-origin launches, command launches and Replace answers that copy a listed session do not change the
remembered prefix): the map starts empty on upgrade, and an admitted built-in user agent launch without a prefix removes
its agent type's entry. Helms older than the step that added it (helm schema 60) refuse the database.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_60_adds_empty_wrapper_memory_without_losing_preferences,
test:crates/farhelm-helm/src/sessions_tests.rs::remembered_defaults_follow_the_submitted_launch_not_the_reply, review

### R-4ZP04: The former per-device settings

Beyond R-629FX (the sidebar width's meaning is independent of rail expansion):

| Column                            | Values                                                                                  | Unset means      |
| --------------------------------- | --------------------------------------------------------------------------------------- | ---------------- |
| `appearance`                      | `system`, `dark` or `light`                                                             | System           |
| `sidebar_width`                   | the sidebar's resize width in whole logical pixels, 296 to 656, collapsed rail included | 396              |
| `host_rail_open`                  | boolean                                                                                 | a collapsed rail |
| `sound_waiting`, `sound_approval` | boolean                                                                                 | on               |
| `sound_turn_finished`             | boolean                                                                                 | off              |
| `terminal_text_size`              | points, 9 to 28                                                                         | 14               |

Helms older than the step that added them (helm schema 85) refuse the database.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::former_device_settings_are_sparse_validated_preferences,
test:crates/farhelm-helm/src/store.rs::schema_85_adds_unset_former_device_settings_and_keeps_every_preference, review

### R-BJJ4N: The SSH question sound

Beyond R-XJ4F9 (the sound switches are shared helm preferences).

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_90_adds_an_unset_ssh_sign_in_sound, review

### R-D864S: Voice dictation preferences

Upgrade adds three unset nullable text columns. Older helms refuse the upgraded `helm.db`. PUT applies R-ZV6NH and
rejects invalid values on every OS (R-TQJ0F). Invalid stored values read as unset.

- `voice_shortcut` defaults to Right Option on macOS. Reject bare printable keys and fixed Farhelm shortcuts.
- `voice_preamble` defaults to the built-in prompt. Allow up to 2,000 ASCII letters, digits, spaces and
  `. , : ; ! ? ' " - _ ( ) /` in total, including at least one non-space.
- `voice_input_device_uid` defaults to system input. Accept a nonempty CoreAudio UID up to 512 bytes without control
  characters. Never check device presence, so unplugging the mic keeps the pin.

enforced_by: test:crates/farhelm-helm/src/preferences.rs::voice_preferences_validate_and_clear_independently,
test:crates/farhelm-helm/src/store.rs::schema_114_adds_unset_voice_preferences,
test:crates/farhelm-helm/src/store.rs::invalid_voice_preferences_read_as_unset, review

### R-XN6RH: The highlights opt-out

The highlights choice and the record of the last build whose highlights were shown or skipped live in the preferences
row.

enforced_by: review

### R-RSZHH: The highlights record only advances

enforced_by: test:crates/farhelm-helm/src/preferences.rs::upgrade_notes_preferences_merge_without_rolling_back

### R-A7Q87: Seeding the highlights record

The record seeded here is R-KPTXP's: the last release whose highlights were shown or skipped.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_94_seeds_upgrade_notes_on_creation_only

### R-D6BKX: What each dismissal writes

Beyond R-E34JP (Don't show again also turns highlights off): Settings writes the running release alongside its toggle so
an app can skip its current notes even before a lookup succeeds.

enforced_by: test:crates/gui/farhelm-gui/src/whats_new/tests.rs::announcements_precede_upgrade_highlights,
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_failed_check_can_retry_and_all_dismissals_record_the_release,
review
