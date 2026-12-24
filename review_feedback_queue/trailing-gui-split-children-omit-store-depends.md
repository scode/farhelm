# Spec manifest: settings/containers omits gui/src/store from depends

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md` omits
`crates/gui/farhelm-gui/src/store` from `depends`, leaving that module unrouted from store foundation rules.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

The review found the same omission in eight split `launcher/*` and `settings/*` children, and `launcher/launch` missing
from `launcher/search`. The others have been fixed since, so this entry was narrowed on 2026-12-24 to the one that
remains.

`crates/gui/farhelm-gui/src/store/CONTRACT.md` owns `operations.rs`, `session.rs`, `drafts.rs` and `store.rs`.
`crates/gui/farhelm-gui/src/settings/containers.rs` imports `crate::session` and uses `crate::operations`, and
`scripts/spec-for` does not inherit a parent module's `depends`. So a change to that file does not route the store's
rules on UI-session resets and operations.

Verification: run `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/settings/containers.rs` and observe that
`crates/gui/farhelm-gui/src/store/CONTRACT.md` is in neither `MUST READ IN FULL` nor `MUST SCAN IN FULL`.

Fix: add `"crates/gui/farhelm-gui/src/store"` to `depends` in
`crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/f3` (finding), group `spec-mod-gui`, findings log line 13
