## What this was about

The review queue holds problems that code reviews found and nobody has fixed yet. On 2026-12-24 you went through part of
it and dropped 197 of them, through eight answers:

- 90 rare and harmless glitches
- 38 that were wrong (7) or already decided (31)
- 26 about tests that can't catch what they claim to
- 16 about agent behavior that no agent has been seen to show
- 12 very rare cases whose result would be serious
- 8 faults in your own tools
- 6 internal loose ends
- 1 about stray input

They still sat in the queue as if they waited for a plan. This plan took them out, all in one pull request, as you
asked.

Nothing changes for someone using Farhelm.

- All 197 decisions moved from the open ledger to its archive. Each is unchanged, apart from the line that says what
  became of it.
- Their 197 files and their entries in the queue's index are gone. None had been removed earlier.
- 839 findings remain in the queue, and the index lists each of them.
- One comment on a test pointed at a dropped finding. It now points at the note in the code that explains the same
  leftover.

## Things you should know

- **Almost all dropped findings describe something real.** Only 7 of the 197 were found to be wrong. 31 more repeat
  something you had already decided to live with. The rest are only not worth your time now. The archive keeps each
  one's assessment and your answer. From now on the full text of a finding is only in the repository's history.
- **One promised rule sentence is still to come.** With the answer about wrong or already decided findings you also
  approved a sentence for the rule on link warnings. It isn't part of this plan. The decision on another finding still
  carries it, and that one has no plan yet (`dot-lookalikes-missing-from-table.md`).
- **Other records still name some dropped findings.** Council decisions, earlier plans, a report, the review history and
  eight findings that remain in the queue do. I left them alone, as the plan says, because they are records. The names
  can be looked up in the archive.

## Open questions and possible follow-ups

None.

## The PRs

- #6162: drop the 197 settled findings from the review queue.

## Checks

Run:

- A comparison with the starting commit: every decision is in exactly one of the two ledgers with the same text, exactly
  the 197 selected findings' files and index entries are gone, and the index matches the files that remain. The code
  reviewer repeated this with a script of their own and got the same result.
- `cargo fmt --all -- --check`, `scripts/spec-for check` and `scripts/check-agents-md.py`: passed, with no errors.
- `dprint check` on the open ledger and the queue's index: passed. The archive doesn't pass it, as before this change.
  The added entries do.

Skipped:

- All product tests. The only change in the code is a comment on a test.

## Review gate

- Code review (Opus, high effort): no findings.
- Spec-compliance review of the whole change: reviewed clean at the delivered revision. No rule, script or code comment
  refers to a dropped finding any more.
- The review of in-app wording was skipped, because no text in the app changed.

### Landing

#### What else landed

