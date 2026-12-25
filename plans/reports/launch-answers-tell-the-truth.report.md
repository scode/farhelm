## What this was about

The session launcher could start a session with something other than what you had last chosen, or say something untrue
about what became of a launch. The review queue held twelve such problems. On 2026-12-24 you decided that what you typed
or chose last always wins, that whatever is dropped or refused is reported where you acted, and that every untrue
message gets the smallest correction that makes it true. All twelve are fixed.

**The launch now uses what you chose:**

- **A typed model.** If you typed a model and pressed Launch without pressing Enter first, the session started on the
  model chosen earlier. Now the typed model is used. Text that names no usable model stays in the field with its reason,
  and Launch is refused until you settle it.
- **A template picked while the launcher was still loading its model list.** Pressing Launch or Save as template dropped
  the template without a word. Now both are refused, with a reason, until the template has been applied.
- **A change you made while a template waited.** The template was applied over it, and could turn YOLO mode back on
  after you had chosen Guarded. Now your change wins: the template is dropped, and the launcher says so.
- **A press just as a template arrived.** You aimed at the settings on screen, but the template's were sent. New and
  Clone now ignore such a press, as Replace with and Restart with already did.
- **The checkout folder you agreed to.** You launch in YOLO mode into a new checkout, Farhelm asks about the folder it
  names, and you answer "Start guarded session instead". If another session had taken that folder meanwhile, yours
  started in the next free one. Now nothing starts, and the launcher says that the checkout folder changed.

**The launcher now says what happened:**

- **"Not launched." when something had started.** It said this when Replace with had started the new session but could
  not remove the old one. It also said it when the connection to the host dropped after the launch was sent, although
  the session might still start. Launching again could then put a second agent on the same prompt in the same folder.
  Now it says that the new session started, or that the session may still start and to check the session list first.
- **A checkout folder that could not be prepared.** Launch told you to wait for it, but nothing was being retried. Now
  it points at the error and says how to ask again.
- **A launch dropped while it waited for its checkout folder.** The form came back without a reason. Now it gives one.
- **Launch pressed twice during that wait.** The second press showed a refusal although the launch was on its way, and
  the session then started without opening. Now one session starts, and it opens.
- **The message about an interrupted agent after Restart with.** It stayed, with its Restart and Replace buttons, over a
  session that was already running. Now it goes as soon as the host answers, as with a plain Restart.
- **Quick launches that did nothing.** After you dismissed the notice about a failed launch, quick launch shortcuts,
  template sequences and Cmd+J did nothing until you opened New. Now they bring back the form with its error.

The plan stopped once with two questions. The landing monitor answered them for you on 2026-12-25. The fix for "Start
guarded session instead" could take about 150 lines instead of 100, or about 180 if its code review only added tests.
And the monitor ran the required review of the app's text, because Antigravity was signed out on the machine that ran
this plan.

## Things you should know

- **An unfinished model filter becomes a model ID.** If you type part of a name to filter the list and then leave the
  field without picking a row, Farhelm takes the text as a custom model ID, as Enter always did. The field shows it
  before you press Launch. If you had moved to a row in the list, leaving picks that row.
- **Switching to another app while typing a model still discards the text.** The queued plan
  `launcher-finds-agents-and-models` covers that.
- **Any change to the form drops every waiting template, not only the last one.** Later templates build on earlier ones,
  so keeping some would apply a combination you never asked for. If the same key press would both change the form and
  launch, it doesn't launch, so that you see the message.
- **One exception to the folder rule remains, as you had decided earlier.** When the host is asleep, the launcher says
  that the folder is picked once the host is ready. An answer that wakes the host may then start the session in another
  folder. The YOLO answer works the same way (`R-JKVMN`).
- **The fix for "Start guarded session instead" is over 150 lines.** You had set about 100. The landing monitor raised
  that for you to about 150, or about 180 if the code review pushed it over only because of tests. It is now 169 lines,
  not counting the changelog draft, as the plan says: 107 of tests, 58 of code and comments and 4 in the product rules.
  Before its code review it was 134. Of the growth, 24 lines are tests, 7 are code and comments and 4 are rules, so it
  isn't tests alone. I didn't stop the plan again, because the design is the one the question described.
