### What this was about

Two machines can report the same Farhelm ID after a disk is copied. Farhelm could call them the same machine and suggest
removing the working entry. That advice could survive even after the other entry changed IDs.

### Things you should know

Hosts, the progress card and the session card check the ID against the current host list. For two SSH entries you can
correct the address or remove whichever entry you don't want. If Farhelm can't confirm who holds the ID, it offers no
removal advice. A session card that can't refresh shows the refresh error. Setup and Update describe the match when they
checked and tell you to check Hosts before acting. Container checks point to the main window's Hosts panel because
Settings has no Retry or Adopt command.

Deleting a sandbox or container removes that environment and can lose sessions and files stored only there. The advice
offers Delete only for the refused environment itself. It never suggests deleting the other environment or removing the
built-in local host.

Retry on a connected host still drops the working connection. If attempts fail immediately, it tries at 0, 1, 3, 7, 15,
30 and 60 seconds, then every 45 seconds. An already unreachable host gets one immediate attempt before the 45-second
checks resume. As agreed, the extra attempts trade a little load for faster recovery.

### Open questions and possible follow-ups

I recommend one follow-up on Uninstall. If another entry changes IDs, the refusal can still point to that entry and
suggest uninstalling the wrong installation. A failed session operation can also name the old entry. Both were outside
this plan. Check those two messages against the current ID before extending the work. The live views now share a lookup.
Setup and Update need historical wording, so a shared display control wouldn't help there.

The three planned TODOs and two feedback items are resolved. Giving a cloned machine its own ID needs a separate
decision about stored data. The Retry label and launch refusals were explicitly left for separate work. Retry during an
active series currently restarts it. The agreed schedule covers connected and unreachable hosts only.

If the refused entry itself vanishes, setup can still report a read failure and offer Re-run for a missing host. I left
this older case alone because removal is normally prevented during the run.

### PRs

- [#7501](https://github.com/scode/farhelm/pull/7501/changes) documents and tests the existing Retry schedule.
- [#7504](https://github.com/scode/farhelm/pull/7504/changes) checks which host holds the ID before suggesting a remedy.

### Checks run, reused and skipped

All 27 Retry tests passed at `95254018` (run `92498b11`). The first combined command rejected a concurrency flag before
running tests. With the repository defaults all 136 selected GUI and helm tests passed at `d4b2e001` (`be6d8f5b`). After
the registry error fix all five affected tests passed at `4747fbf9` (`549c0c64`). The unreadable case checks the refusal
text and Re-run decision directly. A readable duplicate exercises the full attach step. Clippy on all GUI and helm
targets matched the baseline warnings. Formatting, spec, instruction, TODO, changelog, test delay and whitespace checks
passed.

The final combined run passed all 162 selected tests at `c313271f` (run `fd625593`, same files as `627cdde6`). I reused
Clippy from `f436468e` because only wording and matching test strings changed afterwards. No screenshot fixture showed a
duplicate. I skipped unrelated suites because the changes affect recovery advice and test coverage.

### Review gate

Independent review caught a test that could have measured startup retries and conflicting Retry and Re-run advice when
the registry read failed. Both fixes passed review and tests.

The whole-stack spec review found that setup could discover a duplicate before Hosts did. The first follow-up review
found that a long ID could cut off the remedy after confirmation. The second verified the fix at `f436468e`. All 18
selected tests passed at `4feb325f` (run `e9ef5d83`, same files), including both Add and Update confirmation, the
original refresh count and an ID whose quoted form exceeds the normal error length.

I addressed the wording review's nine findings locally. The advice now distinguishes SSH hosts, makes removal
conditional on Hosts showing the same conflict and tells you to retry if you keep the entry. In saved messages I used
“sandbox or container” to describe what gets deleted. Hosts itself names the specific menu command.

### Landing

This was the only plan in the round. Since it started, the Claude work changed how Farhelm handles late session updates,
and other changes affected the launcher and Settings. None changed which host holds an ID or the Retry schedule. I kept
both sides of the TODO and decision history edits.

The independent cross-plan and full spec reviews found one comment to correct. The host menu also opens from the rail. I
verified that route locally and corrected the comment. The instructions already point to a valid route, so I left the
wording alone.

All 1,079 selected tests passed on Linux x86-64, including the current holder on all three surfaces, setup and Update,
the Podman messages and Retry. No selected test skipped at runtime. Run `fbcc3065-47d4-4429-a2cc-7133560cd574` used
`python3 scripts/record-test-run.py` with four test slots and no retries at `af30c22e`, the tree at `02fe97eb`. I reused
that run at `96cbef82` because only the comment changed.

`cargo nextest run --locked -p farhelm-helm -p farhelm-gui --lib -E 'test(/^hosts::/) | test(/^session_pane::unavailable/) | test(/^manager::tests::/) | test(/^environment::podman_probe::/) | test(duplicate) | test(registration) | test(twin) | test(identity) | test(retry_on_a_connected_host) | test(unverified)'`

Rust and changed Markdown formatting, whitespace, TODO, instruction, changelog and test delay checks passed. I checked
Rust formatting and whitespace again on the comment edit. The final `scripts/spec-for check` found 370 warnings and no
errors. I skipped unrelated runtime suites and screenshots because the rebase changed no executable behavior or
displayed text from the reviewed PRs.
