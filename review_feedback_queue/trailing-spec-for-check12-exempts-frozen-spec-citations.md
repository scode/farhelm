# Maintainer tooling: spec-for check 12 partial legacy exemption also exempts spec-lore/frozen/SPEC.md

Reviewed commit: dee9632220b5f7ad47015d0535c04a9f4fe49283

## TLDR

Maintainer tooling only: `scripts/spec-for check` allows citations to `spec-lore/frozen/SPEC.md` inside nested
legacy-spec directories where only the directory's own `SPEC.md` should be exempted.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Check 12 partial SPEC.md exemptions for nested legacy-spec directories also exempt explicit spec-lore/frozen/SPEC.md citations

Reviewer record `spec-for-routing/f3` (finding, log line 6); location: `scripts/spec-for:4302`.

Reviewed commit: dee9632220b5f7ad47015d0535c04a9f4fe49283 (also verified after refactor in
fb7eae139dd80fda87192d3b9b3fba134139ecac and at ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: other
(narrow maintainer-tooling lint gap; not user-facing per review_feedback_queue/AGENTS.md Priority buckets) Confidence:
confirmed proposed_drop: none possible_cover: none Caveats: Affects only `spec-lore/frozen/SPEC.md` (not `SPEC_impl.md`)
inside the five nested-legacy-spec directories (`crates/terminal-host/`, `deflake/`, `docs/docs-shots/`,
`docs/readme-hero/`, `docs/readme-video/`) and `docs/codex-input-investigation.md`. TLDR: The old-spec citation check is
meant to catch `spec-lore/frozen/SPEC.md` citations everywhere outside exempt archives, while excusing bare `SPEC.md`
inside nested legacy-spec directories because bare `SPEC.md` names that directory's own spec; because the exemption
matches only by basename, an explicit `spec-lore/frozen/SPEC.md` citation inside those directories still passes
unchecked. Details: In `scripts/spec-for`, `OLD_CITATION_EXEMPT` (lines 420-426 at
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`) gives partial exemptions `("SPEC.md",)` for `crates/terminal-host/`,
`deflake/`, `docs/docs-shots/`, `docs/readme-hero/`, `docs/readme-video/` with the comment
`# In these directories a bare SPEC.md is the directory's own nested legacy spec, not the old root spec.` Commit
`dee9632220b5f7ad47015d0535c04a9f4fe49283` updated check 12 (`old_citations`, later moved into
`_scan_old_citations_file` at lines 4302-4313) so `spec-lore/frozen/SPEC.md` is treated as a citation rather than
another document. However, line 4307-4309 still checks `name in exempt_names` using only the matched basename
(`SPEC.md`), without distinguishing whether `prefix` explicitly named `FROZEN_DIR` (`spec-lore/frozen/`). As a result, a
live citation of `spec-lore/frozen/SPEC.md` inside `crates/terminal-host/` (or the other four nested legacy-spec
directories) is silently excused even though `spec-lore/frozen/SPEC.md` unambiguously names the retired root spec and
never the directory's own `SPEC.md`. How to verify: In a post-cutover fixture tree, add
`// see spec-lore/frozen/SPEC.md` to `crates/terminal-host/src/lib.rs` and run `spec-for check`: `old_citations` reports
zero errors for that line (whereas `spec-lore/frozen/SPEC_impl.md` in the same file is flagged). Fix: In
`_scan_old_citations_file`, only apply partial `exempt_names` when `FROZEN_DIR` is not part of `prefix` (or skip partial
exemptions whenever `prefix` ends with `f"{FROZEN_DIR}/"`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-for-routing/f3` (finding), group `spec-for-routing`, findings log line 6
