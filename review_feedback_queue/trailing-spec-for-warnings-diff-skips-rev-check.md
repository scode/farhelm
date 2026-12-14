# Maintainer tooling: spec-for check --warnings --diff skips revision verification and -- separator

Reviewed commit: 8a86f736ce3eab19c9743ad04f6dcc52e4dfc348

## TLDR

Maintainer tooling only: `scripts/spec-for check --warnings --diff` passes its diff argument to `git diff` without
validating the revision or adding `--`, so mistyped paths or flags are not cleanly refused.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `spec-for check --warnings --diff` skips revision verification and `--`, silently accepting file paths and git flags as diffs

Reviewer record `spec-for-disclosure/f2` (finding, log line 4); location: `scripts/spec-for:3536`.

Reviewed commit: 8a86f736ce3eab19c9743ad04f6dcc52e4dfc348 Suggested bucket: other (harm is confined to maintainer
spec-checking tooling on a single-user development checkout per R-JZ3D1; no user data or shipped security impact)
Confidence: confirmed (established directly from source in `scripts/spec-for:3536-3560`) proposed_drop: none
possible_cover: none Caveats: Only affects `spec-for check --warnings --diff <arg>` when `<arg>` is a repo
file/directory path, a leading-dash option string, or a ref name that collides with an existing file/directory path.
TLDR: Passing a file path or mistyped flag to `spec-for check --warnings --diff` does not fail as an invalid revision;
git treats it as a pathspec or option, so `spec-for check` can exit 0 and silently suppress warnings instead of
reporting a usage error. Details: In `diff_changed_paths` (`scripts/spec-for:3536-3560`), `base` and `head` are split on
`..` and passed directly to `run_git(root, "diff", "--name-status", "-z", "-M", *rev_args)` with neither prior revision
verification (unlike `resolve_diff` at lines 3365-3371, which calls `revision_tree` first) nor a `--` separator after
the revisions:

1. If a caller passes an existing repository path (for example `spec-for check --warnings --diff scripts/spec-for`), git
   interprets `scripts/spec-for` as a pathspec rather than a revision, exits 0, and returns an empty changed-path list
   when clean — causing `check --warnings --diff` to filter out all warnings and exit 0 with
   `other warnings name none of diff scripts/spec-for (no changed paths)` instead of exiting 2.
2. If `base` or `head` begins with `-` (e.g. `--diff=--stat` or `--diff HEAD..--no-renames`), git interprets it as an
   option flag instead of rejecting an invalid revision.
3. If `base` or `head` is a valid branch or tag name that matches a top-level file or directory name (e.g. `website` or
   `scripts`), `git diff` without `--` fails with `ambiguous argument ... both revision and filename`. How to verify: In
   a clean test repo, run `scripts/spec-for check --warnings --diff scripts/spec-for` (or `--diff README.md` /
   `--diff=--stat`) and observe exit code 0 with 0 shown warnings instead of exit code 2. Fix: Validate `base` (and
   `head` when present) as revisions before diffing — e.g. via
   `run_git(root, "rev-parse", "--verify", "--end-of-options", f"{rev}^{{tree}}")` (wrapping failures in
   `ToolError(..., 2)`) — and terminate revision arguments in `git diff` with `--`
   (`"diff", "--name-status", "-z", "-M", *rev_args, "--"`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-for-disclosure/f2` (finding), group `spec-for-disclosure`, findings log line 4
