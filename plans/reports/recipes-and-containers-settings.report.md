### What this was about

Some pages in Settings, and a few related places, did not show the current state. While a container recipe was being
prepared, its row could still show the old problem. A credential you added while a recipe was open for editing was not
on offer when you came back. A message about a failed cleanup stayed after the item was gone. With compact rows on, a
session whose sandbox or container could not be deleted still said that the host was being deleted. And a click or key
press on Build snapshot could start a paid rebuild you had not chosen, if the button changed just before the press. On
2026-12-24 you decided to fix all ten findings behind this. Everything you decided is now done: nine in this plan, and
one that an earlier plan had already fixed. Three findings have a second part that nobody has decided; see below.

### Things you should know

**Paid snapshot builds**

- Build snapshot, Rebuild snapshot and Retry now act only once the screen has shown that button for that recipe. This
  holds in Settings → Recipes and in the New sandbox form. A press that comes too early is dropped, not repeated later.
- When a recipe is added, removed or moved, or its build button changes, all the build buttons in that list ignore
  presses until the next screen refresh, a fraction of a second. That includes a recipe without a build button, because
  the buttons below it move when it comes or goes. The plan spoke only of the buttons; a reviewer found this case.
- One gap stays. If only other text in a row changes, such as a warning that appears, the build buttons below move by a
  line and are not held back. A click at that very moment could then land on a paid build you did not mean. This was so
  before. The spec-compliance review found it by reading the code, and nobody reproduced it. I left it because you
  accepted on 2026-10-10 that input in the fraction of a second before the screen updates can act this way (R-5NHH8).
- One existing test was meant to stay as it is, but got one line that shows the button before the click. It pressed a
  button that had never been on screen, which is now refused on purpose.

**Recipes and containers**

- A recipe changed to a base that only runs in containers still says that the base or packages changed since the
  snapshot was built. It no longer tells you to rebuild a snapshot that can't be rebuilt.
- While a container recipe is being prepared, the host's line in Settings and the launcher's note say "Preparing…"
  first. If the host can't be used, the reason follows. An outdated image or an earlier failure is left out until the
  work ends.
- A container you deleted can no longer come back when an older list answers late. An earlier plan had already fixed
  this in #6449, so this plan only added a test for a related case: a host check that fails after the deletion still
  shows its reason.
- The message about a failed or slow deletion goes once a later list no longer has the item. For sandboxes, the list
  that Farhelm reads by itself right after a deletion fails or takes too long doesn't count, so that you can read the
  message. The cost: after a slow deletion that has just finished, the message can stay until you press Refresh. If a
  sandbox appears in or leaves Hosts just after that, Farhelm reads the list once more by itself, and the message can
  then go sooner.

**Three findings stay in the review queue, cut down to what nobody has decided**

A later review had added a second problem to each of these after your decision. The part you decided is fixed. I kept
the rest as a finding for a later triage:

- After a recipe is changed to a container base, its old snapshot stays in the Tensorlake account, where, by Farhelm's
  own texts, its storage is billed. Only deleting the recipe, or changing back and paying for another build, removes it.
- When deleting a leftover container takes longer than 20 seconds and then succeeds, the container stays listed until
  you press Refresh.
- After a sandbox or container failed to delete, the card over its open session is still headed "Session unavailable —
  host being deleted".

### Open questions and possible follow-ups

- The three remaining findings above wait for triage. I left them because each needs a decision about what Farhelm
  should do, and your decisions don't cover them.
- Nobody has tried this in the running app. Everything was checked with automated tests of the app's screens against a
  simulated helm. Real sandboxes would cost money, and the timing cases can't be produced by hand reliably.

### The PRs

- #6683: a paid snapshot build starts only from a button that was on screen.
- #6684: no advice to rebuild a snapshot that can't be rebuilt. Also an internal tidy-up of how the app writes the build
  request, with no visible effect.
- #6685: "1 CPU" instead of "1 CPUs" in the launcher's recipe list and a host's details.
- #6686: a running preparation shows first, in Settings and in the launcher.
- #6687: an open recipe editor offers credentials added meanwhile.
- #6688: keyboard focus stays on a leftover container's Delete while it runs. Also a test that a host check that fails
  after a deletion still shows its reason.
- #6689: the message about a failed or slow cleanup goes once the item is gone. For this, the helm's list of leftover
  containers now also gives the ID of each host, not only its name.
- #6690: compact rows say "Deleting…" or "Delete failed".

### Checks

The PRs were finished on an older `main`. I then moved them onto a newer one without changing any PR's own lines, and
ran these again on the final state, on Linux:

- `cargo nextest run --locked -p farhelm-gui -E 'test(session_list::) | test(settings::) | test(launcher::) | test(hosts::)'`:
  2522 of 2522 passed, run `70a90a96-4141-4061-a8bf-10b11aa0e338`.
- `cargo nextest run --locked -p farhelm-helm -E 'test(leftover)'`: 14 of 14 passed, run
  `fe57d09b-c84e-4fac-a601-35c515a7e97b`.
