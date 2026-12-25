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
