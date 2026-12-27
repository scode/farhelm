### What this was about

A contributor following the feedback submission comment landed in the wrong document. Both the file and the rule
existed, so the checker accepted the citation. It now checks that an explicitly named file defines each rule cited with
it, and reports the source line, the cited path and the actual home on a mismatch.

### Things you should know

The scan caught three stale references before repair. Feedback submission now points to the helm contract (R-XB4S7),
Stop during startup to the session creation rules (R-158VX), and the Mac command forwarder used by older sessions to the
bundle layout rules (R-JGSPR). Only the comments changed in those files. Farhelm behaves as before.

### Open questions and possible follow-ups

No decision needed. The checker deliberately skips ambiguous names and independent lists because guessing can send
contributors to the wrong file. It checks current rules and source comments. Recognition of script comments is
heuristic, so unusual quoting may hide a citation or make an example look like a comment. Full language parsers would go
beyond this check.

### PRs

- [#7041 Check that cited files define the rules they name](https://github.com/scode/farhelm/pull/7041/changes)

### Checks run, reused and skipped

- All 18 reference tests and all 244 checker tests passed on the tree delivered as 290285f0. The full run used
  `python3 scripts/record-test-run.py --kind development --selection 'spec-for self-tests' --concurrency serial -- python3 -B scripts/test-spec-for.py`
  (8de92d01-1fad-4c95-b707-099344fa2f8e). Two earlier focused runs exposed missed reverse citations
  (a5299b34-d825-48f9-963a-9cebd27fd25e) and an invalid test fixture (55ec7759-4c6a-4c4a-a40e-c4679466a8c9). Both were
  corrected and rerun with `python3 -B scripts/test-spec-for.py ReferenceChecksTest` through the recorder.
- `python3 -B scripts/spec-for check --warnings` went from three citation errors to zero. The journal's two-rule
  citation and the sweep contract's separate clauses passed. Of 374 warnings, the two mentioning touched paths concern
  an unrelated Linux TODO and emulator tests, outside this change.
- `python3 scripts/check-agents-md.py`, the TODO check, dprint, rustfmt, Bash syntax and diff checks passed for the
  affected instructions, inventories and source files.
- Reused `python -B scripts/check-test-sleeps.py` at 7282948f (335 of 335 delays explained). The Rust test hasn't
  changed since that check. Skipped Rust and installer runtime tests because only comments changed there.

### Review gate

Opus reviewed the PR at high effort. All six findings were addressed. The whole-plan spec review found a missed citation
when two rules each named a file and a false alarm on a list of sources. Both have regression coverage. A fresh delta
review verified both fixes. Skipped the wording review because no user-facing text changed.
