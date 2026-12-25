### What this was about

Farhelm keeps one Tensorlake API key. After you saved a key of another Tensorlake project, Farhelm read every "not
found" as proof that a sandbox, a recipe's unfinished build or a snapshot was deleted. It then forgot things that went
on running and costing money. On 2026-12-24 you decided that Farhelm must remember which key each of them belongs to,
ask before it saves a key that can't see some of them, and let you forget an entry only after a warning.

The plan also fixes eleven smaller Tensorlake findings from the same triage. One failed status check ended a paid
snapshot build, a sandbox start or a Resume. Some failed setups and deletions gave advice that could not work. A
snapshot could be left behind while its build machine shut down.

### Things you should know

**Replacing the key**

- When you save a different key, Farhelm first asks Tensorlake about everything it has recorded there. If the new key
  isn't confirmed to see all of it, a question names what is in doubt, and nothing is saved until you answer. An outage
  leads to the question too, because Farhelm then doesn't know. The check can take up to 20 seconds.
- The question comes in Settings → Tensorlake, in Settings → Credentials, and when closing Settings saves the key. A
  configuration import has to wait until it is answered.
- Another key of the same project normally needs no question. Two cases still lead to one, because only the old key can
  tell: something was already deleted outside Farhelm, or Farhelm asked Tensorlake for a sandbox and never learned the
  result.

**Deleting what no saved key can confirm**

- **Delete sandbox** in Hosts, or the recipe's Delete, first fails with the reason. It then offers to forget the entry,
  after a warning that it may still exist and cost money. As you decided, the offer also comes with no key saved, or
  with one that Tensorlake rejects. It never comes from an outage.
- Forgetting deletes nothing at Tensorlake. A sandbox that still exists also keeps the agent and GitHub credentials
  Farhelm gave it. Two rules said that only for containers dropped by **Forget this host**, and now say it for sandboxes
  too (R-42X20, R-S8F1D).
- **Sandboxes from before the update:** Farhelm doesn't know their key until a saved key reaches them. One that you had
  already deleted outside Farhelm can therefore need the extra question once.
- If you cancel the question about a recipe, a snapshot that was not deleted stays in use. The code review found that
  the first version would have thrown it away. A snapshot the saved key could see is already gone by then; see the
  second open question.

**Building a recipe after the key changed**

- A build machine left over under the old key no longer blocks the recipe. Farhelm builds beside it and tries to delete
  it again at every build. As you accepted, it may cost money beside the new one until its own key is saved again.

**Builds, starts and Resume**

- A dropped connection, a server error or a rate limit no longer ends a snapshot build that is under way, a sandbox
  start, a Suspend or a Resume. Farhelm keeps checking until the time limit each of them already had, then reports the
  last error. One failed check can still end a build at its very start, while Farhelm clears leftovers and checks that
  the build name is free. No new build machine exists then, so nothing paid is lost. The plan kept it that way.
- Resume on a sandbox that is still suspending is refused at once, and says to try again once the suspension finishes.
- Setup uses a snapshot that another build finished in the meantime, and doesn't pay for a second one.
- "Run setup again" now appears only where it can help. If the sandbox is gone, the message says to delete the host.
- **A build can now fail where it used to wait.** Before a recipe builds, Farhelm shuts down a leftover build machine
  and waits for that, so that a snapshot written at the last moment is deleted too. If the shutdown takes more than 30
  seconds, the build fails and has to be started again. Another launch of the same recipe can wait up to 30 seconds
  longer.

**Containers**

- Sandboxes and containers share the message for a launch that failed and whose new machine could not be cleaned up. It
  now names the container and **Delete container** where it used to speak of an "environment".

### Open questions and possible follow-ups

