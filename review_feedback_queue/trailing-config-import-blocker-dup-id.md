# Duplicate ElementId in import blocker list panics debug builds and drops a11y nodes in release builds

Reviewed commit: 4f0df7b5a531df4295bfd7bdafb8029bcad16cee

## TLDR

When two environment hosts (sandboxes or containers) or two busy hosts share the same display name/alias, opening the
configuration import confirmation can crash debug builds with an accessibility panic and silently hides duplicate
blocker lines from screen readers in release builds.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Duplicate ElementId in import blocker list panics debug builds and drops a11y nodes in release builds

Reviewer record `config-bundle-gui/l1` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/settings/transfer.rs:1041`.

Reviewed commit: 4f0df7b5a531df4295bfd7bdafb8029bcad16cee Suggested bucket: other (note: panics in debug builds with
accessibility active and silently drops a warning from assistive technology in release builds, violating R-R6TZG; no
direct security or data-loss route) Confidence: confirmed proposed_drop: none possible_cover: none TLDR: When two
environment hosts (sandboxes or containers) or two busy hosts share the same display name/alias, opening the
configuration import confirmation can crash debug builds with an accessibility panic and silently hides duplicate
blocker lines from screen readers in release builds. Details: At eb65f30ac97ace103892d916d4adaabb1ef9858b,
crates/gui/farhelm-gui/src/settings/transfer.rs:1041-1064 (`blocker_line`) builds each blocker's `HostSentence`
`ElementId` as `ElementId::Name(format!("settings-import-blocker-{key}").into())`, where `key` is
`environment-host:{name}`, `recipe:{recipe}`, or `busy:{what}`. On the helm side, `destination_blockers`
(crates/farhelm-helm/src/store/config_bundle.rs:2548-2556) emits one `ConfigImportBlocker::EnvironmentHost { name }` per
environment host row using `crate::aggregate::host_display_name(kind, destination, alias)`, and `busy_host`
(crates/farhelm-helm/src/config_routes.rs:603-613) likewise formats `Busy { what }` using `host_display_name`. The
`hosts.alias` column has no uniqueness constraint (crates/farhelm-helm/src/store.rs:3364), and two containers or
sandboxes (or two busy hosts) can share the same alias/display name. `HostSentence::render`
(crates/gui/farhelm-gui/src/host_text.rs:988-995) creates a `div().id(self.id).role(Role::Label)` under the shared
`settings-import-blockers` parent. When two sibling `HostSentence` nodes have the same `ElementId`, they compute the
same `GlobalElementId` and `accesskit_node_id()`. In `vendor/gpui-pre/src/window/a11y.rs:414-420`,
`A11yNodeBuilder::can_push` hits `debug_assert!(false, "Duplicate a11y node id: ...")` in debug builds (panicking) and
returns `false` in release builds (silently discarding the second blocker line from the accessibility tree, violating
R-R6TZG). How to verify: construct an inspection with two `ConfigImportBlocker::EnvironmentHost { name: "dev".into() }`
entries in a GPUI test with a11y active (or open the import prompt with two same-alias sandboxes/containers). Fix:
disambiguate repeated `(variant, text)` keys with an occurrence suffix (e.g. tracking per-key counts in
`ImportSummary::render` so the first keeps `key` and subsequent duplicates use `{key}#{n}`, preserving R-SAMRN's
domain-keyed IDs without colliding) or include a unique host ID on `ConfigImportBlocker`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-gui/l1` (finding), group `config-bundle-gui`, findings log line 5
