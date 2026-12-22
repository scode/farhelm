# Spec manifests: splitting settings/ dropped security and tensorlake routing

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but splitting `settings/` into child spec modules dropped `security` and `tensorlake` routing across
four settings manifests.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Splitting settings/ dropped security and tensorlake routing from settings, settings/ntfy, settings/credentials, and settings/recipes

Reviewer record `spec-mod-gui/l3` (finding, log line 10); location: `crates/gui/farhelm-gui/src/settings/CONTRACT.md:1`.

Closing lead l3 after verifying `scripts/spec-for` routing and source code across `settings/` and all 7 child modules.
Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (no shipped code is broken and
immediate harm is confined to maintainer spec-routing coverage during future reviews; note that dropping `security` from
`settings/ntfy` and `settings` means future edits to ntfy security disclosures/HTTP URLs or What's new/announcements
controls will not automatically route all the rules in `CONTRACT/security.md` that they touch) Confidence: confirmed
proposed_drop: none possible_cover: none Caveats: `scripts/spec-for` does not inherit parent `implements` into child
modules (verified on `settings/ntfy.rs`, `settings/choices.rs`, `settings/credentials.rs`, and `settings/recipes.rs`).
TLDR: Splitting `settings/` into child spec modules dropped required product-part and sibling-module edges: editing ntfy
settings no longer routes `R-NBT3T` in `CONTRACT/security.md`, editing Settings' announcements/What's new switches no
longer routes their rules there (`R-1E8H3`, `R-8YYQY`, `R-VYXY7`), editing Credentials no longer routes
`settings/tensorlake` or `CONTRACT/tensorlake-hosts.md`, and editing Recipes routes only `R-QRKZW` there. Details: In
commit `9341d19e04200aec635069311525e008c6272875`, four manifests in `crates/gui/farhelm-gui/src/settings/`
under-declare parts or dependencies that their owned source files implement:

1. `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md:5`: `implements` omits `security`. `settings/ntfy.rs` draws and
   saves the Server URL field, which `CONTRACT/security.md` `R-NBT3T` covers (plain-HTTP ntfy server URLs in Settings),
   and that rule is not routed. (`R-TJ3KT`, the blocked-alert disclosure, has been pinned since.)
2. `crates/gui/farhelm-gui/src/settings/CONTRACT.md:6`: removed `security` from `implements`. (It also removed
   `feedback-announcements-help`; `R-RASPD`, the announcements switch's rule there, is pinned since plan
   `settings-consent-switches-presentation`.) Later changes pinned `R-07RYQ`, `R-XJC7V` and `R-GTD84`, so
   `spec-for crates/gui/farhelm-gui/src/settings/choices.rs` now lists `CONTRACT/security.md` for those three rules
   only. Parent-owned `settings/choices.rs` and `settings.rs` also draw and save `Choice::CheckAnnouncements`
   (`CONTRACT/security.md` `R-1E8H3`) and `Choice::ShowWhatsNew` (`CONTRACT/security.md` `R-8YYQY`, `R-VYXY7`), and
   those rules are still not routed.
3. `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md:3-5`:
   `settings/credentials.rs:61,301,308-310,372-373,658-659` directly imports `super::tensorlake_key::TensorlakeKey`
   (owned by `settings/tensorlake`) and embeds the Tensorlake API key form in Settings → Credentials, yet
   `settings/credentials/CONTRACT.md` omits `crates/gui/farhelm-gui/src/settings/tensorlake` from `depends`,
   `crates/farhelm-helm/src/tensorlake` from `wire_depends`, and `tensorlake-hosts` from `implements`.
4. `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md:3-5`: `settings/recipes.rs:93,135,567,594` directly imports
   `super::tensorlake_key::TensorlakeAccount` (and `wire_depends` already lists `crates/farhelm-helm/src/tensorlake`),
   and `settings/recipes/draft.rs` / `editor.rs` configure recipe tunnels (`CONTRACT/security.md` `R-DP4DG`), yet
   `settings/recipes/CONTRACT.md` omits `tensorlake-hosts` and `R-DP4DG`. (It has since gained `settings/tensorlake` in
   `depends`, and plan `settings-recipes-summary-escape` pinned `R-07RYQ`, host text escaping, and `R-QRKZW`, the recipe
   summary Add host shows, which is the only `tensorlake-hosts` rule routed there.) Verification: Run
   `python3 -B scripts/spec-for` on `settings/ntfy.rs`, `settings/choices.rs`, `settings/credentials.rs`, and
   `settings/recipes.rs`. Fix: Pin `R-1E8H3`, `R-8YYQY` and `R-VYXY7` in `settings/CONTRACT.md` (or restore `security`
   and drop its pins there), pin `R-NBT3T` in `settings/ntfy/CONTRACT.md`, pin `R-DP4DG` and add `tensorlake-hosts` (in
   place of its `R-QRKZW` pin) in `settings/recipes/CONTRACT.md`, and add
   `crates/gui/farhelm-gui/src/settings/tensorlake`, `tensorlake-hosts` and the `wire_depends` entry to
   `settings/credentials/CONTRACT.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/l3` (finding), group `spec-mod-gui`, findings log line 10