- **Is it acceptable that a forgotten sandbox keeps its credentials, and should the question say so?** If the sandbox
  still exists, it keeps the agent and GitHub credentials Farhelm gave it. You accepted that for containers dropped by
  **Forget this host**, but were never asked about sandboxes. Three rules now say it, or name the forgotten sandbox as
  an exception to "removing a sandbox host deletes the sandbox" (R-42X20, R-S8F1D, R-NJ35R). The options:
  - Accept it and leave the question as it is. It warns about cost only.
  - Accept it and add one sentence to the sandbox question: revoke the credentials if someone else may have the sandbox.
    **Forget this host** already says that. The cost is a longer question. I recommend this.
  - Also try to remove the credentials before forgetting. Farhelm connects to a sandbox over SSH, without the Tensorlake
    key, so this could work while the sandbox still answers. It can't be guaranteed, so the warning would still be
    needed, and it is new work.

  The recipe question doesn't need the sentence, because a recipe's build machines get no credentials. I left this
  because you approved what these questions warn about, and credentials are not in it.
- **Should the question about a recipe say that part of it is already deleted?** The recipe's Delete first deletes what
  the saved key can see, and asks only about the rest. If that included the current snapshot, the recipe needs a new
  build even after Cancel. That happens when you rebuilt the recipe under a new key and only an old build machine is in
  doubt. I recommend adding one sentence to the recipe question that says so. If you also want the credentials sentence
  in the sandbox question, one follow-up can do both, with one wording review. I left it because it came up only in the
  last check of this report, and new wording needs another wording review.
- **What Tensorlake answers for another project's sandbox was not tested.** That needs a second Tensorlake project. The
  fix doesn't depend on it: neither "not found" nor a refusal ends a record under another key. I recommend leaving it
  untested.
- **One wrong piece of advice is left, in a rare case.** If a recipe is rebuilt with a larger disk at the very moment a
  host is being set up, the failure can still say to increase the recipe's disk size, which doesn't help. Running setup
  again gives the right advice. I left it because it needs that exact overlap and corrects itself. I recommend leaving
  it as it is.

### The PRs

- #6351: a snapshot build survives a failed status check.
- #6352: so do a sandbox start, a Suspend and a Resume, and their messages no longer name a host that isn't there.
- #6353: Resume on a suspending sandbox is refused at once.
- #6354: the helm's log says which storage error broke a recipe's rebuild or cleanup.
- #6355: setup uses a snapshot that was finished meanwhile, and the advice for a snapshot too large for the host works.
- #6356: "run setup again" only where it helps.
- #6357: snapshots written while a build machine shuts down are deleted too.
- #6432: Farhelm remembers which key reaches what.

### Checks

The slow checks ran on a rented Linux machine, against a fake Tensorlake with two accounts. The stack was rebased onto a
newer main when work resumed. All of these ran after that, except the deliberate breaks, which say so.

- All unit tests of the helm, the app and the messages between them: 8747 passed, 22 skipped; run
  `6fab90c9-4064-44fb-a642-f13d0aa6ab68`. Three tests in it did nothing, because they need a built Farhelm. They were
  run on their own afterwards and pass: setting up and updating a host over SSH, and stopping a running terminal at
  uninstall (run `4ad678c0-4c2e-489f-9d7f-dfe76d8b41a5`), and setting up the same machine (run
  `348f61d9-54ec-4ed8-8af5-435d9ec790d5`).
- After the last wording fixes, each PR was built and tested alone, from the last one down to the first, on the tests
  for Tensorlake, setup, environments and the helm's interface, and for the last PR also the app's settings tests. All
  pass:
  - #6432: 1798 passed; run `10de584b-7f98-4af5-9b03-c22bb4d84e76`. Since then one comment changed.
  - #6357: 961 passed; run `6395b7f6-d803-4264-b6df-c0657ad6bd35`.
  - #6356: 958 passed; run `e814a304-c0fa-4406-884e-f62a7badf6f0`.
  - #6355: 957 passed; run `5ac76256-aca5-4b94-8178-881893317904`.
  - #6354: 955 passed; run `a3f60005-3f35-4e0e-88b1-ea318b54f2de`.
  - #6353: 953 passed; run `e4a6307f-e587-4c4e-ae00-cc7c0705375a`.
  - #6352: 952 passed; run `4cd6a49f-b676-4a3d-ba51-ee6f45c8cb95`.
  - #6351: 946 passed; run `1ca2469e-3439-450d-b801-a5cb1e7ac592`.
