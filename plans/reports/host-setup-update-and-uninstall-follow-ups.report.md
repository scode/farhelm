# Host setup, updates and removal

## What this was about

A successful setup could hide the warning that sessions might end at logout as soon as the host row folded. An uninstall
could fail with Hosts closed and disappear from the sidebar. Both now leave a trail back to the host, with different
rules for clearing it.

The same work addresses four other ways host maintenance could go wrong. Setup could replace a newer installation on a
stopped host. A changed host could need a Retry before Farhelm offered Adopt, then inherit the old machine's pause on
automatic updates. A container check could forget a confirmed logout warning or apply the user's choice to a replacement
account. And the Mac instructions for removing Farhelm by hand left its background service running.

## Things you should know

- A setup or Update that finishes with warnings, including an automatic update, leaves an indicator on the folded row
  and a mark on the host's avatar. Open the indicator or choose **Details** in the attention list for the warning and
  any administrator command. Opening Hosts leaves the warning in place. **Dismiss** hides it except in details, even
  across restarts. The exact same list stays dismissed even if the operation changes. A changed command or even new
  wording brings it back. A stale click can't dismiss a different list.
- The warning takes priority over an optional update in the attention list. That host drops out of **Update all** and
  **Always update** there until the warning clears or you dismiss it. You can still update it in Hosts. Required updates
  keep priority.
- A clean setup or Update that ran its steps clears the warning. Adopt clears it and the old advice too. Editing the
  address, using an already running supervisor as is, a failure or an uninstall attempt leaves it alone. Fixing the
  cause directly, including with **Keep sessions running**, doesn't clear the saved setup message. Saving is best
  effort. If it fails, the run still succeeds and its steps carry the advice while available. Configuration transfers
  leave these warnings behind. Automatic updates still log ordinary host and SSH errors.
- The separate container check remembers a confirmed logout risk only until Farhelm restarts or the check resets. An
  unreadable first check stays quiet. After a confirmed warning, an unreadable setting leaves the warning marked
  unverified. An unusable host shows its reason. **Keep sessions running** changes nothing if the machine or account
  changed. Settings and the launcher show the refusal until another check finishes, even if the replacement already
  keeps sessions running.
- With Hosts closed, a started uninstall that fails or disappears now shows **Uninstall failed** or **Uninstall status
  unknown**. Opening Hosts acknowledges the mark and lets you read the outcome even if another run took its place. A
  refusal before starting keeps its dialog or notice. A successful removal can briefly look uncertain if the host list
  and progress arrive from opposite sides of the removal. The next list clears it. The plan accepts this because
  eliminating it would require changing how those updates travel together.
- Adopt ends a failed uninstall's pause on automatic updates and clears its failed mark if still the latest run. It
  leaves an uncertain or superseded mark alone. Finding the old installation running, reconnecting or editing the host
  doesn't end the pause. Starting another maintenance run or restarting Farhelm does.
- A manual Update that discovers a changed identity, or manual Setup or Update finding another owner, refreshes the
  listed host's connection so it can offer **Adopt** or **Take over**. The connection still has to confirm the change.
  Sign-in can come first, duplicate hosts retain their own refusal, and an existing offer stays put. A late answer can
  refresh the connection after an Update planning timeout. Automatic checks don't force a refresh.
- Add and Re-run setup now check the stopped SSH host's installed version at planning and confirmation, including
  container hosts. A newer version stops the install and the message names both versions. A missing program or
  unreadable version allows setup, a failed connection or timeout stops it. Setup still uses a running supervisor as is.
  Development builds and sandbox creation are exempt. There is no new stopped-host owner check.
- All four Mac refusals that suggest manual removal explain why to reboot with window reopening off and leave Farhelm
  closed until removal finishes. Ordinary uninstall stays the first remedy where available. A partial uninstall has
  already stopped the supervisor and keeps its own instructions.

## Open questions and possible follow-ups

- Re-run checks the recorded program and installation destination like Update. A newer copy found only by a fresh PATH
  search can escape that check once Add has recorded the destination. Farhelm doesn't retain how the original program
  was selected. I left the search alone because it could execute an unintended program for someone who supplied an
  explicit path. Retaining that choice would be separate work.
- Ordinary Mac uninstall preserves a custom wrapper in place of the Terminal link. Some existing lock refusals assume
  the link still belongs to Farhelm. I left the link advice for a separate ownership check because this plan covers the
  reboot step and a refusal may lack the information to verify the link.
- The next website refresh should cover the Mac reboot, stopped-host version checks, Adopt and Take over, container
  rechecks and the different lifetimes of warnings and failures in Manage hosts. Code plans leave those pages to the
  docs flow.

## PRs

