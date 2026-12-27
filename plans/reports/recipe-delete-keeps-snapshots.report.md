## What this was about

After you switched Tensorlake projects, deleting a recipe could remove its paid build before Farhelm asked whether to
forget a machine in the old project. Cancel left you with the recipe but you had to pay to build it again. You chose to
keep usable snapshots through the question and restore surviving snapshots if deletion fails.

## Things you should know

Farhelm checks the built and prepared snapshots before deleting either. **Delete recipe anyway?** names only the
resources the saved key can't confirm. If you agree, Farhelm checks again and asks again if a different resource is now
in doubt. A missing container image can need its own answer. Neither question puts the current snapshots at risk. The
initial Delete can still cancel work and remove old machines, obsolete snapshots and container images.

Farhelm deletes the prepared copy first. If deleting the build then fails, you can reuse a surviving build, but the next
launch may have to prepare it again. If Tensorlake loses a reply, Farhelm checks what happened. If the check fails too,
Farhelm warns that starting a sandbox may fail and keeps the last known snapshot details across restarts. Another Delete
checks again. A crash during deletion or a failed local write can still leave cleanup pending.

## Open questions and possible follow-ups

No new decision. The existing exception for recipe bases remains. If you save a snapshot as another recipe's base before
Farhelm finishes recording who built it, deleting the original recipe can still remove it. The plan kept the existing
base protections and left that timing gap outside this fix.

## PRs