- Earlier runs of this kind failed in the middle PRs: two lines of one test had ended up in another, and one test still
  expected the old wording. The last PR hid both, so the whole stack had passed. Both are fixed.
- The app's reference pictures of hosts, settings, dialogs and questions (`check-gui-goldens.py`, on the development
  machine): all match; run `d816c0f6-945b-4d79-9a61-13e7ab19573c`. There is no picture of the new questions themselves.
- That the new tests notice a break: before the rebase I broke the key handling in twelve places, one at a time, and at
  least one test failed each time. Not repeated, because the rebase left the decisions about keys as they were.
- Clippy, tests included: clean, for the whole stack and for each PR. The changelog format check and the test sleep
  check: clean. `spec-for check`: 0 errors.

Skipped, with the reason:

- A real Tensorlake account: it costs money, and the case that matters needs a second project.
- The end-to-end tests: none of them uses Tensorlake. The one for container hosts needs a real container engine, and
  only the order of a recipe's cleanup and one message changed there, which unit tests cover.
- The Mac and the installer: nothing in the change is specific to them.

### Reviews

- **Code review** (Opus, high effort), once per PR. Everything it found is fixed. For the last PR, the most important
  findings were the lost snapshots after Cancel, named above, and that a recipe could stay because of a container host
  while its Tensorlake entries were already forgotten.
- A second code review covered the rebase, where this plan meets the one that added **Forget this host**, and the new
  messages. It found four small things in messages and comments, all fixed.
- **Spec-compliance review**: complete for the whole stack before the rebase, then as a review of the changes after it.
  It asked for four rule texts to name a forgotten sandbox as an exception or to go back to the approved words (R-NJ35R,
  R-42X20, R-S8F1D, R-SQ5AE), and for the container message above. All are fixed. A last review of those fixes, at
  `e316ae74892e0aad6361519135ba449b538e3e40`, found one comment that didn't list the new message. That is fixed in #6352
  and needed no further review.
- **Rule texts.** The rules you approved word for word are in place. In ten of them, words that other plans had added
  since your approval stay (R-Z8CBT, R-K6QAM, R-RHMWC, R-NR1D5, R-PEHDG, R-HMJBJ, R-SQ5AE, R-4PAGG, R-YNKQ8, R-GYPW2);
  none changes what you decided. Six more rules changed that were not on the list you approved. The first open question
  asks you about three of them (R-NJ35R, R-42X20, R-S8F1D). The other three only describe details that follow from what
  you approved: a recipe's Delete cleans up containers before Tensorlake, and forgets nothing if the containers' cleanup
  didn't finish (R-KHSX4); a host that never asked Tensorlake for a sandbox gets no offer to forget (R-7X291); and the
  build steps name the 30-second wait for a leftover machine (R-B0VDK).
