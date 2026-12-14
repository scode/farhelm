# Maintainer tooling: spec-for --diff --since drops removed manifest obligations added in base..prev

Reviewed commit: dd26ac5fb09be20aa5e63c28d858fb1e070935dd

## TLDR

Maintainer tooling only: `scripts/spec-for --diff --since` drops a manifest obligation that was added before `<prev>`
and removed after `<prev>`, instead of surfacing the removal in the delta.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### spec-for --diff --since silently drops removed manifest obligations that were added in base..prev

Reviewer record `spec-for-routing/f1` (finding, log line 4); location: `scripts/spec-for:3265`.

Reviewed commit: dd26ac5fb09be20aa5e63c28d858fb1e070935dd (also verified at ed4d8a9e425a8ac22f1a643d9286606d8dddab8b)
Suggested bucket: other (maintainer tooling correctness bug; not user-facing and not catastrophic per
review_feedback_queue/AGENTS.md Priority buckets) Confidence: confirmed proposed_drop: none possible_cover: none
Caveats: Affects `--diff <base>[..<head>] --since <prev>` when a follow-up edit (`prev..head`) drops an `implements`,
`implements_rules`, `depends`, `wire_depends`, `[[owns]]` claim, or adds `[[bookkeeping]]` in a module manifest
(`CONTRACT.md` or `CONTRACT/index.md`) to remove an obligation that did not exist at `<base>` (for example, any
obligation on a module introduced in `<base>..<prev>`, or an obligation added in `<base>..<prev>` and removed in
`<prev>..<head>`). TLDR: When a follow-up edit removes a spec obligation from a module manifest that was introduced
earlier in the same PR or stack (rather than present at `<base>`), `spec-for --diff ... --since <prev>` omits the
dropped contract/product part from the delta reading list and reports `newly_routed: []`, which can let an intermediate
PR defer review under Tier 1a and hides the dropped contract from a Tier 1b delta reviewer. Details: In
`scripts/spec-for`, `resolve_diff_since` (lines 2600-2790 in `dd26ac5fb09be20aa5e63c28d858fb1e070935dd`; lines 3087-3350
at `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`) handles front-matter-only manifest edits (`is_front_matter_only`) by
routing them only through `fm_listing` (which adds the manifest file itself and its module `HISTORY.md`, skipping
`normal_inter_paths` and `merge_base(head, prev)`), and then computes `R_head Δ R_prev` by iterating ONLY over
`r_head.entries` (line 3265 at `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`). When a manifest drops an obligation that
existed at `<base>`, `r_head` retains it via `merge_base(head, base)` with `mapping='base'`, so `is_remapped` fires and
adds it to both `delta_entries` and `newly_routed` (covered by
`test_front_matter_only_edit_dropping_an_obligation_still_routes_removed_part`). However, when the dropped obligation
was added in `<base>..<prev>` (including any obligation declared by a new module created in the PR, or a new
`implements`/`depends` entry added in pass 1 and removed in pass 2), neither `base_mapping` nor `head_mapping` lists it,
so it is absent from `r_head.entries` while present in `r_prev.entries`. Because `is_front_matter_only` excludes the
manifest from `normal_inter_paths` (and therefore from `merge_base(head, prev)`), the dropped target never enters
`delta_entries` and never enters `newly_routed` (`newly_routed == []`). Even for a non-front-matter-only manifest edit
that drops such an obligation, `inter_res` adds it to `delta_entries` via `prev_mapping`, but `newly_routed` still stays
empty because `newly_routed` only checks `r_head.entries`. How to verify: In a test repo, create a commit `prev` on
`base` that either adds a new module `crates/newmod` with `implements = ['alerts']` + `crates/newmod/src/lib.rs`, or
adds `implements = ['alerts']` to `crates/helm/CONTRACT.md` alongside a `crates/helm/src/lib.rs` edit. Then create
`head` removing `implements = ['alerts']` from that manifest (front-matter only). Run
`spec-for --json --diff base..head --since prev`: `CONTRACT/alerts.md` is missing from both `entries` and `newly_routed`
(`newly_routed == []`). Fix: In `resolve_diff_since`, inspect `r_prev.entries` for spec/docs entries that were routed in
`r_prev` for modules/paths still touched in `base..head` (or via any front-matter-edited manifest / dropped obligation
in `prev_mapping`) and disappeared from `r_head` (or narrowed `pinned_rules` / downgraded tier relative to `r_prev`),
and include them in `delta_entries` (with `mapping='base'` / a `(dropped since <prev>)` reason) and in `newly_routed` so
dropped obligations cannot vanish silently from Tier 1a/1b.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-for-routing/f1` (finding), group `spec-for-routing`, findings log line 4
