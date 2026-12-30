### What this was about

A session error could linger until the next operation. Cancelling Rename could leave a second, unlabelled copy behind.
Compact rows cut off the end of launch errors. When a host went offline, users had to find Retry in Hosts and could not
tell if the click worked. Restart sometimes told them to use controls that didn't exist. A half-finished Replace showed
internal IDs and could lead someone to start a third session.

### Things you should know

Dismiss clears the message on the row and in the session. It doesn't cancel the operation. If Replace is still waiting
for the host, editing stays locked until the result arrives. Closing Rename clears a refusal already shown there.
Hovering over a failed launch in a compact row or the details bar shows the full error.

Try now on the unavailable session and Retry in Hosts share one connection attempt. Both show progress and prevent a
second press from starting another attempt. The last diagnosis stays visible. A stopped remote supervisor can still be
retried. A stopped local supervisor, a missing environment and a host awaiting SSH sign-in need different remedies.

Restart now explains how to proceed in the app or CLI, including when the agent already stopped. Pi and OMP keep Resume
after a temporary read failure. A missing file removes the offer and triggers a notification. An invalid file removes it
silently. If Replace might have started a session, check the session list before trying again. When both are listed,
keep the newer session and delete the original (older) one when ready. If removal was uncertain, wait for the host to
reconnect and check whether the original is still listed. Another Replace could start a third session.

If Dismiss or Try now scrolls completely out of view, pressing Enter on its focused button first brings it into view. If
a retry reveals that an environment is gone, the card keeps the failed result beside the removal advice.

The first draft stalled because another plan cited an undefined terminal scrolling rule twice on the starting revision.
The landing monitor chose to resume on corrected main after #7373. The restored work passed the check without an
exception.

### Open questions and possible follow-ups

I recommend keeping the effort open and planning one small follow-up for failed tab closes. A failed close still leaves
an error that occupies a line above every terminal. Reuse Dismiss there if it can clear the message independently of
retrying the close. Tab operations have separate state and were outside these seven findings.

The retry feedback also covers the host menu. Take over still needs its own progress indication because it negotiates
ownership. Replace can still create a session before discovering the original cannot be removed. Checking first changes
when an agent can start, beyond this wording change. Both issues remain in the feedback queue for separate review.

### PRs