- **User-facing text review** (Gemini 4 Neon, high), twice. The plan was blocked once, because the machine it ran on was
  signed out of the reviewer. The landing monitor answered for you: it ran the first review on its own machine and sent
  the 19 findings back. All were taken, two of them as the monitor reworded them: which key to save when the saved one
  can't see a sandbox, and that **Delete sandbox** is in Hosts. The second one covered what changed after that and had
  nine. Five and half of a sixth were taken, among them the container message. The rest asked the deletion questions to
  say "the key it was created with, or another key that can see it" instead of "a key that can see it", which the
  monitor's answer had already settled, or to change lines the first review had accepted.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- After it: `host-commands-do-not-wait` (#6441 to #6449 and #6521); `tools-spec-lookup` (#6429 to #6431);
  `tests-end-to-end` (#6461 to #6467); `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to
  #6488); `voice-stops-and-sends` (#6477 to #6482); `keyboards-type-their-letters` (#6497 to #6501);
  `terminal-scrolls-and-draws` (#6512 to #6520); `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502
  to #6506); `tests-host-setup` (#6522 to #6528); `tests-gui-hosts-and-settings` (#6507 to #6511);
  `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

Two of the other plans meet this one:

- `host-commands-do-not-wait` changes the Remove question and the Tensorlake key form too. I merged both by hand, in
  that plan's #6446 and #6449, with both plans' behavior kept. A deletion that still runs after 20 seconds now closes
  its question, and your offer to forget a sandbox still comes only after a refusal. While one of the two forms for the
  key tests, clears or saves it, the other one waits.
- `tests-helm-store` tests the same Tensorlake cleanup. Its tests were fitted to the key that Farhelm now remembers for
  each sandbox.

Main had also gained work since this plan was built, and I read it against this plan. Two parts met it:

- **What launches say** (`launch-answers-tell-the-truth`). A test there expected the older words for a launch whose new
  container could not be cleaned up. It now expects this plan's words (#6352).
- **Reconnecting and uninstalling** (`hosts-reconnect-with-reasons` and `host-uninstall-is-complete`). Both this plan
  and main had added something to what Farhelm stores for a host, and both changed what happens when a host is deleted.
  I merged the two by hand (#6432), with both kept.

The rest doesn't conflict with this plan. Main had gained ready checkouts (#6328 to #6332) and the twelve plans of the
round before this one, on what launches say, the message box, SSH sign-in, uninstalling, reconnecting, host settings,
how the app starts, app updates, the release tools and three sets of tests (#6301 to #6459, with gaps). Otherwise main
gained only bookkeeping: plans, and entries in the TODO.md list of decisions to revisit.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you before landing. One point is for you: the report's first
open question, about a forgotten sandbox that keeps its credentials. The rules now state that (R-42X20, R-S8F1D), and
you haven't been asked whether you accept it. The reviewers saw no reason to hold the landing for it, because the rules
only say what is so.

I made three small corrections (#6432): two comments, and one test that now also checks that Farhelm deletes a leftover
machine before it asks for a new one. Three more reviewers, who had not seen the first reviews, read the fixes of the
whole round. They found that my first version of that check was wrong and would have failed. I corrected it the way they
proposed, and the test passes. No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "Test, Clear and Save" of the key now hold each other in both forms, and a slow deletion closes its question. Both
  come from `host-commands-do-not-wait`.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's two questions and two recommendations still stand, with the reasons given in the report. Farhelm works
without an answer. If you want the credentials sentence or the sentence about a recipe that is partly deleted, ask for a
follow-up.

From the landing's reviewers. I left these alone:

- **After an outage during a recipe's Delete, the recipe can need a new build.** If the deletion fails for an ordinary
  reason, such as an outage, a good snapshot stays marked for deletion, and you have to build again if you keep the
  recipe. It was so before this plan, which repairs only the case of its new question.
- **Checking a new key can take slightly longer than 20 seconds**, because Farhelm still writes down what it learned
  after the limit. That does no harm.
- **A failed setup's message can have a period and a semicolon in a row (".; run setup again to continue").** This
  happens when Tensorlake's own text ends with a period. I left it because it is older than this plan and only looks
  untidy.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 4c05e318. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. They change
tests, comments, a note for developers about key mapping, the text of two rules and six open review findings, and
nothing that the product does.

On the test worker (Linux on arm64):

- On commit 4c05e318: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2615 passed, and 2 are
  ignored by design (run f1775559-e625-4229-a3fd-d70027a0a030). The corrected test of leftover Tensorlake machines also
  passed by itself (run 5b8bd20e-d721-4c7b-ac16-da474a0d2bc9).
  `cargo clippy --locked -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings` passed.
- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm:
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed. So did all unit tests of the desktop app,
  `cargo nextest run --locked -p farhelm-gui --lib`; 5929 passed, and the 19 others are ignored by design (run
  8d54142b-2b49-4050-add9-f85bd370827b). The tests around most of the fixes outside the app passed as well, 69 of 69
  (run fe7de3b8-4094-4bf4-aad7-bbdaab9b0e78). That selection was meant to include the corrected test of leftover
  Tensorlake machines and missed it, which the reviewers noticed. The run above covers it.
- On commit abd4010b, before the last fixes: the app's unit tests; 5928 passed and one failed, with 19 ignored by design
  (run 15f9c514-993c-48c5-b190-efffb6f9f57c). That is the test about the two forms for the Tensorlake key, which the
  notes of `host-commands-do-not-wait` explain. I corrected the test, and it passed in the later run above.
- Also on abd4010b: the unit tests of the supervisor (the part of Farhelm on each host) and of the code they share; 3101
  passed, and 13 are ignored by design (run c9e4076b-f8b1-496a-b3e9-f9abf2a34b05).
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. These results still count: in this code the later
  fixes change only comments and one test, which is among the 69 above.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 6cf66b85,
  before the last fixes: of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  930e6a37-426f-478c-98d8-21c19a566307). Every step of the second passed (run 89721dee-3135-40e3-afb5-490033be0b37).

On a rented cloud machine (Linux on x86_64), before the last fixes. The end-to-end tests and "all other test programs"
ran on commit abd4010b, the first run of the helm's tests on an earlier state, and the rest on commit 6cf66b85. The
later changes to what these runs cover are only to tests, comments, documentation and the text of rules, so the results
still count:

- All end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 665 passed, and the 114
  others are ignored by design or left out by that selection (run 3a6d1425-0b54-4c78-9c19-f4fa3df2d106). One of the 665
  checked nothing, because it needs zsh and the machine had none.
- That container test, `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed
  (run ac2c4a0b-6d89-4c39-80a2-6c381dededa1).
- All other test programs, among them those of the two small programs that keep agents and terminals running:
  `cargo nextest run --locked --workspace` without the end-to-end tests, the app, the desktop program and the unit tests
  of the helm, the supervisor and the shared code; 1022 passed, and the 52 others are ignored by design or left out on
  purpose, as said (run 9dd0e115-a568-4c9e-a873-576dc650aa62).
- The desktop program around the app, `cargo nextest run --locked -p farhelm-desktop`, 202 of 202 (run
  f9f9302f-2336-42a2-ac0e-4f47045efaf4), and its lints, with and without the feature that lets agents drive it.
- The tests of the outside code that Farhelm carries with changes of its own, the terminal emulator and the window
  toolkit, all passed (runs 5276e7bb-2607-428a-97b1-7e89c7a7b397, 12da6ab7-e0be-4829-8941-8e73a54a9bfc,
  44ab9b1c-b477-479f-b281-d4c85f56224b, fa96bc3b-8c0d-4d92-904f-32766f8a9d44 and f0e668ad-14f6-462a-99ef-de90eb2a3cc6).
- While I fitted the plans to main, a first run of 121 of the helm's tests had one failure (run
  7e196384-fb7f-48c0-92fd-9a652d6562ff). I had written the wrong word into a test that I adapted. It is fixed, and
  passed in the later run of the helm's tests.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm: the
  tests of the app, of the desktop program around it, of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6299
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51847653919.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 2c911ec3, before the last fixes.
  Nothing differs from the plans' own new pictures (run cd2b2ffd-cffa-4c0f-a31d-d451bafd135c). The fixes don't change
  how anything is drawn.
- These passed on 4c05e318: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- The tests of the project's own tools that this round changes: the rule lookup, `python3 scripts/test-spec-for.py`, 234
  passed (run 5fb5f8a9-7ad5-444b-879b-f7ff37f0dbad); the runner of the checks with real agents,
  `python3 scripts/test-run-harness-drift.py`, 35 passed (run 2050201d-a661-4018-a8bb-c44d6ce62c49); and
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) on the changed files names only files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account and a Mac that can be restarted, for the plans about them. Tests imitate the first.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