- [#6940](https://github.com/scode/farhelm/pull/6940/changes) keeps usable Tensorlake snapshots when recipe deletion
  stops.

## Checks run, reused and skipped

- The Linux recorder ran `cargo nextest run --locked -p farhelm-helm --lib` filtered to Tensorlake and environments. The
  first invocation rejected a concurrency flag before testing. In `77bfe10f-f2cc-46e8-be2a-41989eaf2591` one
  cancellation test expected cleanup to succeed during a continuing lookup outage. It now checks cancellation, retention
  and successful retry. It passed alone in `f09f8b31-de99-462a-96f8-b7c66eaf7726`.
- All 423 passed in `1e4f2682-b39a-4664-9d05-dd9f3517c80b`. After review, all 424 passed in
  `fd7ed118-3782-4d37-9977-c14b57151649` at `819c68b1`, including a fresh helm after a lost reply, a failed Rebuild,
  replacement keys and both orders of the container and Tensorlake questions.
- After the wording fixes, all 41 affected tests passed in `ea2c5c26-723e-4b2a-8f19-d87507ca5532`. Reused the rest from
  `819c68b1` because only error messages and the description of consent changed.
- Rust and Markdown formatting, delay checks, agent instructions, changelog validation, spec checks (384 warnings, no
  errors) and `git diff --check` passed. Skipped the full suite and live paid resources. The fake providers let the
  tests lose replies both before and after deletion and verify billing requests directly.

## Review gate

Opus High caught key replacement, delayed Build replies and orphaned preparations. Full spec review caught a recovered
machine missing from consent, a missing provider name and loss of recovery details on restart. All addressed and
verified by delta review. I then clarified locally when a second question keeps the first answer and applied both Gemini
4 Neon High wording fixes to the final error messages.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one eighteenth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`,
`ssh-signin-service-wait`, `hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`,
`mac-moved-app-and-retry-schedule`, `mac-release-test-evidence`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `late-action-bell-notifications` (#6887, #6889 and #6892),
  `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row`
  (#6897), `confirm-old-template` (#6898), `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt`
  (#6906), `confirm-takeover` (#6902), `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905),
  `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).

`sandbox-origin` (#6911) deletes leftover sandboxes, and still spares the snapshots that a recipe is based on.
`delete-empty-tensorlake-without-key`, the last plan of this round, removes entries for sandboxes. Recipes keep their
own records, so the two don't meet.

#### The landing's review

The executor had already checked this plan against the written rules. The landing checked it again in full after the
rebase. Two reviewers shared the written rules between them, and read the code and tests for bugs. One more read all
twenty-one plans of the round against each other and against what main gained. They found one thing that may need a
decision from you, see the leftover about saved keys. The short form of one written rule was no longer exact about which
provider the message names. The landing corrected it, and a comment (#6940). Four more reviewers, who hadn't seen the
first reviews, then read the landing's fixes. One reviewer also asked for a change to the code, which the landing
declined. That is the same leftover.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- If you save a snapshot as another recipe's base before Farhelm has recorded who built it, deleting the original recipe
  can still remove it. The plan left that gap outside this fix.

From the landing's review:

- A saved key that may read a snapshot but not delete it now makes **Delete** fail every time. Before this plan, Farhelm
  offered to forget the snapshot. You can still save another key, or clear the key and then accept the offer. The rule
  you approved says to leave snapshots that Farhelm can reach out of the question, so changing this is your decision.
  The landing doesn't know whether Tensorlake issues such keys. Nothing tracks it.
- If Tensorlake still lists a snapshot while it is deleting it, Farhelm keeps the snapshot as usable, without the
  warning that starting a sandbox may fail. The next Delete settles it. Nobody checked how Tensorlake reports such a
  snapshot, so the landing left it. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the twenty-one plans of this round together. The first reviewers read commit 343f098e. The landing
then made its fixes, which gave commit 747152d3, and the follow-up reviewers read that. Their findings led to two more
fixes in the session launcher, which made 41cb5ec4. Two more reviewers read those and found no bug. They pointed out two
wrong comments. The landing corrected them, which made 880f7b5b, the final version. No test ran again after that.
`cargo fmt --all --check` and `python3 -B scripts/spec-for check` passed on it. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at 41cb5ec4; all 6896 passed, 19
  more are ignored by design (run 09efc331-f530-40ea-885a-ef66ec50043c).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed there too.
- The tests of the part that starts the desktop app, `cargo nextest run --locked -p farhelm-desktop --lib`, with the
  fixes; all 207 passed (run 20129108-4e4b-43f5-a3bb-6855c301c0f8). That part didn't change after it.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, at 343f098e. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  6bf73cea-5dab-474a-a4ed-b64f0ece7ecb). Every step of the second passed (run 6e608680-3fb4-4f47-a3e5-7ddc17fcfa11).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 343f098e; all 8149
  passed, 182 more are ignored by design (run d0b452f9-320a-407d-90ef-1669b71070d9). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- After that run the landing's fixes changed two parts outside the app: the startup messages (tested above) and one line
  in how a host connects. The tests of connecting and setting up hosts,
  `cargo nextest run --locked -p farhelm-helm --lib` with a filter for them, ran with the fix; all 776 passed (run
  71e6f911-24ee-43c3-9d10-9ed3369b9168).
- The reference pictures of the app, with the fixes: `scripts/boat/boat-tests.ts goldens`; all 822 match, so none had to
  change (run 850750e1-cdf7-458c-b7f6-6e3f304ab558). The two later fixes change when a message shows, not how anything
  looks.

On the development machine, at 41cb5ec4, these passed: `python3 -B scripts/spec-for check` at each of the round's 24
commits, `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-crate-layering.py`,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
`python3 -B scripts/test-gui-agent.py` passed at 343f098e (98 tests of the tool with which agents drive the app, run
195eb194-9061-4f0f-8870-90b283d118aa). At 41cb5ec4 `python3 -B scripts/spec-for check` reports 0 errors and 384
warnings, and `dprint check` (Markdown formatting) passes on the changed files, except three that main already had
unformatted.

Earlier runs that failed, and why:

- The landing's new test for the Undo notice didn't compile at first (runs 85c791aa-fe43-410c-bba5-8bb15b49cdce and
  9625c3ef-de55-42d7-87d8-6386c9c531da, and a `cargo clippy` run on a cloud machine, which has no run id).
- Then it failed, because the name it used was too narrow to need scrolling (runs 21ab679f-04e9-4532-89ca-1227b3f5e4bd
  and c00c6584-a0a9-492b-8481-69ef646ebb6d). The landing corrected the test.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
