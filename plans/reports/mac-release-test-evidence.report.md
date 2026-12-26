### What this was about

The Mac release checks could count a skipped install as an update or mistake the original app for a relaunch. The two
ways to test window zoom could disagree about a missed double-click. When an extra upgrade timed out, deleting the
disposable Mac also lost the observations needed to tell what was still behind.

### Things you should know

The checks now require the updater’s full completion message for the candidate. Switching to the test update source must
replace the app process. That process must then stay the same until Restart to update. The host checks the saved process
IDs and start times independently.

Both runners finish all four double-clicks unless a separate problem stops the test. Two or more misses on a complete,
attributable trace fail even if the tester reported a delivery problem. After one miss with three real toggles, the
panel directs the operator to double-click an unselected folder in Finder. If Finder also misses, the result stays
inconclusive. If it opens the folder, Farhelm failed. A late measurement or missing image cannot prove broken zoom.

On a historical upgrade timeout the saved report shows the expected version, whether a replacement app was running at
the deadline, the installed and bundle versions and the local supervisor versions. The disk versions cannot identify the
running app. The timeout alone still stops that upgrade as “could not run”. Only validated version numbers and fixed
diagnostic wording cross into the new report fields.

### Open questions and possible follow-ups

None. The release gates, including the automated runner’s stop rules around feedback, are unchanged.

### PRs

- [#6934](https://github.com/scode/farhelm/pull/6934/changes) requires evidence of installation and relaunch.
- [#6935](https://github.com/scode/farhelm/pull/6935/changes) checks zoom measurements and prompts for Finder.
- [#6941](https://github.com/scode/farhelm/pull/6941/changes) preserves the last upgrade observations.

### Checks run, reused and skipped

- Ran `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py' -v` through the recorder on Linux. All
  530 tests passed on the first draft (`c1d4df62-50be-4d6c-a445-8cfa4898dd69`). The combined run
  (`7736e055-038f-4e15-b742-b1dab5da6a74`) caught repeated step numbers in the assignment. Reproduced with
  `-p 'test_skydive_assignment.py' -k test_other_pairs` (`cd328301-af00-4cd7-acd4-7d716efdd625`), corrected the
  instructions and passed that test (`cef195e1-1b50-4af7-9886-60e2e7cb4966`). Final discovery passed all 534 tests on
  f0f40b6f (`e03b6ad6-2b87-497b-9f9f-659accb7b874`). Reused that result because only the spec lookup changed afterward.
- Focused discovery runs passed. Zoom and panel behavior used
  `-k window -k zoom -k gesture -k frame -k test_skydive_control -k contract` for 42 tests each
  (`0dbae5a2-ca62-42d6-a3f8-3a2fc057dd25`, `249c0f02-bd59-4561-b594-a1a3fd5356b2`), host replay used
  `-p 'test_skydive.py'` for 15 tests (`e1acae64-f9fb-41f0-bdf6-fdc8e3f7dc3e`) and deadline reports used
  `-k upgrade_timeout -k upgrade_deadline` for two tests each (`c9942781-c6ae-4b1c-9b58-867fce65d9a6`,
  `7de4e585-9287-49ef-9ca6-e4764e41cc77`). No earlier run substituted for final discovery.
- `python3 scripts/check-agents-md.py`, `git diff --check` and `dprint check` on the inventories and TODO passed. The
  two release guides had pre-existing dprint differences. Only the edited paragraphs were formatted.
- Portable simulations only. Linux lacks the Mac SDK for the Swift type checks and click test. The plan excluded VMs and
  release runs, so these checks establish neither native focus behavior nor a release verdict.

### Review gate

Opus High reviewed each draft. The install review was clean. The zoom review led to checks for late measurements, extra
diagnostic images, incorrect pass claims and malformed evidence. The timeout review clarified the deadline wording and
added coverage for old disk versions and a recorded stop. The whole-stack spec review found that the review lookup
missed two title-bar rules. A separate delta review verified the corrected lookup and both rules against the stack.
`python3 -B scripts/spec-for check` reported no errors and 383 warnings across the repository. The in-app wording review
was skipped because the prompts belong to the release test tools. No Farhelm user interface or end-user CLI text
changed.
