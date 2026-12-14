# Maintainer tooling: resolve_diff_since.merge_entry never upgrades mapping="base" to mapping="head" at equal tier

Reviewed commit: 8a86f736ce3eab19c9743ad04f6dcc52e4dfc348

## TLDR

Maintainer tooling only: in `scripts/spec-for --diff --since`, merging an equal-tier head entry over a base-mapping
entry keeps the stale base summary text and `(base mapping)` label.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `resolve_diff_since.merge_entry` never upgrades a `mapping="base"` entry to `mapping="head"` at the same tier, leaving stale `--summaries`/`--index` text on follow-up manifest edits

Reviewer record `spec-for-disclosure/f4` (finding, log line 8); location: `scripts/spec-for:3135`.

Reviewed commit: 8a86f736ce3eab19c9743ad04f6dcc52e4dfc348 (also interacts with 475977b7bfa16e321f7085dd86d969915b00bdbd
and 7906f215b668d4e4bce472f7e6ae5010ca2d0353) Suggested bucket: other (harm is confined to maintainer spec-routing
tooling; no shipped product or user-data impact) Confidence: confirmed (established directly from source in
`scripts/spec-for:3125-3216`) proposed_drop: none possible_cover: none Caveats: Triggered in
`--diff <base>[..<head>] --since <prev>` when an interdiff (`prev..head`) both (a) drops an ownership/dependency/trigger
edge so `inter_res` inserts a spec from `prev_mapping` with `mapping="base"` at `SUMMARY` (or `INDEX`), and (b) also
routes the same spec under `head_mapping` at the same tier via `fm_listing`, `hist_head_listing`, or `r_head`. TLDR: In
follow-up delta reviews (`spec-for --diff ... --since <prev> --summaries`), if a follow-up both transfers a file's
`[[owns]]` claim off a module while editing that file and updates the module's manifest front matter (such as
`implements`, `implements_rules`, or `depends`), `--summaries` can print the pre-edit `prev` manifest keys and label the
file `(base mapping)` instead of showing the edited `head` manifest. Details: In `resolve_diff_since`
(`scripts/spec-for:3125-3172`), `merge_entry` only replaces an existing entry in `delta_entries` when
`TIER_RANK.get(entry.tier, 0) > TIER_RANK.get(existing.tier, 0)` (line 3135). When `existing` and `entry` have the same
tier (for example both `SUMMARY`), `merge_entry` keeps `existing` verbatim and only appends `entry`'s reasons to
`existing.also`. Concrete scenario:

1. At `prev`, module `crates/foo` holds an `[[owns]]` claim on `crates/bar/src/x.rs`.
2. In `prev..head`, `crates/bar/src/x.rs` is edited and `crates/foo/CONTRACT.md` has a front-matter-only edit that
   removes the `[[owns]]` claim and also edits another routing key (e.g. `implements` or `implements_rules`).
3. `is_front_matter_only` (`scripts/spec-for:3113`) places `crates/foo/CONTRACT.md` in `front_matter_paths` and
   `crates/bar/src/x.rs` in `normal_inter_paths`.
4. `inter_res` (`scripts/spec-for:3189-3196`) resolves `normal_inter_paths`: `inter_head` does not list
   `crates/foo/CONTRACT.md` (ownership moved to `crates/bar`), while `inter_prev` lists `crates/foo/CONTRACT.md` at
   `SUMMARY` with `prev_mapping`'s `summary_text`. `merge_base` marks it `mapping="base"`, and `merge_entry` inserts
   that `prev` entry into `delta_entries`.
5. `fm_listing` (`scripts/spec-for:3205-3215`) then lists `crates/foo/CONTRACT.md` at `SUMMARY` from `head_mapping`
   (`mapping="head"`, carrying the updated `head` `summary_text` with the new routing keys) and calls `merge_entry`.
   Because `TIER_RANK[SUMMARY] == TIER_RANK[SUMMARY]`, `merge_entry` keeps the `mapping="base"` entry from `prev`, so
   `--summaries` prints `## crates/foo/CONTRACT.md (base mapping)` with `prev`'s stale manifest keys instead of
   `head`'s. How to verify: Add a `DiffSinceTest` case where `prev..head` edits a claimed file and makes a
   front-matter-only edit to the formerly claiming module's `CONTRACT.md` that drops the claim and changes `implements`,
   then run `--diff base..head --since prev --summaries --json` and observe `mapping == "base"` and stale
   `summary_text`. Fix: In `merge_entry` (`scripts/spec-for:3135`), treat
   `existing.mapping == "base" and entry.mapping == "head"` at equal tier
   (`TIER_RANK.get(entry.tier, 0) == TIER_RANK.get(existing.tier, 0)`) as a head-snapshot upgrade (refreshing `mapping`,
   `bytes`, `summary_bytes`, `summary_text`, `detail_bytes`, `index_bytes`, `index_text`, and `every_shard` from `entry`
   while preserving any unioned `pinned_rules` and merging reasons).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-for-disclosure/f4` (finding), group `spec-for-disclosure`, findings log line 8
