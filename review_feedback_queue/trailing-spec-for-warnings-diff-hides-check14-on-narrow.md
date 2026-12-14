# Maintainer tooling: spec-for check --warnings --diff hides new check-14 warnings when narrowing a manifest

Reviewed commit: 8a86f736ce3eab19c9743ad04f6dcc52e4dfc348

## TLDR

Maintainer tooling only: narrowing a module manifest's `implements` or `implements_rules` without editing its source
files hides newly created check-14 rule-citation warnings under `scripts/spec-for check --warnings --diff`.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `spec-for check --warnings --diff` hides newly introduced check-14 warnings when a diff narrows a module manifest's `implements`/`implements_rules`

Reviewer record `spec-for-disclosure/f3` (finding, log line 6); location: `scripts/spec-for:5099`.

Reviewed commit: 8a86f736ce3eab19c9743ad04f6dcc52e4dfc348 Suggested bucket: other (harm is confined to maintainer
spec-checking tooling; no shipped product or user-data impact) Confidence: confirmed (established directly from source
in `scripts/spec-for:4670-4672`, `4906-4916`, `5097-5105`) proposed_drop: none possible_cover: none Caveats: Only
affects `spec-for check --warnings --diff` when a manifest (`CONTRACT.md` or `CONTRACT/index.md`) is modified (for
instance narrowing `implements` to `implements_rules` or removing a pinned rule) without also modifying the source files
in that module that cite the dropped rules. TLDR: When a PR narrows a module's `implements` or `implements_rules`
manifest without editing the module's source files, `spec-for check --warnings --diff <base>..<head>` silently hides the
newly introduced check-14 citation warnings from the lead reviewer instead of surfacing them. Details: In `dispatch`
(`scripts/spec-for:5099-5105`), `spec-for check --warnings --diff <base>[..<head>]` builds `paths` exclusively from
`diff_changed_paths(root, args.diff)` and filters `result.warnings` with `any(names_path(w, p) for p in paths)`.
Check-14 warnings (`scripts/spec-for:4670-4672`) have the format:
`{path} (owned by {owner}) cites rules of part {part}, which {owner} does not implement` When a diff edits only
`<mod>/CONTRACT.md` (or `<mod>/CONTRACT/index.md`) — e.g. migrating a module from coarse `implements = ["sessions"]` to
`implements_rules = [...]` (the workflow added in #5460) and accidentally omitting a rule cited by `<mod>/src/foo.rs` —
`diff_changed_paths` contains only `<mod>/CONTRACT.md`. `names_path(warning, "<mod>/CONTRACT.md")`
(`scripts/spec-for:4916`) returns `False` because the warning names `<mod>/src/foo.rs` and `<mod>`, not
`<mod>/CONTRACT.md`. Because `.agents/spec-compliance-review.md:57` directs the lead reviewer to run
`scripts/spec-for check --warnings --diff <base>..<head> --list-open-questions` (and line 254 directs answering warnings
about touched modules), the exact check-14 regressions introduced by manifest narrowing are hidden in the
`other warnings` count. How to verify: In a test repo where `crates/helm/src/lib.rs` cites a fixture rule ID (in
`CONTRACT/sessions.md`) and `crates/helm/CONTRACT.md` has `implements = ["sessions"]`, commit a change removing
`implements = ["sessions"]` from `crates/helm/CONTRACT.md` without touching `crates/helm/src/lib.rs`, then run
`scripts/spec-for check --warnings --diff <base>..<head>` — observe 0 shown warnings and 1 hidden warning. Fix: In
`dispatch` for `check --warnings --diff` (`scripts/spec-for:5099-5101`), when a changed path is a module manifest
(`CONTRACT.md` or `CONTRACT/index.md` of a non-root module), also include its owning module directory (e.g.
`owning_module(mapping.modules, p)` when `!= "."`) in the filter paths — or match check-14 warnings whose
`(owned by <mod>)` names a module whose manifest was touched — so manifest edits surface check-14 warnings on that
module's files.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-for-disclosure/f3` (finding), group `spec-for-disclosure`, findings log line 6
