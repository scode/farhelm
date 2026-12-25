# Maintainer tooling: spec-for --diff fails for a branch that is named like a folder

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

No effect on someone using Farhelm. If a branch has the same name as a file or folder at the top of the repository, such
as `website`, `scripts/spec-for --diff website` ends in a git error about an ambiguous argument instead of listing the
rules to read.

## Details

Bucket: `other`. Maintainer tooling. It fails loudly, and giving the commit ID instead of the name works.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source reading only;
nothing was executed for this record.

Coverage check when recorded: not covered. `trailing-spec-for-warnings-diff-skips-rev-check.md` (`fix code`) includes
the same error in the other command, `spec-for check --warnings --diff`, which has its own function
(`diff_changed_paths`). Its plan, `tools-spec-lookup` (PR 1), fixes that function and says under "Not built": "no
sharing of code between `diff_changed_paths` and `diff_inputs`". No TODO.md entry or BUGS.md entry covers it. The filter
"Rare, self-correcting glitches and imprecise diagnostics" would probably match, but filters don't apply to a problem
that a person asked to have recorded.

Location: `scripts/spec-for:2958` (`diff_inputs`)

`resolve_diff` (`:3431`) first reads the base, the head and `--since` with `git ls-tree` (`revision_tree`, `:714`),
which takes only a revision there. So a mistyped name or an option is refused cleanly, and a branch named like a folder
passes. `diff_inputs` then hands the same names to two `git diff` calls without a `--` after them. When an argument is
both a revision and a file name, git refuses it: "ambiguous argument 'website': both revision and filename". `run_git`
turns that into an error, so no listing is printed.

It applies to every revision given by name: the base, the head and `--since`. The review instructions use commit IDs, so
it is rarely met.

Verify: in a fixture repository of `scripts/test-spec-for.py`, create a folder and a branch of the same name and run
`--diff <that name>`.

Fix: end the arguments of both `git diff` calls in `diff_inputs` with `--`. A test with such a branch is enough. It can
go into the same PR as the fix for the other command.

Confidence: confirmed from source and git's documented rule for ambiguous arguments. The error was not reproduced with
this command.

Possible cover: none found.