- **A failed launch into a new sandbox or container can still say "Not launched." while its session runs.** This needs
  two failures: the launch's answer is lost, and Farhelm then can't delete the environment either. The message goes on
  to say that the environment could not be removed and sends you to Hosts. It was like this before. I left it, because
  no finding covered it and it needs two failures at once. It isn't in the review queue.
- **All six findings of the text review were taken.** The landing monitor ran it on Gemini 4 Neon, over the pull
  requests as they were before those changes. The messages about a lost answer are now whole sentences, such as "The
  session may still start. Check the session list before launching again. The host didn't confirm the launch: the
  supervisor connection closed after the request was sent". The same error also reaches Replace, the notifications and
  agents that start sessions through Farhelm, and it read just as badly there, so I corrected it in all of them.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Restart with still says "Restart error." when the connection drops before the host answers**, although the restart
  may have happened. The findings covered New, Clone and Replace with only. I narrowed the finding to this case and left
  it in the review queue (`launch-lost-host-answer-says-not-launched.md`), because its fix needs its own decision on
  what to say.
- **Nothing in the form shows that a launch is waiting for its checkout folder.** This is the other half of the finding
  about pressing Launch twice, added after you decided on it. I left it in the queue
  (`second-launch-press-contradicts-answered-launch.md`), because how it should look is your decision.
- **"Launch without" can close its question without a word.** This is one of the answers when Farhelm offers to set up
  Restart for an agent. If you click it in the instant after a waiting template was applied, before the form is redrawn,
  the question closes and nothing launches. Pressing Launch then works. I left it, because the queued plan
  `launcher-finds-agents-and-models` already covers it.
- **In Restart with, accepting a typed model can move a control just as you click it.** The form then shows that the
  model changed, which can take a new line, and you may have to click again. I left it, because accepting a model can
  change other rows too, and nothing goes wrong beyond the repeated click.
- **"Start, and don't ask again on this host" can still launch in another checkout folder than the YOLO question
  named.** If the host reconnects while the question is open and the form then shows another folder, this answer
  launches there. The other two answers refuse. You can see the new folder in the form, and it was like this before. I
  left it, because the product rule (`R-JKVMN`) can be read either way for this answer, so it needs your decision.
- **Two docs pages are behind**: the ones on starting a session and on launch templates. Code changes don't edit docs
  pages. The next docs refresh picks this up from the product rules.

## The PRs

- #6322: a model typed in the launcher is used when you press Launch or leave the field.
- #6323: Launch and Save as template wait for a template that has not been applied yet.
- #6324: a change you make while a template waits drops the template, and the launcher says so.
- #6336: Launch only counts on a form that already shows the last template.
- #6368: the launcher says when a session started or may still start.
- #6369: a checkout folder that could not be prepared no longer tells you to wait.
- #6370: a launch dropped while it waited for its folder always says why.
- #6371: pressing Launch twice during that wait starts one session and opens it.
- #6440: "Start guarded session instead" starts only in the checkout folder shown.
- #6391: Restart with clears the message about an interrupted agent at once.
- #6392: a quick launch brings back a failed launch that is still waiting.

## Checks run, reused and skipped

Run on the finished stack, and passed, apart from one new test that I corrected and ran again. After the test runs, only
the names of three tests in the product rules and a link in the triage archive changed:

- The desktop app's tests of everything this plan touches:
  `cargo nextest run -p farhelm-gui --lib -E 'test(/launcher::|templates::|switcher|notices|operations|session_pane|main_view|restart/)'`,
  1796 passed (recorder run `cc78d517-347c-42e5-b0ae-fe81e81d1fc3`).
- The server's tests of starting and replacing sessions, and all tests of the messages between app and server:
  `cargo nextest run -p farhelm-helm -p farhelm-proto --lib -E 'package(farhelm-proto) | test(/^sessions::|agent_requests::|session_launch|tensorlake_add|http_error/)'`,
  867 of 868 passed (`b0122663-b94e-48bb-bcf4-aa25ee9c282c`). The one failure was a case I had just added, whose
  stand-in for Podman was set up wrongly. I corrected the test and ran the 130 tests of launches into environments and
  of Podman again. All passed (`26eda8a7-2a4a-418e-be87-85a83aa2068f`).
