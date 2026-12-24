# Moving a configuration between two unreleased builds gives no different-version warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises a blunt warning before importing a file from a different build. Builds that were not published as
releases all carry the same version, so moving a configuration between two of them gives no warning, even when the file
has to be converted to a newer format first.

## Details

Bucket: `other`. Only unreleased builds, or a file edited to claim this version, are affected, and all validation still
runs.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-CC2S1 and R-YQD2C speak of another Farhelm version, which could be read as the version
string alone; neither says builds with the same string but another schema are exempt.
(CONTRACT/durability-and-upgrades.md R-CC2S1)

Location: `crates/farhelm-helm/src/store/config_bundle.rs:867`.

`apply_config_bundle_as` compares manifest.farhelm_version with this build's (`config_bundle.rs:867`), the route does
the same (`crates/farhelm-helm/src/config_routes.rs:317-326`), and the app uses `version_matches`
(`crates/farhelm-proto/src/gui_api/config_bundle.rs:154-156`). The workspace version is 0.0.0-unreleased
(`Cargo.toml:91`), and `scripts/devbuild-mac.sh:12` says its builds read 0.0.0-unreleased too, so all of them match each
other. `load_bundle` does know that the file came from another build when manifest.schema_version is below
`SCHEMA_VERSION`, and migrates the copy (1613-1620) without that reaching the question. R-CC2S1: 'an accepted older file
is migrated forward', where accepted means the user accepted the warning. Published releases have distinct versions and
are unaffected.

Fix: treat a schema version other than this build's as a mismatch in the store, the route and `version_matches`; the
inspection already carries `schema_version`.

Confidence: confirmed from source; not executed.

Possible cover: R-CC2S1 and R-YQD2C speak of another Farhelm version, which a reader could take to mean the string
alone.
