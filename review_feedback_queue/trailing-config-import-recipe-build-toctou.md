# Recipe build/rebuild admission TOCTOU across configuration import can build with pre-import recipe and revoked API key

Reviewed commit: 6c1f41d8b10806eb9025fe2b21f57fde02d01420

## TLDR

Starting a recipe build or rebuild right as a configuration import runs can slip past the import's recipe barrier and
execute with the old (replaced or cleared) Tensorlake API key and old recipe definition, potentially creating a billed
sandbox under the old account or recording stale images onto a newly imported recipe of the same name.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Recipe build/rebuild admission TOCTOU across configuration import can build with pre-import recipe and revoked API key

Reviewer record `config-bundle-http/f2` (finding, log line 2); location:
`crates/farhelm-helm/src/tensorlake/build.rs:1165`.

Reviewed commit: 6c1f41d8b10806eb9025fe2b21f57fde02d01420 Suggested bucket: highest (uncertain: could be high or other —
the race window is narrow and does not leak secrets or delete user sessions, but it can execute billed provider work
with a Tensorlake API key that a trust-revoking configuration import just cleared/replaced and attach stale artifacts to
the newly imported recipe) Confidence: confirmed proposed_drop: none possible_cover: none TLDR: Starting a recipe build
or rebuild right as a configuration import runs can slip past the import's recipe barrier and execute with the old
(replaced or cleared) Tensorlake API key and old recipe definition, potentially creating a billed sandbox under the old
account or recording stale images onto a newly imported recipe of the same name. Details: In
`crates/farhelm-helm/src/tensorlake/build.rs` (lines 455, 1071-1085, 1137-1167 at
`eb65f30ac97ace103892d916d4adaabb1ef9858b`), `RecipeBuilds::admit_config_import` relies on a transient
`registry.importing: bool` flag that is only `true` while `import_bundle` holds `ConfigImportAdmission`
(`crates/farhelm-helm/src/config_routes.rs:398-456`). However, `RecipeBuilds::start_definition` reads the recipe row
(`self.store.tensorlake_recipe_row(name)` at line 1137), the Tensorlake API key (`self.api_key()` at line 1147), and SSH
access (`self.ssh_access()` at line 1152) BEFORE acquiring `self.registry()` and checking `if registry.importing` (line
1165). Similarly, `Podman::rebuild_recipe` (`crates/farhelm-helm/src/environment/podman.rs:1241-1263`) reads the recipe
row from SQLite at line 1241 before calling `self.0.builds.start_podman(...)` which checks `!registry.importing` at
`crates/farhelm-helm/src/tensorlake/build.rs:807`. In shipped code, Settings does not hold `forms_busy` for recipe
Build/Rebuild (`crates/gui/farhelm-gui/src/settings/editing.rs:1089-1091`), and `POST /api/config/import` travels over
plain HTTP separately from the UI channel. If a configuration import starts, commits, and drops `ConfigImportAdmission`
while `start_definition` or `Podman::rebuild_recipe` is suspended between its store/file reads and locking
`self.registry()`, `admit_config_import()` sees `busy_recipes()` empty (the job is not registered yet), replaces the
recipes and Tensorlake API key, and clears `importing = false`; the build caller then acquires `self.registry()`, sees
`importing == false`, and spawns the build with the pre-import recipe definition and pre-import (now cleared or
replaced) Tensorlake API key. If the imported bundle has a recipe of the same name, the stale build writes its
builder/snapshot or Podman image records into the newly imported recipe's `state_json`; if the recipe was deleted by the
import, a Tensorlake build still bills a sandbox whose state write then fails, leaving an unowned builder sandbox.
(Caveat: the window spans local DB/SSH-key reads vs a full import transaction, so it requires tight timing.) Fix: add a
monotonic `import_generation: u64` (or `epoch`) inside `Registry` that increments on commit (inside
`ConfigImportAdmission::clear_unrecorded_failures` or a dedicated `mark_committed` method), capture the generation under
`self.registry()` BEFORE reading the recipe and API key in `start_definition`, `start_preparation`, and
`Podman::rebuild_recipe`, and reject admission with `ConfigImport` if
`registry.importing || registry.import_generation != started_generation` when registering the job. Verify with a unit
test that pauses `start_definition` / `Podman::rebuild_recipe` between its store read and `start_podman`/`registry()`
lock while a config import commits and finishes.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-http/f2` (finding), group `config-bundle-http`, findings log line 2
