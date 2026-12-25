## What this was about

Setting up a Tensorlake sandbox can be interrupted: Farhelm is closed, the connection hangs, or a step fails. The review
queue held eight findings about what happened then, and about two lists in Settings. On 2026-12-24 you decided to fix
all of them. The first two points below are one finding:

- **An unfinished sandbox could not be set up again after reopening Farhelm.** Hosts offered only Update, which Farhelm
  then refused. It now offers the setup rerun, also after a restart, and no Update until setup has installed Farhelm.
- **If that sandbox had been suspended meanwhile, there was no way out.** The rerun failed and told you to resume a
  sandbox that nothing in Farhelm could resume. You decided: "Offer Resume, then run setup again". Hosts now offers
  Resume, and once the sandbox runs, you start the setup rerun yourself.
- **On a Mac, Add host did not notice a Tensorlake key you had just saved in Settings.** The sandbox form now appears as
  soon as you close Settings.
- **The question before a rerun contradicted itself.** It said that no snapshot would be built, and listed steps that
  build one. If Farhelm already created the sandbox, the question now says that this sandbox is used.
- **One hung connection attempt ended setup.** Farhelm now keeps trying for its full minute. A refused SSH key still
  ends the wait at once.
- **After setup failed, the host still said that Farhelm was setting it up.** It now says to run setup again.
- **A dropped connection was reported as an image that already contains Farhelm.** Setup looks for that before it goes
  on. If this check could not be completed, the message now says so.
- **A slow sandbox cleanup never showed how it ended.** The message now says to press Refresh.
- **Refreshing the lists of leftover sandboxes and containers could move keyboard focus to another item's Delete.**
  Focus now stays with the item. If the item is gone or being cleaned up, focus goes to Refresh.

## Things you should know

- **A suspension can still go unnoticed in one case, which you accepted.** Farhelm asks Tensorlake about an unfinished
  sandbox when the app starts, after a setup rerun found it suspended, and after you suspend it in Farhelm. It does not
  ask in between. So if a first setup fails for another reason and Tensorlake suspends the sandbox while the app stays
  open, Hosts shows the host as unreachable and offers the setup rerun. That rerun fails, and then Hosts offers Resume.
  The rule about suspended sandboxes records the gap (`R-EGQGR`).
- **The saved Tensorlake key is used in one new case.** Farhelm now asks Tensorlake for the status of a sandbox whose
  setup never finished, at the moments named above, but only if it has a record of creating that sandbox. You approved
  this security rule word for word (`R-QC2AG`). Apart from a setup you start yourself, Farhelm still never connects to
  such a sandbox.
- **Launching on a suspended, unfinished sandbox stays refused.** A launch could not connect to such a sandbox anyway,
  so waking it would only cost money. Only pressing Resume wakes it.
- **A container whose launch never finished loses its Update too.** Farhelm refused that Update anyway. It gets no setup
  rerun, because containers have no setup of their own. Delete is what is left, as before.
- **The menu text of the setup rerun changed, which the plan had not wanted.** It now says "Run this host's setup again"
  instead of "Try the failed setup again". After a restart no failed setup is shown, so the old text could be wrong. The
  wording review asked for it. This plan had stopped because the first executor could not run that review. The landing
  monitor ran it and answered on your behalf that I should apply the findings that were right.
- **Nine other messages were reworded in the wording review**, mostly to say plainly that setup "hasn't finished" and
  that a sandbox "already" exists, instead of "has not passed the supervisor state check" and "recorded sandbox". Seven
  of them were in Farhelm before this plan. I checked that each still reads right wherever it is joined to other text.
  In one rare case I kept the old words, because the new ones would be untrue: when Farhelm reached the sandbox, but the
  test command it runs there failed.
- **The focus fix came close to your size limit.** You allowed up to 400 lines for it. I count 398 changed lines of
  code, tests and rule texts, with a rewritten line counted once, which is how the plan's own estimate counts. Added and
  removed lines together are 509. About half are tests. The estimate was 180. The tests cover more situations than
  planned, one of which only happens on a Mac, and the rule in the next point came on top.
