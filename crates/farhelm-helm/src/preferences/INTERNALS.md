# Shared preferences: internals

This file covers which retired fields must stay in the preferences row, what each schema step may do to existing data
and how configuration bundles handle voice preferences. The steps run in the helm store's migration ladder.

## Summary

**Retired fields**

- R-7TNHT: The `remembered_workspace_trust` column remains for upgrade compatibility but is neither read nor written.
- R-VC9S9: `welcome_seen` stays in the column and wire field but the app neither reads nor writes it.

**Schema steps**

- R-EQ2GR: Older helms refuse helm schema 50 (template number keys).
- R-52KCK: The step that added the former per-device settings leaves every one unset and copies nothing from the old
  app's per-device storage; the settings start at their defaults.
- R-V3GXH: Migration adds an empty visit list without inventing visits from a retained legacy selection; the next
  selection write establishes the history-head invariant.
- R-XKYDT: The step that qualified `last_selected` (helm schema 64) keeps a bare value only when exactly one raw cached
  membership and a representable suffix qualify it, and clears it otherwise; spelling never supplies provenance.
- R-65KQ9: A version-only synthetic rewind may clear an already-qualified `last_selected` rather than guess.

**Export & import**

- R-BP6YV: Export carries the effective voice shortcut and preamble. Inspection and import reject invalid voice settings
  or any non-NULL microphone UID without quoting values. Import keeps the local microphone pin.

## Rules

### R-7TNHT: The retired workspace-trust column

Older clients may still send the field; the patch accepts it and changes nothing.

enforced_by: test:crates/farhelm-helm/src/store.rs::workspace_trust_memory_is_inert_for_all_admitted_launches,
test:crates/farhelm-helm/src/checkout_config.rs::agent_trust_schema_upgrade_persists_and_tolerates_rewound_fixtures

### R-VC9S9: The retired welcome field

Why: so moving Welcome to the empty pane needed no database migration or protocol change.

enforced_by: review

### R-EQ2GR: Template number keys are a one-way step

The test pins the current helm's refusal of a schema newer than its own; that a helm from before schema 50 refuses it is
review.

enforced_by: test:crates/farhelm-helm/src/store.rs::open_refuses_an_unrecognized_schema_version, review

### R-52KCK: Former per-device settings start at their defaults

The step is helm schema 85; the columns and their defaults are R-4ZP04.

enforced_by:
test:crates/farhelm-helm/src/store.rs::schema_85_adds_unset_former_device_settings_and_keeps_every_preference

### R-V3GXH: Visit history starts empty

Beyond R-M95F6 (the helm keeps the 32 most recent distinct visits): the invariant is that the history's head equals the
last selection. Helms older than the step that added the list (helm schema 66) refuse the database. R-FK99M says how the
retained legacy selection counts until then.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_66_starts_empty_visits_and_preserves_legacy_preferences

### R-XKYDT: Qualifying the legacy selection

The step ran alongside the public ID switch. Every old value is treated as bare, including text that happens to parse as
a full ID. Exactly one raw cached membership and a representable suffix qualify it with that entry's UUID; unowned,
ambiguous or unrepresentable values clear.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_64_qualifies_only_uniquely_owned_representable_selection

### R-65KQ9: A rewind may clear the selection

A version-only synthetic rewind re-runs the step over a database whose selection is already qualified.

enforced_by: review

### R-BP6YV: Voice preferences in a configuration bundle

The bundle classification (R-3F6RH) carries the shortcut and preamble (`Column::Carried`). Export treats invalid stored
values as unset, just as the live helm does (R-D864S), so the same build can import the bundle. Inspection and import
use the same checks as PUT with fixed refusals that never quote a bundle value (R-XQSR9). Export writes NULL for the
device UID (`Column::Reset("NULL")`, R-YDKKK). A non-NULL UID in a bundle is invalid. Import keeps the receiving helm's
pin (R-YQD2C).

enforced_by: test:crates/farhelm-helm/src/store/config_bundle.rs::export_carries_effective_voice_preferences,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_keeps_per_install_preferences_and_resets_tunnel_consent,
test:crates/farhelm-helm/src/store/config_bundle.rs::refusals_never_echo_bundle_values, review