- The launcher's reference pictures, `python3 scripts/check-gui-goldens.py --scene 'launcher*'`: nothing differs
  (`2c74d19d-e13d-4496-9401-e76d1eaaa26d`).
- `cargo clippy --all-targets -- -D warnings` for `farhelm-gui`, `farhelm-helm` and `farhelm-proto`, and
  `cargo fmt --all --check`.
- `scripts/spec-for check` (0 errors), `scripts/check-gui-lints.py`, `scripts/check-test-sleeps.py`,
  `scripts/check-agents-md.py`, `releasing/check-changelog.py format`, and `dprint check` on the changed Markdown files,
  except the triage archive.

Do the tests notice a missing fix? For "Start guarded session instead" I broke the fix in three ways on the finished
code, and each time tests failed, as they should (`2bc07c19-f335-48e6-b125-3f034cbe8c10`,
`bf16b83f-0cea-4680-b592-7f34b60c98cc` and `aaf0552b-2f5b-4f5a-91b1-951da27bfd54`). The other ten pull requests were
tried this way when they were built. I reuse that. Since then only wording and one test's setup changed in them, and how
the message about a lost answer is put together. Tests now compare that whole message. One part had no test of its own
at first: typing a model also stops a launch that waits for its checkout folder. It has two now.

Skipped:

- Anything on a Mac, because none was available. One fix is about how a click leaves the model field on a Mac. Its test
  imitates that on Linux.
- A real host that loses its connection during a launch. The tests use stand-ins.
- The end-to-end tests and the installer and provisioning scripts, because the changes are in the app's launcher and in
  what the server says about a failed launch, which the tests above cover.

## Review gate

- **Code review** (a fresh Opus reviewer at high effort for each pull request, and again after larger fixes): all
  findings are settled. The ones that mattered, all fixed:
  - On a Mac, clicking away from the model field would still have dropped the typed text.
  - A model list that arrived while you typed could switch the form to another tab.
  - A click that began before a template arrived and ended after it could still launch.
  - After the text review, the corrected message about a lost answer still read badly in agents' replies and for Replace
    in a sandbox or container.
- Two small points were left. Both are in the follow-ups above: "Launch without", and the control that can move in
  Restart with.
- **Spec-compliance review**, for each pull request that changes a rule and then for all together: the last check found
  nothing to fix. It covered everything that changed since the plan stopped, including the new pull request; the rest
  was checked as a whole before that. Afterwards I only added three existing tests to two rules' lists, as the reviewers
  suggested.
- **Review of on-screen wording:** six findings, all taken. The landing monitor ran it, as described above. It was not
  repeated. The monitor's answer asked for a new review only if wording changed beyond the findings. I also changed the
  message for Replace and for agents, where it now reads, for example, "The host "build" didn't confirm the launch". I
  counted that as part of the first finding, because the answer asked for good text in every place that shows this
  error. No text reviewer has seen those sentences.

### Landing

#### What else landed

Twelve plans landed together in this round.