- **Some written rules changed that the plan had not listed.** They write down what you decided, or what Farhelm already
  did:
  - One new rule says that focus goes to Refresh when a listed sandbox goes (`R-F17SX`). The rule about the container
    list refers to it (`R-DNXMR`).
  - Four rules about what a sandbox's status means now also cover "Tensorlake doesn't know this sandbox" and sandboxes
    whose setup is unfinished (`R-K6QAM`, `R-JKZVP`, `R-7KD19`, `R-Z8CBT`).
  - The rule about the "being cleaned up" lines in the lists of leftovers says one sentence more than the plan proposed.
    If Farhelm could not read the list while a cleanup ran, the line stays until it can (`R-XAR5F`). Farhelm already did
    this.
- **Nothing here was tried against Tensorlake itself or on a real Mac.** The tests use a stand-in for Tensorlake, and
  imitate on Linux how a Mac moves focus on a click. So Resume followed by a setup rerun is untested with a real
  sandbox, and the focus and Add host fixes are untested on a Mac.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Two other plans quote an older text of a rule.** Both replace the rule about the container list (`R-DNXMR`): the
  plan about containers that leave nothing behind (`containers-leave-nothing-behind`), which was being built when I
  wrote this, and the queued plan about the recipe and container lists in Settings (`recipes-and-containers-settings`).
  That rule now also says where focus goes, and both have to keep the added sentence. I could not do this because an
  executor may not edit plans. The rebase when they land will show the conflict, so nothing is needed from you.
- **The docs page about Tensorlake sandboxes is slightly too broad now.** It says that starting a session resumes a
  suspended sandbox. That is not true for one whose setup never finished. I left it because code changes do not edit
  docs pages. The changelog note says it, so the next docs refresh can pick it up. Nothing is needed from you.
- **The new "turn on lingering" button of a container host may still lose keyboard focus to a Delete.** The button goes
  away once it has worked. If it had focus, focus goes to the closest control in Settings, and that could be the Delete
  of a leftover container. Delete asks before it removes anything. I found this by reading the code and did not
  reproduce it. It came to main with other work after this plan was written, and the focus fix here is at your size
  limit, so I left it. I recommend a small follow-up that sends focus to Refresh there too. Leaving it costs little,
  because of that question.
- **Other messages after a failed session launch still give advice that can't work**, such as "Delete this host and add
  a new one" for a host that Farhelm already deleted. A queued plan fixes them (`replaced-key-keeps-sandboxes`), so I
  left them. One of its instructions is wrong, though: it chooses the text by whether the sandbox belongs to a session.
  A sandbox left over from a failed launch belongs to a session, but you can set it up again from Hosts, and then the
  advice meant for hosts is the right one. The text has to depend on whether a launch or a setup was running. An
  executor may not edit plans, so the plan still says it the wrong way. In #6245 I added the right choice and the reason
  to the review queue entry that the plan works from, so its executor should see the conflict. I recommend correcting
  the plan's sentence before the plan is picked.

## The PRs

- #6190: setup says what really happened (four fixes of messages and of the connection wait).
- #6194: the setup rerun is offered after a restart.
- #6207: Add host notices a key saved in Settings on a Mac.
- #6218: the message about a slow cleanup says to press Refresh.
- #6233: keyboard focus stays with the leftover you chose.
- #6245: an unfinished sandbox that was suspended offers Resume.

## Checks

The first executor built and reviewed all six PRs. Its work then waited for the wording review, and I finished it. I
moved the six PRs onto a newer main and applied the wording review.

Run on the final code of all six PRs together, on a rented Linux machine, through the test recorder:

- All tests of the helm and the shared types, and the app's tests of Hosts, Settings, the session launcher and focus:
  4913 reported as passed (run `bb9ba7dc-d7f2-4724-967f-8abce58048b8`). Three of those did nothing there, because they
  need a built Farhelm: they set up and update a host for real, over SSH and locally, and stop one that is being
  uninstalled. I ran these three again with one: 3 passed (run `2cd26fbe-473a-4544-b6e6-7e77f727170d`).
- The whole test suite of the app: 5424 passed (run `1d1080a3-01c4-4878-bded-9bae54c2bde4`). It leaves out 19
  benchmarks, screenshot comparisons and generators, which only run when asked for.
