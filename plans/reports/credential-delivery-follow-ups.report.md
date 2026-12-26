### What this was about

A failed update to Claude's or Codex's API credentials could leave an old GitHub token on the host even after you
removed it in Farhelm. Farhelm now tries both files under the same lock, remembers each success and shows both reasons
in Hosts if both fail. Saving a credential reports the failures that affected that save. For instance, a refusal
updating GitHub after a successful Claude update doesn't turn the Claude save into a failure.

A failed take-over also used to leave sandbox setup free to overwrite a shared file that still held Codex credentials.
Rerunning setup now leaves that file alone. The next full connection updates or removes both agents' credentials.

### Things you should know

- As agreed, Farhelm records that cleanup is due before opening the supervisor connection. If Farhelm cannot save that
  local cleanup record, Hosts says this attempt stopped there. Retry or the next connection can still take over without
  asking again until Farhelm restarts or the connection settings change. An earlier attempt may already have reached the
  host. If the connection then fails, the next full connection can write or remove both files again even if your choices
  haven't changed.
- When GitHub may need work, the API upload gets at most half the remaining time after reserving 5% of the original
  budget for reporting. I chose that reserve so a stalled upload can return its own error. Slow uploads may time out
  sooner. Losing the connection, removing the host or reaching the overall deadline can still end the whole attempt.
- On sandboxes and containers a replacement can succeed while old temporary copies remain. Farhelm warns and retries on
  reconnect. As agreed, GitHub CLI setup waits for cleanup to succeed, so Git may lack its helper even with a new token
  in place.
- After updating, ordinary SSH hosts get the same one-time check for leftover copies at their next connection. With no
  agent API credentials or GitHub token selected in Farhelm, it removes both Farhelm-managed files (the shared agent API
  file and the GitHub token file) and their temporary copies. Anything manually put in those private files can be lost.
  Credentials stored elsewhere are untouched. This doesn't run host setup, change personal Git or agent settings, or
  wake a host.

### Open questions and possible follow-ups

- An ordinary SSH host can still report an install failure when only cleanup failed. Distinguishing the two requires
  changing the supervisor protocol, which you excluded. The plan explicitly left two other feedback items separate. One
  covers existing warnings such as the generic SSH timeout. The other concerns how much of a sandbox or container upload
  error can safely be shown after redaction.
- The Tensorlake guide says the Git helper is ready before cloning. The next docs refresh should qualify that for
  pending cleanup. Code plans leave those pages to the docs workflow.

### PRs

