# Spec manifests: eight split launcher/* and settings/* children omit gui/src/store from depends

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but eight split `launcher/*` and `settings/*` child manifests omit `gui/src/store` from `depends` (and
`launcher/search` omits `launcher/launch`), leaving those modules unrouted from store foundation rules.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### All eight split launcher/* and settings/* child modules that use operations, UI sessions, drafts, or HelmStore omit crates/gui/farhelm-gui/src/store from depends

Reviewer record `spec-mod-gui/f3` (finding, log line 13); location:
`crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md:3`.

Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (spec-routing manifest omission in
maintainer review tooling; no shipped code is broken) Confidence: confirmed proposed_drop: none possible_cover: none
Caveats: `scripts/spec-for` does not inherit a parent module's `depends` into child modules (verified by running
`spec-for` on `launcher/launch.rs`, `settings/custom_agents.rs`, `settings/recipes.rs`,
`settings/recipes/editor/leaving.rs`, `settings/ntfy.rs`, `settings/tensorlake_key.rs`, `settings/search.rs`,
`settings/containers.rs`, and `settings/credentials.rs`: none route `crates/gui/farhelm-gui/src/store/CONTRACT.md`).
TLDR: Splitting `launcher/` and `settings/` into child spec modules dropped the dependency on
`crates/gui/farhelm-gui/src/store` (the GUI foundation owning `operations.rs`, `session.rs`, `drafts.rs`, and
`store.rs`) from all eight child modules that directly import it, so future edits to those files will not route the 41
UI-session reset, operation-store, draft, and store-caching rules. Details:
`crates/gui/farhelm-gui/src/store/CONTRACT.md` owns `operations.rs`, `session.rs`, `drafts.rs`, `store.rs`, `cache.rs`,
and `local_state.rs` (41 rules governing UI-session reset, operation-store keys/settlement, editor drafts, and
single-copy store redraws). Before commit `9341d19e04200aec635069311525e008c6272875`, both `launcher/CONTRACT.md` and
`settings/CONTRACT.md` listed `crates/gui/farhelm-gui/src/store` in `depends`. None of the 11 newly created child
modules include it, even though 8 of them directly import `store`-owned modules in production code:

1. `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md:3`: `launcher/launch.rs:78-79`,
   `launcher/launch/wake.rs:23-24`, `launcher/view/yolo_question.rs:45,47`, and `launcher/view/hook_question.rs:17,19`
   import `crate::operations` and `crate::session`.
2. `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md:3`: `settings/containers.rs:66` imports
   `crate::session::{self, ObservingCurrent}`.
3. `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md:3`: `settings/credentials.rs:67` and
   `settings/credentials/editor.rs:23,26-27` import `crate::drafts::DraftInput`, `crate::operations`, and
   `crate::session`.
4. `crates/gui/farhelm-gui/src/settings/custom_agents/CONTRACT.md:3`: `settings/custom_agents.rs:30,32` imports
   `crate::operations`, `crate::session`, and `crate::store::HelmStore`.
5. `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md:3`: `settings/ntfy.rs:74,76` imports
   `crate::drafts::{self, Draft}` and `crate::operations`.
6. `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md:3`: `settings/recipes.rs:101-102`,
   `settings/recipes/editor.rs:64,66`, `settings/recipes/places.rs:60-61`, and
   `settings/recipes/editor/leaving.rs:55,57` import `crate::operations` and `crate::session`.
7. `crates/gui/farhelm-gui/src/settings/search/CONTRACT.md:3`: `settings/search.rs:31` imports `crate::session`.
8. `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md:3`: `settings/tensorlake.rs:41,43`,
   `settings/tensorlake_key.rs:44,46-47`, and `settings/tensorlake_sandboxes.rs:72` import `crate::drafts`,
   `crate::operations`, and `crate::session`. Additionally, in
   `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md:3`, `launcher/view/search.rs:74` directly imports
   `crate::launcher::request::capitalized` (owned by `launcher/launch`, alongside `crate::launcher::recents::*` at
   `view/search.rs:70` and `view/search/start.rs:31` noted in `l1`), omitting
   `crates/gui/farhelm-gui/src/launcher/launch` from `depends`. Verification: Run `python3 -B scripts/spec-for` on any
   of the files listed above and observe `crates/gui/farhelm-gui/src/store/CONTRACT.md` is absent from both
   `MUST READ IN FULL` and `MUST SCAN IN FULL`. Fix: Add `"crates/gui/farhelm-gui/src/store"` to `depends` in those
   eight child manifests, and add `"crates/gui/farhelm-gui/src/launcher/launch"` to `depends` in
   `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/f3` (finding), group `spec-mod-gui`, findings log line 13