- Clippy, the Rust linter, with warnings denied, for the helm, the app and the shared types: passed.

I had run the first selection above once before, without my last corrections: 4907 passed, 6 failed (run
`db76579f-016d-41f7-b311-a4c6681adb42`). All six tests still expected a message that the wording review had changed. I
corrected them, and they pass in the runs above.

Run on the final code on the development machine: the formatting, changelog format, test delay and TODO checks passed.
The spec check reports five errors, all in two queued plans on main (`keep-dictated-speech` and
`restart-finds-the-conversation`) that cite rules which do not exist yet. None is in this work.

Earlier runs by the first executor, each on the PR it names, before the move to a newer main. I do not rely on them,
because the runs above repeated these tests on the final code:

- #6190: the helm's setup tests, 500 passed (run `4985a2ad-2e48-478e-9b97-2abc17874a67`).
- #6194: the setup, host list and Hosts tests, 366 passed (run `e7e471b3-65d1-4d9e-aa13-c6e96b58e8d0`).
- #6207: the Hosts tests, 506 passed (run `f34d162c-9152-46bc-b908-628aa8170ddb`), and after small review fixes the Add
  host tests among them again, 49 passed (run `a8f49bc3-7cca-4f98-be51-794a856e78d1`).
- #6218: the cleanup and Settings tests, 182 passed (run `1e183bf4-0c77-4a09-b1d1-dd2da738d328`).
- #6233: the Settings, question and focus tests, 1070 passed (run `ab29ee2b-3cfb-43e1-9456-1223c24aa9a6`).
- #6245: 5 of 2231 tests failed (run `e544bf21-d2f9-4cf9-a8de-622d961d2368`). Four were older tests that assumed an
  unfinished sandbox is never asked about. The fifth was a new test with a wrong setup. The tests were corrected; the
  product code was right. The helm's host, sandbox and setup tests and the leftover sandbox tests, where the five are,
  then ran again: 705 passed (run `c58d82e3-0933-494b-8372-b21b81cbc4ce`).

Skipped:

- The end-to-end and installer suites. Nothing that Farhelm and its hosts send each other changed, nor the database
  layout or the installer.
- The screenshot comparison. No reference picture shows a changed message or the changed menu text, and the focus fix
  draws nothing new.
- A real Tensorlake sandbox and a real Mac. The plan does not ask for either; a real sandbox costs money, and I have no
  Mac. "Things you should know" says what stays untested.

## Review gate

