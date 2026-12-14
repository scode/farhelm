# Spec manifests: splitting settings/ dropped security, feedback, and tensorlake routing

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but splitting `settings/` into child spec modules dropped `security`, `feedback-announcements-help`, and
`tensorlake` routing across four settings manifests.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Splitting settings/ dropped security, feedback-announcements-help, and tensorlake routing from settings, settings/ntfy, settings/credentials, and settings/recipes

Reviewer record `spec-mod-gui/l3` (finding, log line 10); location: `crates/gui/farhelm-gui/src/settings/CONTRACT.md:1`.

Closing lead l3 after verifying `scripts/spec-for` routing and source code across `settings/` and all 7 child modules.
Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (no shipped code is broken and
immediate harm is confined to maintainer spec-routing coverage during future reviews; note that dropping `security` from
`settings/ntfy` and `settings` means future edits to ntfy security disclosures/HTTP URLs or What's new/announcements
controls will not automatically route `CONTRACT/security.md`) Confidence: confirmed proposed_drop: none possible_cover:
none Caveats: `scripts/spec-for` does not inherit parent `implements` into child modules (verified on
`settings/ntfy.rs`, `settings/choices.rs`, `settings/credentials.rs`, and `settings/recipes.rs`). TLDR: Splitting
`settings/` into child spec modules dropped required product-part and sibling-module edges: editing ntfy settings no
longer routes `CONTRACT/security.md` (which requires the blocked-alert disclosure there), editing Settings'
announcements/What's new switches no longer routes `CONTRACT/feedback-announcements-help.md` or `CONTRACT/security.md`,
and editing Credentials or Recipes no longer routes `settings/tensorlake` or `CONTRACT/tensorlake-hosts.md`. Details: In
commit `9341d19e04200aec635069311525e008c6272875`, four manifests in `crates/gui/farhelm-gui/src/settings/`
under-declare parts or dependencies that their owned source files implement:

1. `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md:5`: `implements` omits `security`. `settings/ntfy.rs:93-99`
   explicitly implements `CONTRACT/security.md` `R-TJ3KT` (which mandates that "the Notifications section of Settings"
   disclose that blocked alerts carry agent-written text) and `R-NBT3T` (plain-HTTP ntfy server URLs in Settings).
   Verified `spec-for crates/gui/farhelm-gui/src/settings/ntfy.rs` does not route `CONTRACT/security.md`.
2. `crates/gui/farhelm-gui/src/settings/CONTRACT.md:6`: removed `feedback-announcements-help` and `security` from
   `implements`. However, parent-owned `settings/choices.rs:152-153,180-181,248,275,303,419,499-500` and
   `settings.rs:1370` still implement `Choice::CheckAnnouncements` (`CONTRACT/feedback-announcements-help.md` `R-5T6FG`,
   `R-RASPD`, `R-CFCNH`; `CONTRACT/security.md` `R-1E8H3`) and `Choice::ShowWhatsNew` (`CONTRACT/security.md` `R-8YYQY`,
   `R-VYXY7`), and `settings/choices.rs:672` / `environment_ui.rs:452,784,836,1026` implement `HostText` escaping
   (`CONTRACT/security.md` `R-07RYQ`). Verified `spec-for crates/gui/farhelm-gui/src/settings/choices.rs` routes neither
   `CONTRACT/feedback-announcements-help.md` nor `CONTRACT/security.md` (commit `9341d19e0` kept
   `feedback-announcements-help` only on `settings/search/CONTRACT.md`).
3. `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md:3-5`:
   `settings/credentials.rs:61,301,308-310,372-373,658-659` directly imports `super::tensorlake_key::TensorlakeKey`
   (owned by `settings/tensorlake`) and embeds the Tensorlake API key form in Settings → Credentials, yet
   `settings/credentials/CONTRACT.md` omits `crates/gui/farhelm-gui/src/settings/tensorlake` from `depends`,
   `crates/farhelm-helm/src/tensorlake` from `wire_depends`, and `tensorlake-hosts` from `implements`.
4. `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md:3-5`: `settings/recipes.rs:93,135,567,594` directly imports
   `super::tensorlake_key::TensorlakeAccount` and uses `Place::TensorlakeAccount` (and `wire_depends` already lists
   `crates/farhelm-helm/src/tensorlake`), and `settings/recipes/draft.rs` / `editor.rs` configure recipe tunnels
   (`CONTRACT/security.md` `R-DP4DG`) and render `HostText` (`R-07RYQ`), yet `settings/recipes/CONTRACT.md` omits
   `crates/gui/farhelm-gui/src/settings/tensorlake` from `depends` and omits `tensorlake-hosts` and `security` from
   `implements`. Verification: Run `python3 -B scripts/spec-for` on `settings/ntfy.rs`, `settings/choices.rs`,
   `settings/credentials.rs`, and `settings/recipes.rs`. Fix: Restore `security` and `feedback-announcements-help` in
   `settings/CONTRACT.md`, add `security` to `settings/ntfy/CONTRACT.md` and `settings/recipes/CONTRACT.md`, and add
   `crates/gui/farhelm-gui/src/settings/tensorlake` (plus `tensorlake-hosts` and `wire_depends` where applicable) to
   `settings/credentials/CONTRACT.md` and `settings/recipes/CONTRACT.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/l3` (finding), group `spec-mod-gui`, findings log line 10
