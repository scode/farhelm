### What this was about

The `TODO.md` entry from the `spec-manifest-routing` plan review (2026-12-13) asked for two automatic warnings in
`scripts/spec-for check`, so that gaps in how the spec tree routes rules to the people changing code show up without
anyone reading every manifest by hand:

- a rule that names a repository file, where asking `spec-for` what to read for that file does not list the rule (the
  rule is invisible to exactly the change it is about);
- Rust code that uses another module its owning module does not declare as a dependency (whoever changes that code is
  never shown the used module's contract).

Both are advisory warnings: `check` still exits 0 for them, `check --warnings` prints them, and filtering by path or by
`--diff` shows the ones that name a touched file. The plan's decisions (all warnings repo-wide, test helpers and
fixtures excluded from the second check, no bulk manifest edits to silence existing warnings, no release note) were
followed.

### Things you should know

- On current main the first warning fires 72 times (the plan expected about 72) and the second 244 times. Together with
  the existing warnings, `check --warnings` now prints about 550 lines instead of about 236. The plan gave no estimate
  for the second warning; at 244 it is now the largest group in the unfiltered output, so a repo-wide `check --warnings`
  is mainly useful filtered by changed paths (`--warnings <paths>` or `--warnings --diff`). None of these were fixed in
  manifests, as the plan asked.
- One departure from the plan's wording for the first warning: the plan listed `Cargo.toml` among bare names to skip as
  ambiguous. The check instead reads a bare name the way the existing "named path exists" check does: a name that exists
  at the repository root or in the rule's own module names that file, so a rule saying "the root `Cargo.toml`" is
  checked against the root `Cargo.toml`. A name found in both places, or found only elsewhere in more than one copy
  (`lib.rs`), is skipped. The reviewer of the first PR (#5500) checked the 14 such names in the current specs and found
  each one meant the file it resolves to.
- The second warning also fires when a module uses its own child module without declaring it, since the plan exempts
  only the module itself, its ancestors and its declared dependencies, and routing a parent's file does not list a
  child's contract. The reviewer noted that 36 existing manifests already declare their descendants this way.
- The second warning only follows paths that start at `crate`, `super`, `self` or a workspace library crate, and it
  reads `super::` from the file's position, so `super::` inside an inline `mod` block or a `#[path]` module can land one
  level off. On current main every such use lands on an ancestor, which can only hide a warning, never invent one. The
  limitation is written into the tool's own description of the check.
- Code under a test-only `cfg` (`cfg(test)`, `cfg(all(test, ...))`) and test, fixture and test-helper files are not
  read, so their uses never warn.
- The validation inventory's entry for `spec-for check` names both new warnings, in the same PRs as the checks.
- To keep `check` fast, trigger path patterns and the rule-to-part lookup are now cached. `spec-for --diff` output is
  byte-identical to main's before and after, verified on several real ranges.

### Open questions and possible follow-ups

- Possible follow-up: work through the new warnings and fix the manifests (or rule wording) where they show real routing
  gaps. Some are leads rather than defects: a few rules name a process file such as `TODO.md` or `.agents/validation.md`
  without being rules about it.

### The PRs

- [#5500](https://github.com/scode/farhelm/pull/5500/changes): the warning for a rule that names a file whose routing
  does not reach the rule.
- [#5501](https://github.com/scode/farhelm/pull/5501/changes): the warning for Rust code using a module its owner does
  not declare; removes the `TODO.md` entry.

### Checks

Run now, at the delivered tip:

- `python3 -B scripts/test-spec-for.py`: 222 tests pass (#5500 alone: 213).
- `python3 -B scripts/spec-for check --warnings`: 0 errors on the repository; the new warnings as counted above.
- `python3 scripts/check-agents-md.py`: 0 errors (3 warnings that predate this plan).
- `dprint check` on the changed Markdown files: clean.
- `scripts/spec-for --diff <range> --json` with main's script and the new one: identical output on three real ranges
  (and on six more invocations in the spec-compliance review).

Reused: none.

Skipped: every Rust, JavaScript, desktop, installer and provisioning test. The change touches only the Python routing
tool, its self-test and Markdown, none of which those suites exercise.

### Review gate

- First PR (#5500, named-file warning): an independent review found no bug and five minor points (documentation of how
  bare names resolve, tests that did not tell competing behaviors apart, a few untested inputs, two nits). All were
  addressed before pushing.
- Second PR (#5501, undeclared-module warning): an independent review found two real bugs that hid shipped code from the
  second check: a test-only struct field, enum variant or match arm made the scan skip the next block (43 places on
  main), and Rust's `use<'a>` capture syntax was read as an import. Both were fixed with tests, along with the
  reviewer's smaller points (`cfg(all(test, ...))`, the export hint's wording, binary-only crates, more tests). Of the
  43 places the scan had been skipping, only two held an undeclared use; fixing the scan surfaced exactly those two
  warnings, as the reviewer predicted.
- Spec-compliance review of the whole stack: reviewed clean at this revision. No spec file or rule changes, and the
  routing the concern checklists rely on is unchanged.
