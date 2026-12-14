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

### Landing

#### What landed with it

This round landed two plans, this one second, stacked on `retired-cursor-polish`. That plan finishes retiring the Cursor
agent: rule wording, the agent clone refusal, a template refusal and a bulk Restart/Replace line. Since this stack was
based, main also gained the `host-provisioning-and-creds-ui` plan (automatic host updates, the environment launch size
check and SSH host credentials) and bookkeeping. Neither changes `scripts/spec-for`, its tests or the validation
inventory, so nothing this tool relies on moved. The rebase left this stack's own changes identical. Once the first plan
merged, the landing rebased this stack onto main again; its changes stayed identical, and `spec-for check` (0 errors),
the tool's self-test (222 passed) and the instruction-file check (0 errors) were run again on that tree.

An independent cross-plan review ran the new warnings over what the other plan and main changed. None of the new
warnings come from text they add. The ones that mention their files are older routing gaps the new checks surface, such
as the desktop's bulk start using the helm client without declaring it. They are warnings, so `spec-for check` still
exits 0.

The warning count the report gives (244 for the second warning on main) is now 243 on the merged tree. Main had since
declared one dependency the warning flagged.

While this round merged, main also gained a test-only change that keeps test helms from opening real SSH connections
(#5511), a rule-summary wording fix for host operation waits (#5512) and changes to the review instructions (#5513).
None of them touches this plan's code or rules.

#### Review

The landing ran a spec-compliance review of the rebased stack as one part. It came back clean: no spec file or manifest
changes, and `spec-for --diff` output was identical with main's script and the new one on two real ranges where the
spec-change triggers fire. The cross-plan review found no interaction. The landing made no fixes.

Record-only findings not already in the report:

- **Process files in the first warning.** Three of the named-file warnings on files this round touched point at
  `TODO.md` or `.agents/validation.md`, which those rules mention without being about. A follow-up could have the check
  skip process files. The report's follow-up already notes such leads.
- **A self-test for the caching.** A test that `spec-for --diff --json` stays the same on a range with a trigger would
  pin the claim that the new caching cannot change a result.

#### Checks

This round landed two plans stacked in one tree: `retired-cursor-polish` first, then `spec-for-check-routing-warnings`.
Both plans' checks ran on that combined tree. The landing's later fixes changed only spec text and one code comment,
which no test reads, so the runs below cover the merged code.

Clippy and runtime tests ran on the SSH test worker (arm64 Linux). Each test run went through the test recorder with the
pinned nextest, and the run IDs are the recorder's:

- `cargo clippy --workspace --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary's feature set), both
  without `-D warnings`: only the warning main already has (the helm's unused notification-settings save);
- a debug build of the `farhelm` binary, so the helm tests below ran this tree's host payload;
- the helm's library tests, `cargo nextest run -p farhelm-helm --lib`, without the two Tensorlake tests that failed on
  main when this round started (`copied_supervisor_state_refuses_before_installation` and
  `late_ssh_discovery_cannot_admit_a_refused_tensorlake_install`; main fixed both during this landing, in #5511): run
  `1015138f`, 2140 passed (4 skipped);
- the desktop's library tests, `cargo nextest run -p farhelm-gui --lib`: run `2f4cdf85`, 4052 passed (4 skipped);
- the protocol crate's library tests, `cargo nextest run -p farhelm-proto --lib`: run `d62cf088`, 364 passed (1
  skipped);
- the end-to-end tests that list sessions and create hosts and sessions through agent requests,
  `cargo nextest run -p farhelm --test e2e` filtered to the `agent_listing_real_stack`, `host_creates` and
  `structured_launches` modules: run `956a1b2c`, 53 passed, with no runtime skip notices.

Locally, on the final stacked tree:

- `python3 -B scripts/spec-for check`: 0 errors at every PR of both stacks.
- `python3 -B scripts/test-spec-for.py`: 222 tests passed.
- `python3 scripts/check-agents-md.py`: 0 errors.
- `cargo fmt --all -- --check`: clean.
- `dprint check` on the changed Markdown files: clean. The triage archive was left out: main's copy already has older
  entries dprint would rewrap, and those records are frozen.
- `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays.

Skipped: the full workspace battery, the host's library tests, the GPUI golden screenshots and the end-to-end smoke. The
first plan changes refusal wording, one template refusal and one bulk-start line, all covered by the runs above, and the
second changes only a development script. Hosted CI runs only on demand and was not run.