- [#7375](https://github.com/scode/farhelm/pull/7375/changes) Dismiss session messages and see complete launch errors.
- [#7385](https://github.com/scode/farhelm/pull/7385/changes) Retry an unreachable host from the session.
- [#7397](https://github.com/scode/farhelm/pull/7397/changes) Recover from Restart and partial Replace failures.

### Checks run, reused and skipped

- Reused the first draft's GUI results from 5b955b05 because the restored source, tests and images matched and only
  bookkeeping changed. Of 1,580 tests, two failed. After correcting the row selector and the header press test, both
  passed in focused reruns. Reviewed four updated images and passed the full comparison.
- Host retry passed 128 helm checks and a desktop decoder test. Of 674 GUI tests, one exposed a stale Retry menu that
  stayed open. The 31-test rerun passed after the fix. Reviewed six updated images and passed the full comparison.
  Static previews lack live host state, so interactive tests cover Try now.
- Restart and Replace passed 734 GUI and helm tests and three end-to-end cases. Three of 243 supervisor and protocol
  tests expected obsolete wording. All five targeted cases passed after correction. Eleven header and resume tests
  passed after moving the file tests and simplifying the reader.
- Formatting, instruction links, changelog, TODO, delay and spec checks passed with existing warnings. Clippy covered
  affected packages across targets with dependency linting off. Interrupted builds were excluded. Targeted runs cover
  the changed paths, so I skipped unrelated suites.

- After review, 1,100 session list and card tests and the screenshot comparison passed on the new layout. Two Tab
  regressions caught during follow-up were fixed. All 142 navigation cases and 198 card and dismissal cases passed. The
  final keyboard guards change no drawing, so the screenshot comparison still applies.

- After the wording review, 251 supervisor and protocol tests and eight end-to-end cases passed. Both affected tests
  passed again after the final correction for shells.

#### Run references

The recorder ran `cargo nextest run --locked` with package and test filters on Linux. The first draft ran locally, then
the remaining checks used a Linux worker. In order within each group, including retries and failed assertions:

- First GUI selection and repairs — fad6a1f1-406b-4455-96e2-ce1d1ee361f3, cd8fcd55-3cc3-4ed2-900f-cb714a0c950a,
  444260de-f425-4185-a0cf-680b10d5f517.
- Host retry, GUI and desktop — 71f59af4-b7e3-4ab3-a06f-c822a0189968, 971d0fc7-af74-408e-a144-6206390b2be5,
  a821d3d1-1fc5-4367-9ae2-e14244f6d4b5, b8b66111-7327-425f-9c50-67ebb1add133.
- Restart and Replace — 3def3aef-6a4f-4021-9ab7-1a93a8d86db0, 10934144-6874-490a-b962-3011d63ef881,
  b3a0c55d-f88c-403e-9dbb-aa8e79ce8f63 (worker completion verified after disconnection),
  04f2318a-c59f-46f1-8e0e-f00b500516e5, 89028386-d3f8-4b78-bde0-e3bae3db0cf0, f0406d71-cac1-4fb9-a615-4742fa586f45.
- Retry, layout, Tab and card actions — 2462941d-6328-4893-b13a-ece6ca4d6030, 03400c29-83b7-465d-b79e-b64cf5affd30,
  4cd24459-5e17-4a9c-be95-d8d58f4cf3f6, 99641556-d628-465b-806b-22dccec3552c, 75f56ef3-cd65-4ce3-8cd6-afaf73ff9c70.
- Wording and shell correction — 7f2262b9-2163-47b5-8af6-a6b973105901, 230d12a8-8fe4-47b1-9362-b9cd5aca61cf,
  8ad4e478-b8a0-46d6-9679-5c8ef30b18d9.
- `python3 scripts/check-gui-goldens.py` first differences, updates and comparisons —
  d1d72637-dccb-43f2-8b76-5d1711758ece, e342f15f-4fda-4734-88dd-3ec2ff7c28db, d636b504-cf4e-41bb-9d00-925ae22b5a7d,
  8e19d8e0-6450-4b72-93dd-2121322310dc, 8092365f-581d-44df-88ee-9a2dd093e7d5, 7acb951f-68a6-4d4c-8718-182dab6b12f0.
- Interrupted during build or lock wait, excluded — d0ba8b7e-4056-43c1-a783-f24bdd90fa69,
  faea43d7-4081-49b3-a891-9259ab3f0edb, f26e71b7-7dc7-48b9-89bd-af0f6e2173d2, 1d30288d-22dc-41cb-a7b0-98ffef1d4fcf.

Static checks included `cargo clippy --all-targets --no-deps`, `cargo fmt --all -- --check`, `dprint check`,
`git diff --check`, `scripts/check-agents-md.py`, `releasing/check-changelog.py format`, `scripts/todo-picker.py check`,
`scripts/check-test-sleeps.py` and `scripts/spec-for check --warnings`.

### Review outcome

Each draft passed its independent Opus review. The whole stack was reviewed against the spec, then verified via delta
review. The last wording correction for shells was checked locally. The wording review led to seven edits to Restart
messages. The Hosts tooltip keeps the last diagnosis because repeating the progress label there would hide why the host
was unreachable.

### Landing

This round also covers uninstall and update diagnostics. The two plans changed separate messages and reference pictures.
Main had added conversation tracking advice. When a built-in terminal agent hasn't reported its conversation, Restart
now points to Restart with… in the app before suggesting Replace. That lets you try the existing conversation before
starting over. The merged focus rule protects both dictation and session messages against repeated clicks reaching the
terminal underneath.

Independent cross-plan review and the full six-part spec review covered the combined changes and conflict repairs. After
review I clarified the Pi and OMP read-error summaries and three code comments. I also shortened the merged Restart
advice after wording review and updated its tests. I verified those corrections locally. The executor's suggested
tab-close follow-up is already planned under `terminal-links-and-chrome-polish`.

The SSH worker was unreachable. On x86_64 Linux boats, these checks passed through the test recorder.

- On d2265a9d, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib -E …` passed 326 Restart,
  Resume, tracking and installation tests (7de7daf4-ecfd-4681-8ff1-92985323ca1d). `python3 scripts/check-gui-goldens.py`
  matched 892 pictures (529ebc2a-c999-4261-a293-ddc4c34e53a6).
- On 18160080, `cargo nextest run --locked -p farhelm-gui --lib -E …` passed 2,287 session, host, dismissal and
  replacement tests (3c810411-079f-4b2f-a7e2-0ed7cd4a84e9).
- After the final wording and test edits, `cargo nextest run --locked -p farhelm-proto --lib -E 'test(restart)'` passed
  15 tests (c8ab5683-53f1-496c-8c68-89f5671221b7). `cargo build --locked -p farhelm` and
  `bash scripts/test-install-sh.sh --farhelm target/debug/farhelm` passed all 626 installer checks with a Mac fixture on
  Linux (a8184914-2b17-4e34-99f7-660eea02b808).

Reused the earlier runs for unchanged behavior and rendering. The revised Restart advice appears in no reference scene.
Skipped a wider suite and native Mac run because the landing changed no platform code or installation behavior.

Passed `git diff --check`, `cargo fmt --all -- --check`, `dprint check …`, `sh -n scripts/install.sh`,
`shellcheck scripts/install.sh scripts/test-install-sh.sh`, `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format`. Both
`python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check` passed with warnings.