- One independent code review per PR (Opus, high effort). No review found a mistake in how sandboxes are set up. The
  most useful findings: on a Mac, focus could still land on another item's Delete (#6233), and the four older tests
  named under "Checks" (#6245). All findings are fixed.
- Spec-compliance review of each PR that changes a written rule. #6207 was reviewed clean. #6194 and #6218 were
  reviewed, then corrected locally: the corrections were small enough to need no second review. #6233 was reviewed, its
  corrections were reviewed again twice, and the last ones were corrected locally. #6245 was reviewed, and its
  corrections were covered by the review of the whole stack. #6190 changes no rule, so only the review of the whole
  stack covered it.
- Spec-compliance review of the whole stack: reviewed, then corrected locally. Its one finding was a sentence in the
  rule about launching on a suspended sandbox (`R-6J06Y`) that said more than the code does.
- The wording fixes and the move to a newer main touch no rule and bring no new rule into scope, so the spec-compliance
  reviews were not repeated.
- A separate check found that the move to a newer main lost nothing and conflicts with nothing there.
- One independent review (Opus) of everything I changed after the move, the last wording fix included. It found the same
  six tests that the earlier run failed on, a few outdated descriptions, and the rare case mentioned under "Things you
  should know". These are fixed. I declined one point: it questioned "Use existing sandbox" in the plan of a rerun,
  because the sandbox may have been deleted elsewhere. That text says what the step will do. If the sandbox is gone, the
  step fails and says so.
- Review of in-app wording, on Gemini 4 Neon at high effort: the landing monitor ran it over all six PRs, because the
  first executor could not. It had ten findings, and I took all ten. Besides the rare case described above, I changed
  the proposed words of two:
  - The plan of a setup rerun now says "Skip snapshot build (this host's sandbox was already created)". The review
    proposed "this host already has a sandbox". That can be untrue, because Farhelm has not asked Tensorlake yet.
  - A host whose sandbox got suspended during setup now says "The sandbox is suspended. Resume it first", as proposed. A
    failed session launch says "The sandbox was suspended during launch" instead. Farhelm tries to delete that sandbox,
    so there is usually nothing to resume.
- Because of those two, I had the changed sentences reviewed again on the same model. It had one finding, which I took.
  A sandbox left behind by a failed launch can be set up again from Hosts. If it is suspended then, the message has to
  say "Resume it first", not "suspended during launch". It now does, also while the sandbox is still being suspended.
  Before this plan, Farhelm left out the advice to resume there.

### Landing

#### What else landed

Four plans landed together in this round. `keep-dictated-speech` (#6180, #6187, #6217 and #6244) and
`direct-history-survives-restart` (#6258, #6259, #6268, #6273, #6274 and #6277) came before this one, and
`config-transfer-is-safe` (#6260 to #6267) comes after it. The first two don't touch what this plan changes. The third
met it in a test: this plan gives the Delete buttons of leftover containers new internal names, and a new test there
still used an old one. I corrected that test in #6265.

Main had also gained work since this plan was built, and I read it against this plan:

- **Host updates** (#6196 to #6201, #6203, #6205 and #6206). #6199 and this plan both changed how Farhelm words a failed
  command on a host, so I merged the two by hand in #6190. Two messages read slightly differently from what the report's
  tests saw. For example, "Could not reach the Tensorlake sandbox" is now followed by "(exit status 255)" and then by
  what the host said. Setup also downloads Farhelm earlier than when this plan was built. That step comes after the part
  this plan changes.
- **Questions before something hidden is lost** (#6253 to #6257) and **Restart and conversations** (#6185, #6188, #6202,
  #6204, #6220, #6221 and #6231). They don't conflict with this plan.

The rest was bookkeeping of plans.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug in this plan's own code, and nothing that needs a decision from you.
They checked the merge with #6199 too, and it is right.

On their advice I made these small corrections:

- When setup skips the snapshot because Farhelm already created the sandbox, the step now says "the host's sandbox was
  already created" instead of "the host has a recorded sandbox". The wording review had asked for that change elsewhere.
  It is in #6245.
- This plan had also fixed an open review finding without saying so: setup steps said "with 1 CPUs". I removed the
  finding from the queue in #6190.
- Five other open findings still quoted words that this plan changed, or named a finding it had settled. I corrected
  them in #6245.
- The rule about the list of leftover containers pointed to the wrong part of the rules for the matching list of
  sandboxes. I corrected that in #6233.

The merge with #6199 and the first correction changed messages, so I ran the wording review on those messages again. It
had no complaints.

#### What changed in the report

- The report says that Farhelm asks Tensorlake about an unfinished sandbox at three moments, and not in between. It
  leaves some out. After you press Resume, and after a failed deletion, Farhelm also keeps asking, about every 45
  seconds. That makes the accepted gap a little smaller than the report says.
- The spec check no longer reports errors. The rules it missed have landed.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's four follow-ups still stand, with the reasons given in the report: two plans that quote an older rule
text, the docs page, the "turn on lingering" button, and the wrong sentence in the plan `replaced-key-keeps-sandboxes`.
I land the two plans that quote the older rule text too, and I have noted it in my log so that the added sentence is
kept. The wrong sentence in `replaced-key-keeps-sandboxes` is not corrected yet. The review finding that the plan works
from already says what is right, so its executor should see the conflict.

From the landing's reviewers. I left all of these alone:

- **One failure doesn't show the exit status.** If Farhelm could not reach the sandbox and its last attempt got no
  answer, the message shows what an earlier attempt said, without its exit status. If the last attempt itself failed,
  the status is there. Both messages are true. I left it because the host's own words are the useful part.
- **One failure can lack a cause.** When Farhelm reached the sandbox, but the test command failed there without saying
  anything, the message only names what Farhelm was doing. It was so before this plan. I left it because it needs new
  wording for a case nobody has reported.
- **After you delete a leftover container, focus goes to the closest button that still works, not to Refresh.** All
  Delete buttons and Refresh are off while a Delete runs, so focus can't land on another container's Delete. The list of
  sandboxes does go to Refresh. I left it because no rule promises more, and nothing can be deleted by accident.
- **The setup rerun can flash up when you add a sandbox.** For a moment, Hosts can show the new host as unfinished
  before it shows that setup is running. Pressing the rerun then is refused and changes nothing. I left it because it
  corrects itself at once.
- **Two new tests can fail on a very busy machine**, because they wait for real time to pass. Both are about the
  attempts to reach a sandbox. I left them because they passed in this landing.
- **Two new tests prove less than they say.** They are about sandboxes and containers that Farhelm must not ask about,
  and could miss a question that is asked only on a retry. I left them because the reviewers read the code and found
  that Farhelm doesn't ask in these cases, on a retry either.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 62f855b9. Merging gives
the commits new ids. The first full set of checks ran on commit e790cfec, all four plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: in dictation, in the question about
unsaved changes in Settings, and in one sentence about setting up a Tensorlake host. So I ran the lints and all unit
tests again, on commit cf4531dd. After that only text changed: a few open review findings, the text of two rules, and
one changelog sentence. No code or test did. The end-to-end tests and the reference pictures from before the fixes still
count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On cf4531dd, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On cf4531dd: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5539 passed, and the 19
  others are ignored by design (run 57af9f84-6dd3-4cd1-9d66-0afa17094e96).
- On cf4531dd: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5788 passed, and the 15 others are ignored by design (run 5b59a46a-3168-41df-a7f1-7b9ac0ac73e0).
- On 62f855b9: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of
  49 steps of the first passed, and the step that pastes is always skipped on Linux (run
  8f4b40ea-437d-465a-89eb-10b99c0b37de). The second, which starts, updates and ends the app, passed (run
  c3be2231-8fd7-4900-9257-1b06a790eaea).
- On e790cfec, before the fixes: the same lints passed, and so did the second set of unit tests (5788 passed, run
  5d270db5-1326-4168-87b1-e789954b0844). Of the desktop app's tests, 5537 passed and 1 failed (run
  31b52653-a0d6-4d62-8399-6b41abae101c). The failure was the new test of `config-transfer-is-safe` that still used an
  old name for a Delete button. Two of the landing's reviewers had predicted it. It is fixed and passes now.
- I stopped one earlier run, because the merge of `sandbox-setup-recovers` with main did not compile yet.

On a rented cloud machine (Linux on x86_64):

- On e790cfec: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run 4f88ae94-3f83-4405-bb92-2294b21258ce). One of the 657
  checked nothing, because it needs zsh and the machine had none.
- Before that, the same command failed to build, for the reason given above, and ran no tests.
  `cargo check --locked --workspace --all-targets` passed once the merge was right.
- On cf4531dd: do the tests notice a missing fix? I ran the three tests that cover the landing's fixes in the app, and
  the corrected test about the Delete button. All four passed (run e33943a6-6141-4ae7-9433-bf3e322f008f). With the three
  fixes taken out, the three tests failed, as they should, and the corrected test still passed (run
  30f4c48d-a46f-45a0-87e8-119f80aefb68).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, before the landing's fixes; nothing differs (run
  a3af8ab1-d6db-45c1-a6e2-ff666cc3d825). The app's code was the same as on e790cfec. The fixes draw nothing new.
- These passed on 62f855b9: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
  `python3 -B scripts/check-gui-lints.py` passed before the fixes.
- `dprint check` (Markdown formatting) passed on the review findings that the landing changed. In the whole repository,
  it names only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `keep-dictated-speech`, whose Mac microphone code
  has never been compiled, and for quitting during an export in `config-transfer-is-safe`.
- A real microphone, a real Tensorlake account and real agents. The last two cost money and need their own request. The
  tests use stand-ins.
- The end-to-end test that builds a real container image. These plans don't change how images are built.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
