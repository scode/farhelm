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

### Landing

The specification checker now reports a comment or rule that names one file but cites a rule defined in another. Only
contributors see this. Farhelm itself behaves as before.

This was the only plan in the round. Since the work was based, main had gained the fix that lets agent listings end
normally when piped into `head`. The new check found no wrong citations in that change. Both changes removed neighboring
TODO entries, and I kept both removals. The landing changed nothing else in the pull request.

An independent spec reader and a separate review of how the two changes interact found nothing to fix. The spec reader
covered the rules for the checker and scripts, and relied on the executor's two spec reviews for unrelated areas. The
reader also ran the check on 11 older versions of the repository, and it flagged only citations that really were wrong.

The reviewers found a few unusual wordings the checker misreads. Nothing on main uses them. I left the first two because
covering them means guessing at ordinary prose, which the plan ruled out.

- A module named in plain words before a bare file name, such as "the proto CONTRACT.md", is taken for the local file
  and can be reported wrongly. Writing the path or "proto's" avoids it.
- A sentence that contrasts a named file with a rule, by writing "Unlike" before the path and the rule right after it,
  is read as saying the rule is in that file and can be reported wrongly.
- In a list of rules joined with "or" or a slash, only the first is checked, so a wrong later one goes unreported. The
  plan asked for every listed rule to be checked. I left this gap because no such list exists on main, so nothing is
  missed today. Closing it would be a small follow-up.

Open pull requests based on an older main can fail the check on the three citations this change repaired. Rebasing
clears those. Two old ones, #6112 and #5821, also carry other wrong citations that main has since fixed. Rebasing should
clear those too, unless resolving a conflict brings the old text back.

I reused the executor's run of all 244 checker tests (run `8de92d01-1fad-4c95-b707-099344fa2f8e`), because the rebase
left the checker and its tests unchanged. The spec reader also ran them on the rebased change, outside the test
recorder, and they passed. I skipped Rust and installer runtime tests because only comments changed there.

On the rebased change, the spec check reported no errors. Its 374 warnings were already on main. The instruction, TODO,
formatting, whitespace, shell syntax and test delay checks passed.

```sh
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python -B scripts/check-test-sleeps.py
dprint check <changed-Markdown>
cargo fmt --all -- --check
bash -n scripts/test-install-sh.sh
git diff --check <base> <tip>
```