- [#6775](https://github.com/scode/farhelm/pull/6775/changes) preserves Codex credentials during setup after a failed
  take-over.
- [#6781](https://github.com/scode/farhelm/pull/6781/changes) explains why a local save stopped a take-over.
- [#6786](https://github.com/scode/farhelm/pull/6786/changes) separates delivery failures and retries temporary file
  cleanup.
- [#6787](https://github.com/scode/farhelm/pull/6787/changes) checks ordinary SSH hosts once after updating.

### Checks run, reused and skipped

I ran
`python3 scripts/record-test-run.py --runner nextest … -- cargo nextest run --locked -p farhelm-helm --lib -E '<selection>'`
on Ubuntu 24.04 x86-64 with four slots and no retries. The tests used stand-ins and test credentials. No selected test
reported a runtime skip.

- Take-over baseline on `5a052c0c` passed 8 tests (`ad47aaf9-31bc-4385-b7bf-34f56b13841c`). Delivery and identity
  adoption on `c97d2f3c` passed 79 (`f0e17722-5d67-441e-9a8d-887096dd5d56`).
- Take-over and connection deadlines passed 16 on `7e63f565` (`18da44f8-4a36-4816-be61-839a5635efa7`), then 17 including
  an unanswered status check on `f6d96316` (`ed2caf8c-afb1-46ea-a642-5db30689e099`). I reused the latter for the
  manager's deadline cases. The rest of the stack leaves that code alone.
- Delivery and temporary copies on `93fe7c9c` passed 95 of 96 (`784fc842-211e-4408-b68d-ae2f37083e4d`). The no-route
  test failed again alone (`5a6e975a-045f-4101-a19d-1c0b0fd8b99c`). The fixture refused both files but still expected
  only the first error. I changed it to require both reasons. The expanded selection passed 97 on `f7127f64`
  (`ae522fb5-fb7d-4587-9a53-97e3e0757592`).
- The combined upgrade, delivery, temporary copy, take-over and adoption selection passed 182 tests on `1dfbcada`. Run
  `2b6f5c6e-3cd8-45ce-a231-d17cc19bd0d9` covers the interaction between the upgrade and the new delivery behavior. After
  the wording changes all 182 passed again on `028ddbc4`, the same tree as the final draft `652a95ea` (run
  `7212292f-ea2e-4dd0-8e2d-b528cac8bc25`).
- `cargo fmt -p farhelm-helm -- --check`, `dprint check` on changed Markdown,
  `python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` and
  `python3 -B scripts/spec-for check` passed for formatting, fragment layout, test delays and spec consistency. The spec
  checker still reports existing warnings.
- I skipped the full workspace and GUI suites. The executable changes are in the helm, the supervisor edit is a comment
  and the GUI uses its existing warning surfaces. The tests exercise host behavior through fixtures. The changes use
  existing provider operations. The fixtures exercise the actual database upgrade and inject failures that a live
  provider setup cannot reliably reproduce, so I skipped live upgrades and real provider setup.

### Review outcome

Opus at high effort reviewed each draft. I added the removal case after failed take-over, separated local errors from
unanswered status checks and tightened the deadline and refusal cases. I skipped an optional database lookup failure
fixture because an earlier read uses the same columns and isolating the second would require a dedicated test hook. The
fourth code reviewer didn't scan the full rule index. The independent spec reviewers did.

The first two PRs passed spec review. The third was reviewed, then verified by a delta review after correcting the
cleanup timeout and its tests. The fourth was reviewed, then corrected locally to make clear that take-over and upgrade
are examples of when another check can be due. All three whole-stack reviewers cleared `b2adfc16`. Gemini 4 Neon at high
effort raised ten wording issues. I folded the fixes into the second and third drafts, keeping both reasons a take-over
confirmation can expire. The final wording and matching assertions were verified locally against the reviewed rules,
with no new rules routed, and retested on the worker.

### Landing

#### What else landed

Three plans landed together in this round, this one second. The others are `host-setup-update-and-uninstall-follow-ups`
(#6778, #6779, #6789, #6790, #6791 and #6792) and `tailscale-short-name-scoping` (#6782).

Since this plan was started, main had gained `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the
move of many review findings into the user experience effort (#6796) and a note about an unreliable test (#6799),
besides the bookkeeping of the plans. None of that touches how credentials reach a host.

`host-setup-update-and-uninstall-follow-ups` works in the same code that connects to a host. The two fit together:

- A setup or Update that you start yourself and that finds another owner now refreshes the connection. If a take-over
  you confirmed earlier stopped because Farhelm couldn't save its note about the cleanup, that refresh can carry it out
  without asking again. You had already agreed to it, and this plan's message says that the next connection continues
  it.
- Adopt still clears Farhelm's memory of all the credentials the old machine had, and now that plan's saved warning too.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the three plans against each other and against what main gained. They found no bug, nothing that
breaks a rule and nothing that needs a decision from you.

The landing changed three small things:

- The host setup plan and this one each added the next step to the upgrade of Farhelm's database. This plan's step, the
  one-time check of ordinary SSH hosts, now runs after the other. Its tests, the rules and the history say so too
  (#6787).
- One rule now describes more exactly how a delivery keeps later work from overtaking it (#6786). The behavior is the
  same.
- In TODO.md, the entries that this plan finishes are gone and everything main had added is kept.

The reviewers read the first and the third. I made the second after the review and checked it against the code myself.
Nobody else has reviewed it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase, when this plan's database step came
  directly after main's. The results below are from after it, with the steps in their final order.
- The report says that two other feedback items stay separate. They still do. The one about how much of an upload error
  can be shown has moved from the review queue into the user experience effort (#6796).
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left by the executor for the reasons it gives there:

- An ordinary SSH host can still report that credentials couldn't be installed when only the cleanup of an old copy
  failed. Nothing tracks it.
- Credential warnings with unhelpful words, such as the bare "SSH timeout", and the missing reason after a failed upload
  to a sandbox or container. Each has its own review finding.
- The website's page on Tensorlake sandboxes says that Git's helper is ready before the clone. That isn't so while an
  old copy still waits for cleanup. Git in the sessions and checkouts that Farhelm starts uses the token even without
  that helper, so private clones there still work. An older note for the docs writer already says that the page is out
  of date about the helper, but only the draft release note mentions the wait for cleanup.

One effect of a choice in the plan, which you should know in numbers: if a GitHub token is chosen for the host too, the
upload of the API credentials gets about 14 of the 30 seconds. A host that always needs longer than that never gets
them, and Hosts says so.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 877ea011. Merging gives
the commits new ids. The large runs are from d89b33ed, which has the same code. After those the landing changed only
three texts of rules, so I repeated only the checks of the texts.

On the test worker (Linux on arm64), on d89b33ed:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6410 passed, 19 are ignored by
  design (run b8a8fc1c-079d-4c39-ab82-e501d80dda79).
- `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 65473d45-447b-4e28-ab2d-6fcf240f76d3). Every
  step of the second passed (run 1c813d2a-cbdc-4efb-a1a7-b8888358d1ff).

On two rented cloud machines (Linux on x86_64), both on d89b33ed:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7812 passed, 180 are
  ignored by design (run da9ceaf5-977c-47cf-ac3c-6d626ed34856). The tests of both new database steps are among them, and
  so is the test that builds a real container image. One of those that passed checked nothing, because it needs zsh and
  the machine had none.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  ef2435d8-5bfe-41c0-88fc-ad3a0cbabb5c).

On the development machine:

- On d89b33ed: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run 0f7c6f14-8ec1-46c4-b809-1fddf60c1a92). `python3 -B scripts/check-gui-lints.py` and
  `python3 scripts/check-crate-layering.py` passed. `python3 -B scripts/spec-for check` had no errors at any of the
  round's 11 commits.
- On 877ea011, these passed: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Skipped:

- A Mac, a real tailnet, real cloud sandboxes and a real host with an older Farhelm. The tests use stand-ins for all of
  them, so the texts for the Mac and the new checks of a host were not tried by hand.
- The project's own on-demand CI. Landing does not require it.