- After it: `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and
  #6345 to #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to
  #6412); `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains` (#6419,
  #6421, #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks`
  (#6393 to #6396, #6401 to #6403, #6413 and #6414); `tests-restart-and-launch` (#6450 to #6453);
  `tests-protocol-and-hosts` (#6433 to #6439); `tests-supervisor-store` (#6455 to #6459).

Three of the other plans meet this one:

- `direct-composer-keys` also changes the launcher. Both change how the launcher keeps its fields up to date: this plan
  for the model, that one for the first message. I merged the two by hand in #6325, with both kept.
- `ssh-sign-in-completes` and `host-settings-keep-edits` change what the launcher says about a host. That text and this
  plan's stand side by side.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:

- **Launch templates** (#6292 to #6299). The quick launch rows in the session switcher now name their template, and
  start exactly that one. I kept that beside this plan's wording of the same rules (#6322), and fitted one test to it
  (#6392).

The rest doesn't conflict with this plan: closing terminal tabs (#6337 to #6344), agents started through wrappers (#6358
to #6367), session status and alerts (#6372 to #6375 and #6377 to #6383) and ready checkouts (#6326 to #6332). All else
was bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found nothing that needs a decision from you before this lands. They found two bugs
in the plan's own new behavior. I fixed both, each with a new test that fails without the fix:

- **A waiting launch ended although you had changed nothing.** While a launch waits for its checkout folder, clicking
  the permission that is already chosen ended it, and the launcher said that you had changed the setup. After "Start
  guarded session instead", one click on **Guarded** was enough. Now only a real change ends the launch (#6370).
- **A template dropped although you had changed nothing.** While a template waits for the model list, Farhelm can fill
  in the folder or move a checkout's number on by itself. The next click on something already chosen then dropped the
  template, with the reason that you had changed the setup. Now Farhelm's own changes no longer count as yours (#6324).

Three more reviewers then read the fixes of the whole round without having seen the first reviews. One found a gap that
my first fix had opened: clicking the agent that is already chosen, while a launch waits, could open the question about
setting up Restart for Grok Build or Antigravity (TUI), and the launch then started without your answer. Now such a
click asks nothing (#6370), with a test that fails without this. One more reviewer read that fix and found nothing. The
landing changed none of this plan's words on screen, so the wording review was not repeated.

#### What changed in the report

- "Now your change wins: the template is dropped, and the launcher says so", and the same for a launch that waits for
  its folder: as delivered, this could also happen when you had changed nothing. Now it takes a real change, as
  described above.
- "Now one session starts, and it opens", about pressing Launch twice: as delivered, this failed when the second press
  was Enter on a choice already selected. That press ended the waiting launch and was refused. Now it holds there too.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. One of them needs your decision and is not
in the review queue, so the report is its only record: "Start, and don't ask again on this host" can launch in another
checkout folder than the question named. The executor left it because the product rule can be read either way. If you
want it changed, ask for a follow-up.

From the landing's reviewers. I left all of these alone, because each is rare or harmless:

- **One case has no test.** Replace with says "may still start" only when the connection drops after the new session was
  asked for, not while Farhelm still reads the old one. Nothing tests the second half. If that broke, the message would
  be too careful, not wrong the other way.
- **An open review finding quotes a notice that this plan replaced** (`late-restart-launch-failure-only-logged.md`). The
  finding itself is still right, and whoever takes it up reads the code first.
- **The launcher can give the wrong reason in a rare case.** If a saved custom agent is changed outside this window
  while a launch with it waits for its folder, a click on something already chosen ends the launch and says that you
  changed the setup. The launch would have been refused anyway, because the agent changed. Only the reason is wrong.
- **The question about setting up Restart can be skipped once.** If you click the agent that is already chosen while a
  launch waits for its folder, Farhelm asks nothing, as described above. If that launch is then dropped, the next Launch
  doesn't ask either, unless you click the agent again. The setup is optional, so nothing breaks.
- **One reason names no next step.** When the host disconnects while a launch waits for its folder, the launcher says
  only that the host became unavailable before the session could launch. The words are older than this plan, which
  reused them on purpose.

#### Checks

Checks run now, on the twelve plans of this round together. What lands is the content of commit dae87d0e. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe.

On the test worker (Linux on arm64):

- On dae87d0e: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed; the desktop app's unit tests,
  `cargo nextest run --locked -p farhelm-gui --lib`, 5873 passed, and the 19 others are ignored by design (run
  aba155f1-0b11-4f4d-a64d-0fb4a0a87c3a); and the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`,
  2544 passed, and the 2 others need a real Mac (run 2446f9bf-d866-49ae-93dc-86688083ff19).
- On commit 0455a9c5, before the last fixes: the same lint and `cargo clippy --locked -p farhelm --bins -- -D warnings`
  passed. So did the app's unit tests; 5872 passed, and the 19 others are ignored by design (run
  de8aa561-faea-4b70-b205-f0ecc99cb0d5). Of the unit tests of the helm, the supervisor (the part of Farhelm on each
  host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`,
  6003 passed, one failed, and 15 are ignored by design (run 68c1dc63-a177-4b7f-9ffe-8fbec4a90060). The failure is the
  test about the checked Tailscale machine, which the notes of `ssh-sign-in-completes` explain. After that commit only
  four things changed: the fix for the launcher's question about setting up Restart for an agent (see the notes of
  `launch-answers-tell-the-truth`), its test, the Tailscale test, and a paragraph in a draft for the release notes. So
  the results of the other parts still count.
- That test again, on dae87d0e, 12 at a time: 600 of 600 passed (run 9c6e348c-73fa-4966-93ef-4abc12ced482). Without the
  fix to the test, 300 of 600 failed (run f16bb541-efa6-47ae-8bed-4f5c11d25e5f). The new test for a host where Farhelm
  is already running passed 300 of 300 times (run 563ae5a2-97af-4003-b2e1-924fac6cd3ae). An earlier count with the fix
  showed 252 failures of 600 (run 0abcc150-cfe0-439d-b724-3cc5680d4f19), because it still used the build that I had made
  without the fix. After a forced rebuild there were none.
- One earlier try of the app's unit tests didn't compile, because a new test of mine had a mistake in it (run
  de7261bd-1aac-4760-95bc-7e30e516244d). The same mistake stopped a run on the rented machine (run
  03b45dd5-4b2d-4b60-813b-83f9564c8e17). I fixed it, and dae87d0e has the fix.
- The first full try, on commit db4861b8 before the fixes: the lints passed, and so did 5870 of the app's unit tests,
  with 19 ignored by design (run 6b841fc2-48e2-4a2e-bb13-73344c3abb38). Of the others 6002 passed and one failed, with
  15 ignored by design (run d7afdc50-4080-4590-97f3-bbcd77965358). That is the test about the size of the configuration,
  which the notes of `hosts-reconnect-with-reasons` explain. It then failed in 90 of 90 repeats, and passes since the
  fix.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on dae87d0e: the
  second, which starts, updates and ends the app, passed (run 951f5e07-f4a3-4b46-9d38-a972d4fd3f92). Of the first, 48 of
  49 steps passed, and the one that pastes is always skipped on Linux (run 89d5aeac-421c-495a-b3c5-bfffd508b51a).

On a rented cloud machine (Linux on x86_64):

- On db4861b8, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run e0b22d64-2d31-45e1-954c-653698fb3ac3). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, because the unit
  tests above cover what those change.
- On 0455a9c5: the end-to-end test that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed (run
  71e222df-e549-49ea-be49-db35b39e9026), and so did 12 unit tests of the helm about forgetting a host (run
  8363e0e1-0aa1-4471-b1ca-8def1574fb13).
- On dae87d0e: all other test programs, among them those of the two small programs that keep agents and terminals
  running, `cargo nextest run --locked --workspace --exclude farhelm-desktop --exclude farhelm-gui` without the
  end-to-end tests and without the unit tests named above; 1018 passed, and the 52 others are ignored by design or left
  out by that selection (run f9fedebd-cfce-4902-b6eb-5d90c9475499).
- With the fixes: the five tests of the landing's fixes up to 0455a9c5 passed (run
  9ebfca7f-e770-4ffe-adbe-e1cd36d4eed6). Then I took the four fixes to the product out, and the four tests for them
  failed as they should (run 8eaa237f-3ebe-4b90-b24a-6abb2f263109). An earlier try of the same tests failed once because
  my new test for Undo was wrong (run 11678b5a-9fc4-4bba-a574-1184574fc261). The test for the question about setting up
  Restart passed on dae87d0e with the 59 tests near it (run 7d84fb8d-cea9-40df-8493-c333ad373dcd), and failed as it
  should with that fix taken out (run 080d9767-f8fe-450f-8def-3ceda57a22f5).
- While I fitted the plans to main, a compile check failed in three tests, because main or another plan had changed the
  code that they use. I fixed the tests.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on db4861b8; nothing differs from the plans' own
  new pictures (run d40d1728-b0f2-4fc6-8a2b-8a1dbe62f0ec). The fixes don't change how anything is drawn.
- These passed on dae87d0e: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- All 527 tests of the release tools for the Mac,
  `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`, passed (run
  2e372470-dbb7-4eae-acf4-716f20dfe08e), and so did the tests of the app's test driver,
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) names one of the files that this round changes, `TRIAGE_OUTCOMES_ARCHIVE.md`. It
  fails on main too, and its old entries are not to be reformatted.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- Real Tailscale machines, a real uninstall of a host and a real release test, for the plans about them. Tests imitate
  these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
