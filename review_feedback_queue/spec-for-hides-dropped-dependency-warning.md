# Maintainer tooling: spec-for hides the warnings that a dropped dependency causes

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

No effect on someone using Farhelm. When a change only removes an entry from a module's list of dependencies, although
the module's code still uses that dependency, the reviewer's filtered list of warnings doesn't show it. Later changes to
that module may then be reviewed without the rules of the module it uses.

## Details

Bucket: `other`. Maintainer tooling, and the unfiltered list still shows the warnings.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source reading only;
nothing was executed for this record.

Coverage check when recorded: not covered. `trailing-spec-for-warnings-diff-hides-check14-on-narrow.md` (`fix code`) is
the same gap in check 14, for narrowed rule lists. Its plan, `tools-spec-lookup` (PR 1), adds the manifest's path to
check 14's text and says under "Not built": "no change to check 17's text". No other triage outcome, TODO.md entry or
BUGS.md entry covers it.

Location: `scripts/spec-for:4856` (`undeclared_dependencies`, check 17)

`spec-for check --warnings --diff <base>..<head>` shows a warning only if its text names a changed path (`:5677`,
`names_path` at `:5478`). Check 17's text is "<file> (owned by <module>) uses <used module>, which <module> does not
declare in depends or wire_depends". It names the source file and two module directories, but not the manifest. If the
change edits only `<module>/CONTRACT.md`, no changed path stands in the text: `names_path` matches a changed path or
something below it, never its directory. The warning is then only counted, in "N other warnings name none of …".

`.agents/spec-compliance-review.md` tells the reviewer to run this filtered command. If the change also edits the source
file that uses the dependency, the warning is shown.

Verify: in a fixture repository of `scripts/test-spec-for.py`, let a module's Rust file use a sibling module that its
manifest lists in `depends`. Commit the removal of that entry alone and run `check --warnings --diff` over the commit.
By reading, it shows no warning and counts one more among the others.

Fix: append the owning module's `manifest_path` to the text, as the plan does for check 14, with a test like the one
above. The function already has the owner's `Module`. Changed exact texts in existing tests follow. It can go into the
same PR as check 14's.

Confidence: confirmed from source; not executed.

Possible cover: the outcome for check 14 asks to "also match warnings that name its module directory, or put the
manifest path in the warning text". The first form would have covered this too. The plan chose the second, for check 14
alone.
