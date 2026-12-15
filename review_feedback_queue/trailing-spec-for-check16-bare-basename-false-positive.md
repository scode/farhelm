# spec-for Check 16 bare-basename fallback misattributes runtime/external filenames to unrelated repo files

Reviewed commit: e18c7a02611e253c61c4e00b2909326f7afd0997

## TLDR

`scripts/spec-for check --warnings` emits false unrouted-path warnings whenever a spec rule mentions a runtime or
external filename in backticks (such as Codex's `config.toml` or a config-export `manifest.json`) that happens to share
a unique basename with an unrelated tracked file anywhere in the repository.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### spec-for Check 16 bare-basename fallback misattributes runtime/external filenames to unrelated repo files

Reviewer record `maintainer-tooling-and-spec-for/f3` (finding, log line 12); location: `scripts/spec-for:5198-5212`.

Reviewed commit: e18c7a02611e253c61c4e00b2909326f7afd0997 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: `scripts/spec-for check --warnings` emits false unrouted-path warnings whenever a spec
rule mentions a runtime or external filename in backticks (such as Codex's `config.toml` or a config-export
`manifest.json`) that happens to share a unique basename with an unrelated tracked file anywhere in the repository.
Details: In `scripts/spec-for` at `eb65f30ac97ace103892d916d4adaabb1ef9858b` (`named_file`, lines 5198-5212, called by
Check 16 `unrouted_rule_paths` at lines 5236-5268, introduced in `e18c7a02611e253c61c4e00b2909326f7afd0997`), a
backticked token without a `/` that matches `PATH_EXTENSIONS` (lines 483-486, including `.toml`, `.json`, `.md`, `.sh`,
`.plist`, etc.) and does not exist at the repo root or directly under the spec's module directory falls back to a
repository-wide basename lookup (`paths_by_basename.get(path, ())`, lines 5210-5211). Whenever exactly one tracked file
anywhere in the repository happens to carry that basename, Check 16 treats the rule as naming that file and emits an
unrouted-path warning.

Observed on the checked-out repository (`python3 -B scripts/spec-for check --warnings`), this already produces three
live false positives:

1. `CONTRACT/harness-codex.md` (`R-T7RS3`) writes `` `config.toml` `` referring to Codex's runtime
   `$CODEX_HOME/config.toml` -> falsely matched to `.cargo/config.toml`.
2. `CONTRACT/sessions-restart.md` (`R-TMZS8`) writes `` `config.toml` `` referring to Codex's runtime
   `$CODEX_HOME/config.toml` -> falsely matched to `.cargo/config.toml`.
3. `crates/farhelm-helm/src/store/CONTRACT.md` (`R-YDKKK`) writes `` `manifest.json` `` referring to a member inside a
   configuration export `.tar.gz` -> falsely matched to
   `review_feedback_queue/records/review-through-00de0b6c/manifest.json`.

Because `.agents/spec-compliance-review.md` requires reviewers to answer `spec-for check --warnings --diff` warnings on
touched rules, every change touching those rules or `.cargo/config.toml` surfaces spurious warnings. The problem is
structural: any single new tracked fixture, test data, or workflow record file with a generic basename (`settings.json`,
`auth.json`, `Info.plist`, etc.) silently turns unrelated spec rules into false warnings, and conversely adding a second
tracked file with the same basename silently suppresses real warnings.

How to verify: Run
`python3 -B scripts/spec-for check --warnings CONTRACT/harness-codex.md CONTRACT/sessions-restart.md crates/farhelm-helm/src/store/CONTRACT.md`
and compare the warnings against `scripts/spec-for expand R-T7RS3 R-TMZS8 R-YDKKK`.

Fix: Remove the repository-wide bare-basename fallback from `named_file` (or restrict bare-basename resolution to files
inside the spec's own module directory subtree, excluding unrelated hidden/fixture/queue directories such as `.cargo/`
and `review_feedback_queue/`), so Check 16 only resolves cross-module files when a rule actually gives a path with a
directory component or a file at the repo root/own module.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `maintainer-tooling-and-spec-for/f3` (finding), group `maintainer-tooling-and-spec-for`, findings log line 12