- [#6778](https://github.com/scode/farhelm/pull/6778/changes) Explain when to reboot a Mac before manual removal.
- [#6779](https://github.com/scode/farhelm/pull/6779/changes) Refuse a downgrade during SSH host setup.
- [#6789](https://github.com/scode/farhelm/pull/6789/changes) Refresh ownership and identity offers and end the old
  pause on Adopt.
- [#6790](https://github.com/scode/farhelm/pull/6790/changes) Check the account before keeping container sessions
  running.
- [#6791](https://github.com/scode/farhelm/pull/6791/changes) Show failed and uncertain uninstalls outside Hosts.
- [#6792](https://github.com/scode/farhelm/pull/6792/changes) Remember setup and Update warnings and their dismissal.

## Checks run, reused and skipped

The runtime checks ran on Linux x86-64 through `python3 scripts/record-test-run.py --kind development`. Rust selections
used `--runner nextest` and `cargo nextest run --locked` with four slots and zero retries.

- Early installation and uninstall checks passed 96 at 68029a47 (2f84cc99-b613-4800-9b8c-ac8d576b8f4b). Provisioning
  passed 563 at 5c3994ef (ebef0edc-aef5-406c-b40c-5fe1565dfc37). The revised refusals and downgrade checks passed 100 at
  1e9d4545 (14480b25-73f6-4b19-ba86-4230b0d3cd76).
- The combined helm and GUI build exited 143 before tests at a09f60c5 (19bdb7e6-5bd6-4c03-9d57-a5b3d297d292). Cause
  unknown. I kept the evidence and split the builds. Helm provisioning, host, container, migration, configuration
  transfer and warning tests passed 818 at 6dc29ade (9ecdf0d1-f0ec-465d-85ed-2aff23eae84c). Follow-up checks covered
  changed container checks at 9fc1f0b5 (46 passed, 073da815-61f8-4941-9dbe-2ebfc296937c) and adoption, duplicate hosts
  and account checks at 8934197e (42 passed, e8d0096a-b8e5-409a-bec4-d4e5767ab6e4).
- GUI tests at ad9adebf passed 642 of 643 (4401fc2f-a086-4f4e-a3a4-8722dc1c8a4a, retained). The new test overlooked a
  reconnect notice that should stay. Requiring both notices passed the exact case (1270af2c-6092-48a1-8f99-3a6811d79afe)
  and 687 related tests at e2ab99fd (ca73a25e-7d2b-487a-97f1-31966241358b). I reused the final 688 host, attention,
  navigation, operation and container tests at 95e234e2 (6a36188b-3e3c-4232-aadd-63f0b592a4ef) and matching
  `python3 scripts/check-gui-goldens.py` scenes `host*`, `*lingering*`, `*attention*`
  (ac2230ff-77e9-47ae-b481-773fb370a3df). The last three wording edits changed no GUI code or captured scene.
- After wording changes, the installation, uninstall, stalled Update planning and stale Dismiss tests passed 98 of 98 at
  57e238f0, the same tree as 536e5032 (155c085a-edc0-4fe8-b07d-59faa4507472). I reused the earlier helm results outside
  these cases because the final changes only touched messages and their assertions.
- To check the changed files and references, ran git diff --check, rustfmt and dprint checks, the changelog format
  check, check-test-sleeps (334 delays accounted for), spec-for check and check-agents-md (zero errors, 379 and 15
  warnings respectively). None of the spec warnings named the final copy edits.
- Installed Mac acceptance needs macOS. Linux exercised message construction only. I skipped unrelated workspace tests
  and on-demand CI because the focused checks cover the changed paths.

## Review gate

Each draft had an independent Opus high review. I corrected issues including duplicate host detection, a stale Dismiss
press and a refusal that could disappear too soon. The separate spec reviews covered all six PRs. The first passed
clean, the second had local citation corrections, and the last four had follow-up reviews of the changes, with a final
local wording correction on the sixth. All five whole-stack spec reviewers passed bbb5963b. The final Gemini 4 Neon high
review found three wording issues. I applied all three in their owning PRs and verified them locally through 536e5032.
No new rules applied. The last changes clarify reboot advice, the Update timeout and a warning that changed or cleared
before dismissal.

### Landing

#### What else landed

Three plans landed together in this round, this one first. The others are `credential-delivery-follow-ups` (#6775,
#6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).

Since this plan was started, main had gained `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the
move of many review findings into the user experience effort (#6796) and a note about an unreliable test (#6799),
besides the bookkeeping of the plans. `keep-typed-messages` concerns chats with agents and shares no code with this
plan.

`credential-delivery-follow-ups` works in the same code that connects to a host. The two fit together:

- Adopt clears both this plan's saved warning and Farhelm's memory of which credentials the old machine had.
- If a take-over you confirmed stopped because Farhelm couldn't save its note about the cleanup, the refresh this plan
  adds after a refused setup or Update that you started can carry it out without asking again. You had already agreed to
  it, and the message about the stopped attempt says that the next connection continues it.

#### The landing's review

Five reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the three plans against each other and against what main gained. They found no bug, nothing that
breaks a rule and nothing that needs a decision from you.

The landing changed three small things:

- One of the review findings this plan fixes, about a failed uninstall that only Hosts reported, had moved into the user
  experience effort (#6796). #6791 now removes it there.
- Two rules now also name tests that already existed, which check them (#6792).
- In TODO.md and the review queue, the entries that this plan finishes are gone and everything main had added is kept.

I made the second change after the review and checked it myself. Nobody else has reviewed it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left by the executor for the reasons it gives there:

- Rerunning setup can miss a newer Farhelm that only a fresh search of the host's `PATH` would find. Nothing tracks it.
- Some refusals on a Mac give advice about the Terminal link that may not fit if you replaced the link with a wrapper of
  your own. Nothing tracks it.
- The website needs a refresh for this plan's changes. Notes for the docs writer cover the Mac restart and the refused
  downgrade, the latter only for Update, and the pause after a failed uninstall. An older note mentions the logout
  warning for container hosts and its button. Nothing yet reminds them of Adopt and Take over, of the new check that the
  button acts on the same machine and account, or of how long the warnings last, apart from the draft release notes.

From the landing's review, left by me:

- If a setup or Update fails, or is still running, with the same advice that an earlier run saved, the open row shows
  that advice twice: once as the saved warning and once in the steps of the run. The plan leaves the display of such
  runs as it was, so I didn't change it. Nothing tracks it.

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