This plan landed first in its round, just before two others: `warn-sessions-end-at-logout` (#6138, #6155) and
`removed-credentials-stay-removed` (#6136, #6137, #6149, #6158, #6159). Both take findings that they fixed out of the
same review queue. None of them is among the 197 that this plan drops.

Main had gained the approval card and question warning plans since this plan was built (#6150 to #6153, #6144, #6145,
#6146 and #6148) and one note about a decision (#6167). They took 7 more findings out of the queue. So 832 findings
remained right after this plan, not the 839 in the report, and 823 after the other two.

The rebase met conflicts only in the lists of findings and decisions, where I kept both sides.

#### The landing's review

One reviewer checked the plan against the written rules and compared the queue, its index and both ledgers before and
after. The same 197 findings are gone as before the rebase, each decision is in the archive with its text unchanged, and
the index matches the files that remain. The reviewer found nothing to fix in this plan.

One of the 197 needed a closer look, because another plan of this round touches what it describes. It said that a host's
setup or Update fails when the host's login service has stopped answering (`linger-timeout-fails-update.md`). You
dropped it as rare and harmless, and its assessment said that Farhelm already handles the usual case, where the
service's own tools give up after about 25 seconds. `warn-sessions-end-at-logout` would have made that untrue, because
it can ask the service twice, and the step didn't have time for both. I gave the step more time there (#6138). So the
usual case is handled again, and your decision to drop the finding still holds. This comes from reading the code; nobody
has reproduced it.

#### Leftovers

None from the landing. Two points from the executor's report still stand. The sentence that you approved for the rule on
link warnings isn't written yet: it belongs to another finding, which stays in the queue and has no plan yet. And older
records still name some of the dropped findings. The executor left those alone, as the plan says, because they are
records and the archive explains the names.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit ada01d46. Merging gives
the commits new ids on main, which has meanwhile gained planning documents and a change to seven entries in the list of
review decisions (#6174). The tests ran on two earlier commits. Commit bea98222 has all three plans without the
landing's fixes. Commit 07aa4ed1 adds them, except for the last finding that left the review queue, so it differs from
ada01d46 only in the lists of findings and decisions.

On the test worker (Linux on arm64):

- All unit tests of the helm, `cargo nextest run --locked -p farhelm-helm --lib`, on commit 07aa4ed1; 2393 passed, and
  the 2 others are ignored by design (run df01325a-87b3-4c7b-8e27-eb9fe9ec5041). Three of the 2393 (two host setups and
  the end of a running session's process during an uninstall) skipped themselves, because the program they need wasn't
  where they look for it.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`, on commit 07aa4ed1, and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`, on commit bea98222; both passed.
- These ran on commit bea98222. They still count, because the landing's only change to the code is how long one step of
  a host's setup may take:
  - the unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
    5336 passed, with the same three skipping themselves, and the 15 others are ignored by design (run
    6736a24b-8f89-4c03-9b2b-16191e5bb50a);
  - the unit tests of the desktop app and of the terminal's data model,
    `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5381 passed, and the 19 others are ignored
    by design (run dc4077a0-d5e9-4186-9755-3cc2e9ba1540);
  - 192 end-to-end tests of listings, agents' requests, new sessions, uploads, chat sessions, starting and stopping,
    duplicate hosts and old container sessions,
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(agent_listing_real_stack|agent_relay|host_creates|direct_agents|direct_viewer|session_lifecycle|structured_launches|merged_hosts|containerized_sessions)::/)'`;
    all passed. One of them skipped the part that needs zsh (run 9160c6be-f941-46c6-a0a4-f7b534ee9ffd);
  - the test with a real container, `cargo nextest run -p farhelm --test e2e -E 'test(/^podman_environments::/)'`;
    passed (run 57a03b19-bc38-41c4-9d6c-814a6f9f6646). It sets one up, delivers an API credential, uses it, pauses and
    resumes it, and deletes it;
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    e53ae7c4-2e1a-450a-9e58-13733ab24b55).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit bea98222; all matched (run
  1cf222d1-6e53-40bb-bbc6-6eaeb9e44fd6). They still count, because the landing's fixes change nothing on screen.
- `python3 -B scripts/test-gui-agent.py`, which tests a development tool that no plan here changes, passed on commit
  07aa4ed1 and then failed once on commit ada01d46, when the machine was very busy. I didn't keep that run's output, so
  I can't say which of its tests failed. It then passed six times in a row on the same commit (the last run is
  bdaffdcf-f05b-4c4e-b9f1-35d0e16617ad).
- These passed on commit ada01d46: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the plans' documents, except the archive of triage decisions, which
  fails on main too.

Skipped:

- A real setup of an ordinary host, although `warn-sessions-end-at-logout` changes one step of it. The two tests that do
  one skipped themselves on the test worker, because the built program wasn't where they look for it. They would not
  have tried the changed step, which they replace with a stand-in. Unit tests cover that step with a stand-in for the
  system's own tool.
- Turning the setting on that keeps sessions running after logout, on a real account, and watching sessions end without
  it. That would change a machine's login settings.
- A real Tensorlake sandbox, because it costs money.
- A take-over of a real SSH host. No test does that, and unit tests with a stand-in for the connection cover the changed
  steps.
- The real app, driven from outside. The new warning is covered by unit tests and reference pictures.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.