- `python3 scripts/check-gui-goldens.py`: the app's reference pictures all match, run
  `4838a152-515e-49c3-93c4-715d84d809ac`.
- `cargo clippy --locked -p farhelm-gui -p farhelm-proto -p farhelm-helm --all-targets -- -D warnings`: clean.
- `cargo fmt --all`, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check` and
  `python3 releasing/check-changelog.py format`: no errors.

Run only before the move: with the new protection against early presses on the build buttons switched off, the six tests
written for it fail, as they should (runs `4924812c-2598-4d2c-b890-986eb6c19b3f`, `0c735126-b25a-4d1d-af30-cc9af26a7841`
and `2faa7bab-a9da-4170-a714-da363d524a77`). So does the focus test of #6688 without its fix (run
`7004fcad-af23-4924-9777-2ba78261090d`). The move changed neither the protection nor these tests.

Two runs before the move failed because of my own new tests. One did not compile, run
`bc9535e4-a6a7-430c-925d-7ec729a91699`. In the other, a test clicked beside the button, run
`6a35d904-26d6-4707-acb9-3e834890a656`. I corrected the tests, not the code.

Reused: only the runs with the protection switched off, for the reason given there.

Skipped, with the reason:

- The rest of the helm's tests and all of the supervisor's: only the list of leftover containers changed in the helm,
  and nothing in the supervisor. The type that carries the list is shared, and the app's and the helm's tests above
  cover both ends of it.
- The app's tests outside the sidebar, Settings, the launcher and Hosts: no behavior they cover changed.

### Reviews

- **Code review** (Opus, high effort), once per PR. It found no bug that a user would meet, apart from the case above
  where a recipe without a build button comes or goes, which is fixed. The rest were tests that proved less than they
  claimed, unclear comments and notes that pointed at removed findings. All of it is taken.
- **Spec-compliance review**, for each of the four PRs that changed a rule at that point, and then for the whole stack.
  The four were clean, with one remark that asked for no change: the gap described above under paid snapshot builds. The
  whole stack needed one correction, in #6688: the rule about leftover containers now also says that focus goes to
  Refresh when a finished Delete, not only a refresh, takes the container off the list (R-DNXMR). The plan did not list
  this edit. It follows the rule for leftover sandboxes and records what #6688 does. A limited second review of the
  correction was clean. I did not repeat the review after the move onto the newer `main`: the PRs' own lines are the
  same, and no rule they rely on changed there. A fresh agent checked the move itself and found no conflict with what
  `main` had gained.
- **User-facing text review.** Done, with no wording changed. The tool it needs is signed out on the machine where the
  PRs were built, so I blocked on it, and the landing monitor ran the review on its own machine (Gemini 4 Neon, high
  effort, over all eight PRs). It made one proposal: on a compact row, where a screen reader hears only the name of the
  row's clock icon, say "Deleting sandbox…" and "Sandbox delete failed", or the same with "container", instead of
  "Deleting…" and "Delete failed". The landing monitor decided on your behalf not to take it. The normal row and Hosts
  use the short words, so one state keeps one name, and the rules approved with this plan quote them (R-4S0RT, R-HH78C).
  The clock's help already says that it is the session's sandbox or container.

### Landing

#### What else landed

Six plans landed together in this round.

- After it: `screen-readers-hear-changes` (#6660 to #6670); `screen-readers-reach-controls` (#6651 to #6659);
  `launcher-finds-agents-and-models` (#6649, #6650, #6682, #6704, #6705, #6707, #6710 and #6711);
  `replies-match-session-changes` (#6712 to #6720); `agent-commands-answer-cleanly` (#6698 to #6703).

Three of the other plans meet this one, without conflict:

- `replies-match-session-changes` stops Farhelm from opening a session by itself while its sandbox or container is being
  deleted, or after that deletion failed. This plan makes the compact row say so.
- `screen-readers-reach-controls` puts focus back when a screen reader moves it behind a dialog. This plan's own moves
  of focus are not affected.
- `launcher-finds-agents-and-models` changes the launcher too, but not its note about a host.

Main had gained all fifteen plans of the round before this one (#6540 to #6695, with gaps). One of them,
`launcher-environments-explain`, had rewritten the launcher's note about a container host that can't be used, and put
the host's problem first. You had decided for this plan that a running preparation comes first, in Settings and in the
launcher. I joined the two that way in #6686, and the rule about the note (R-2D97P) now says so. While I checked the
round, you merged two more fixes in the app. #6734 ignores the later clicks of a double-click on permission requests,
forms and approval cards. #6739 puts the warning at the top of the question about importing settings. Neither touches
what this plan changes. The rest that main gained is one small correction to a message, and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all six plans against each other and against what main gained, partly in samples. They worked by
reading, before #6734 and #6739 came in. I read those two against the round myself. They found no broken rule, no bug,
and nothing that needs a decision from you.

The landing changed two things in this plan:

- **A finding that this plan had shortened is now settled and gone.** It was about the heading "Session unavailable —
  host being deleted" over a session whose sandbox or container failed to delete. `session-pane-cards-offer-help` had
  meanwhile fixed that heading on main (#6600). I removed the finding from the review queue and noted the fix in the
  triage archive (#6690).
- The rule about the launcher's note didn't list the test that checks it. A reviewer noticed, and I added it (#6686).

These corrections change no behavior, so I checked them myself and did not ask for another review. No words on screen
changed at landing, so the wording review was not repeated.

#### What changed in the report

- **"Three findings stay in the review queue"**: two do. The third, on the card's heading, is fixed as described above.
- "The four PRs that changed a rule" are five now, because #6686 changes the rule about the launcher's note too. The
  plan did not list that change. It follows from your decision.
- "No rule they rely on changed there" and "without changing any PR's own lines" were true of the executor's own move,
  not of the landing's rebase, as said above.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main,
  also those it calls "final". The results below are from after it.

#### Leftovers

The executor left two findings for triage, and both still stand. Each needs a decision from you about what Farhelm
should do:

- The old snapshot of a recipe changed to a container base stays in the Tensorlake account, where it is billed.
- A leftover container that takes longer than 20 seconds to delete stays listed until you press Refresh.

The executor's gap about paid builds stands as well: if a line of text appears above a build button just before a click,
the click can land on another recipe's button. It was so before this plan, and the executor left it because you had
accepted that kind of input. A landing reviewer looked at it again and agreed that it is not new. Neither the executor
nor I tried this plan by hand in the running app. The landing's reviewers added no leftovers.

#### Checks

Checks run now, on the six plans of this round together. What lands is the content of commit 581f6aec, which includes
#6734 and #6739. Merging gives the commits new ids. A few runs are from earlier states of the round, and each says so.
Between those states and 581f6aec, the landing changed only tests, comments, the text of rules, a release entry and
review records. The only other difference is #6734, #6739 and a TODO entry from main. Both of these PRs change only the
app. #6741 reached main while this round was landing and is not in 581f6aec. It changes only an explanation in
`vendor/README.md`, next to one that `screen-readers-hear-changes` adds, so I rebased the plans that were still to land
and kept both texts. What lands otherwise equals 581f6aec. After that rebase I repeated only the checks that read the
documentation, and they passed.

On the test worker (Linux on arm64):

- On 581f6aec: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6277 passed, and
  the 19 others are ignored by design (run 16b1f8bc-52a9-4768-8463-b4b42adf1d0a).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On an earlier state, 9c6722f2: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the first, 48 passed, and the one that pastes
  is always skipped on Linux (run ca8e533b-a334-4799-9f7b-49e21540c289). Every step of the second passed (run
  77df37e3-720b-4946-a460-3254976e628e).
- On an earlier state, 0274a3b7: Farhelm's own tests of the interface toolkit,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the test files that
  `.agents/validation.md` lists; all passed (run c72167ce-c649-4714-b044-3162b98dc9cd). The toolkit has not changed
  since.

Two earlier runs of the app's tests, while I fitted the plans to main, failed: 5 of 6274 tests (run
b68987b9-7795-43fe-986b-eb5399ac1d86), then one (run 582861ab-1900-439c-a1a2-a13c6b5af790). These tests, some from main
and some from the plans, still expected what one side alone did. I adapted them, and they pass in the run above.

On a rented cloud machine (Linux on x86_64):

- On an earlier state, fa014cc6: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7654 passed, one failed, and the 180 others are
  ignored by design (run 2630b34c-4530-4b36-b402-10fe82e6406b). The end-to-end tests are among them, also the one that
  builds a real container image. One of those that passed checked nothing, because it needs zsh and the machine had
  none.
- **The one failure is a known fault in a test, not in this round's work.** The test is
  `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`. It looks too early whether tmux has moved its
  program to a place of its own, and fails before it reaches what it is about. FLAKES.md and TODO.md already describe it
  with that cause, and no plan of this round changes the test. On the final tree I ran it alone on the same machine, and
  it passed (run b73f8a20-da23-4c37-a02b-e8039bc9175a).

On a Mac hosted by GitHub, started for this landing because `screen-readers-reach-controls` changes how the interface
toolkit reports to a screen reader on each system:

- On 581f6aec: the tests of the app, of the desktop program around it, of the terminal's text model and of the key
  mapping, `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`
  (run 75456827-84eb-4da1-8d91-26f5a3ce2ca9). It started 6653 tests, left out the 19 that are ignored by design, and
  ended as a success. GitHub's copy of the log lost lines, the closing summary among them: it shows 5543 of the tests
  passing and none failing, so for the rest the evidence is the run's own successful result. Also the tests of the
  interface toolkit's Mac part, `cargo test --locked -p gpui_platform_macos --lib` (run
  63521959-de1d-4184-b6dc-7410d9c94129): 23 passed, and one is ignored because it needs someone logged in at the Mac.
  Both are in GitHub's run 51893164635.

On the development machine, all on 581f6aec:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  497ffb48-2eb8-45f3-93b7-e2e9119ca8c7).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  843c9257-f174-43b9-9ff7-c1598ee7f79d).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 51 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. Farhelm's patches to the interface toolkit
  still rebuild the changed files from the originals.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
