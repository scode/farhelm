## What this was about

Twelve findings in the review queue about the session launcher: its search, its Model field, and two ways of launching
from the keyboard. In each, words you typed were misread or thrown away, a message said something untrue or stayed after
its cause was gone, or a press did nothing and didn't say so. You decided on 2026-12-24 to fix them. All twelve are
fixed as you decided. One stays in the review queue for a second part that you have not triaged (see below).

**Search**

- **An old agent or a shell chosen.** An old agent is one that Farhelm no longer offers. If you opened such a Grok or
  Cursor session with Clone or Replace with, or had chosen Bash or Zsh, typing "grok" found nothing, and the results
  pointed to a Model field that wasn't there. Agent and model names are found again. With an old agent, "yolo" and
  "guarded" set the permission again too. While the form shows the old session's own permission flags, those two words
  tell you to choose an agent first, because setting the permission would remove the flags. (Two findings.)
- **"farhelm" and "helm".** Enter used to choose Antigravity (Farhelm). Matching folders now come first, then matching
  recent setups, then the agent, so Enter takes the folder when one matches.
- **Effort words.** Typing "high" before the model list had loaded offered to name the session "high". The results now
  say that the efforts are loading, or couldn't be loaded.
- **`folder:` and `recent:`** said that nothing matched although the history hadn't been read. They now say that it is
  loading, couldn't be loaded, or can't be searched because the host isn't connected.

**The Model field**

- A message about a model could stay under the field after its cause was gone, and then block Launch or Restart. It now
  goes away when you empty the field and press Enter, or settle the model in another way, for example by choosing
  another agent. (Two findings.)
- Typing again after a pick or Escape could add to the words shown there, as in "Harness defaultopus". It now replaces
  them.
- Once the list was closed, a click in the field, Up or Down didn't open it again. Now they do.
- Switching to another app and back threw away the typed text. It now keeps the text, its message and the list as they
  were.
- The plan also wanted a click elsewhere in the launcher to apply typed text, or to keep it with a reason. An earlier
  plan (`launch-answers-tell-the-truth`) had already done that.

**Launching**

- **"Launch without"**, the answer that starts Grok Build 2.x or Antigravity without setting up Restart, could close its
  question and do nothing. The launcher now says why it didn't launch.
- **Enter on Grok Build 2.x or Antigravity** only chose the agent. It now launches too, as on other agents, unless the
  question about setting up Restart opens. If you change the setup before the launch goes out, the launch is canceled
  and the launcher says so. A later press that is refused cancels it too.

## Things you should know

- **Enter on an agent button can now replace a session.** In Replace with, that press deletes the old session once the
  new one runs, without another press, as for other agents. You approved this on 2026-12-24. It uses the permission and
  destination you saw when you pressed, and any change cancels it.
- **Launch moved away under the pointer.** The code review of the Model field led to a fault that this plan would have
  added. Pressing Launch with typed text applied the text and removed the message at once, so the button moved before
  you released the mouse, and the click was lost. The form now keeps its height until the release.
- **A refused Enter on a recent setup now ends an earlier launch that still waits.** Enter on a recent setup in the
  empty search counts as pressing Launch. If that setup can't be used, the launcher says why. A launch that you had
  pressed before, and that still waited for its checkout folder, could start all the same. Now it doesn't, and neither
  does one that waits while Farhelm checks whether to offer Restart setup. One case is left; see the follow-ups. All
  this comes from reading the code and from tests; nobody has reported it.
- **One item stays in the review queue, shorter.** The finding about `folder:` and `recent:` had gained a second part
  that you have not triaged: the list of recent setups beside the form is empty, without a reason, when the history
  couldn't be read. I removed what is fixed and kept that part (`history-search-says-no-match-while-unread`).
- **Three other items in the review queue have new text**, because this work settled part of them or changed words they
  quote. None is triaged yet:
  - `launch-dead-during-setup-check`: Launch no longer ignores you while Farhelm checks whether to offer Restart setup,
    but nothing shows that your press is waiting. That can take up to about twenty seconds when another host is slow.
  - `search-empty-message-names-missing-control`: the search no longer points to a Model field that isn't there. It
    still says "No effort matches", for example, for an agent that has no effort setting.
  - `model-search-says-no-match-after-failed-list`: only the words it proposes changed, to match the new ones for
    efforts.
- **Five rule texts say something that you have not approved.** Two are rules whose wording you approved and that now
  say more (`R-5BEXS`, `R-BFTM7`). Three were not among the changes you approved (`R-45WFZ`, `R-T7TEN`, `R-QHP63`). None
  changes what you decided:
  - The rule for "Launch without" (`R-5BEXS`) has one more sentence. If you press an answer before the current form has
    been drawn, the press is ignored and the question stays. That was already so; without the sentence, the rule would
    have promised a reason there.
  - Farhelm takes an answer to such a question only once the screen shows what you need to see before answering. The
    message that a template was dropped now counts as one of those things (`R-45WFZ`).
  - An agent that Farhelm no longer offers counts with the permission that the form shows for it, when Farhelm decides
    whether to show the red warning that a switch of agent made the permission more dangerous. The old rule text was
    untrue for such agents (`R-T7TEN`).
  - The rule about text typed in the Model field keeps two statements from an earlier plan that your approved text left
    out: the text waits while the Command tab is open, and a custom agent that you choose later takes the text as its
    own model. I kept them because nothing you decided drops them (`R-BFTM7`).
  - The rule about a launch that waits for its checkout folder has one more sentence, for the fix described above: a
    later press of Launch that is refused ends the wait and shows its own reason (`R-QHP63`).

## Open questions and possible follow-ups

Nothing here blocks approval.

- **"farhelm" and Enter where the folder can't change.** In Replace with, and with a new sandbox or container chosen,
  the folder can't be changed. A folder that matches "farhelm" now stands first there too, and Enter on it is refused
  with a reason. Before, Enter chose Antigravity (Farhelm). The ranking you approved has no exception for this, so I
  added none. In Restart with nothing changes, because the agent can't be changed there either. You can keep one order
  everywhere, or not put folders first where they can't be taken. I recommend the second: it is a small change, and the
  first row there can only be refused.
- **"farhelm" and an earlier setup.** If no folder matches and you have started Antigravity (Farhelm) before, Enter now
  takes that recent setup, with its folder and settings, instead of the agent alone. That follows from the ranking you
  approved, so I left it. I recommend leaving it.
- **A refused Enter doesn't stop a launch while the Restart setting is being saved.** After "Set up and launch", Farhelm
  saves the setting and then launches. If you press Enter on a recent setup that can't be used in that moment, the
  launcher says why, and the launch from "Set up and launch" still starts. I left it because it was so before, no
  finding or decision covers it, and the save is normally quick. You can leave it, or have such an Enter end that launch
  too. I recommend leaving it unless you see it happen.
- **The folder field has the same dead click that the Model field had.** With its list closed and the field focused, a
  click doesn't open the list again; Down does. Your decision covered only the Model field, so I left it. It is not in
  the review queue or in TODO.md. You can leave it, or ask for a TODO entry to make a click open the list. I recommend
  the entry, so that both fields behave the same.
- **Two messages give advice that doesn't always work.** When the recent folders can't be loaded, the search says
  "Couldn't load recent folders. Type a path instead." When the host isn't connected, it says "This host isn't
  connected, so its recent folders can't be searched. Type a path instead." In Replace with and Restart with you can't
  choose a folder, so a path typed there is refused with a reason. For a new sandbox or container the same holds for the
  first message; the second doesn't show there. The plan gives the first text, and the agent that lands the plans
  settled the second when it answered the wording review, so I kept both. You can leave them, or drop "Type a path
  instead." where the folder can't change. I recommend the second: it is a small change.
- **A cancellation can blame you for a change that Farhelm made.** Suppose you press Enter on Grok Build 2.x or
  Antigravity, the default folder changes by itself before the launch goes out, and you then click that agent again. The
  launcher then says "because you changed the setup". Nothing wrong is launched, and it takes a rare order of events, so
  I left it. I recommend leaving it.

## The PRs

- [#6649](https://github.com/scode/farhelm/pull/6649/changes): search with an old agent or a shell chosen.
- [#6650](https://github.com/scode/farhelm/pull/6650/changes): effort words before the model list has loaded.
- [#6682](https://github.com/scode/farhelm/pull/6682/changes): `folder:` and `recent:` say what happened to the history.
- [#6704](https://github.com/scode/farhelm/pull/6704/changes): four repairs in the Model field.
- [#6705](https://github.com/scode/farhelm/pull/6705/changes): switching to another app.
- [#6707](https://github.com/scode/farhelm/pull/6707/changes): "Launch without" says why.
- [#6710](https://github.com/scode/farhelm/pull/6710/changes): Enter on an agent button launches.
- [#6711](https://github.com/scode/farhelm/pull/6711/changes): "farhelm" finds folders first.

## Checks run, reused and skipped

The eight PRs were first finished on an older `main`. The plan then stopped until the wording review could be run. After
that I moved the PRs onto a newer `main` (250 commits later) and applied that review; "this round" means this second
part. The tests below ran in it, on a rented Linux machine unless noted.

Run on the final code (after these runs only a rule text, its history note, a changelog draft and a commit message
changed):

- All tests of the desktop app: 6169 passed (recorder run `7a17c870-0066-4f60-9660-793c741ba804`). 19 are left out of
  such runs on purpose, mostly benchmarks and the pictures.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`: passed.
- Six deliberate breaks in the behavior that this round added or changed: each made its test fail (`784ecc7d`,
  `39b7ee52`, `60897a7f`, `186b9980`, `b0a01472`, `38bd1095`).
- The reference pictures of the launcher and of templates, on the development machine: all match, none changed
  (`80373426-de8c-4522-974e-06c8c4432e86`).
- `cargo fmt`, `scripts/check-gui-lints.py`, `scripts/check-test-sleeps.py`, `scripts/spec-for check`,
  `scripts/check-agents-md.py` and the changelog check, on the development machine: passed.

Reused from before the move to the newer `main`:

- The deliberate breaks for the other fixes of behavior, run on each PR while it was built (the PRs then ended at
  `320d4838`). Each made the expected tests fail. The run ids are in the plan's working log
  (`plan/launcher-finds-agents-and-models`). They still count: this round changed the words of some messages, but not
  what those fixes do, and the same tests pass on the final code.

Runs that failed without a deliberate break, all corrected since. The first is from this round, the others from before
the move:

- `236e4fb1`: a new test did not compile.
- `bec1121d`, `45827b8d`, `218cd6b1`, `026230b0`: the lost click on Launch described above. In `bec1121d` and
  `218cd6b1`, one new test also had a wrong setup.
- `ddc4e04f`: a mouse release at the very edge of the form went unnoticed.
- `acd70d92`, `1d0a182d`, `adfa4356`, `d1c75425`, `83d234aa`, `be9e90e7`, `c1a180a0`, `113a1b76`, `a2302d6a`: mistakes
  in the setup of new tests.
- `e646d2ef`, `56c64979`, `04620e03`: did not compile.

Skipped: the tests of the helm, the supervisor and the installer, because only the desktop app changed.

## The review gate's outcome

- **Code review, before the move** (a fresh Opus reviewer at high effort for each PR): two must-fix findings, both
  fixed. One was a missing red warning in #6649: with Guarded chosen over an old Cursor session, a switch to an agent
  that starts in YOLO said nothing. The other was in #6704: the fix for the lost click could go on hiding later
  refusals. That PR was reviewed a second time after its fixes, and the reviewer then checked the result. The smaller
  findings are fixed too, apart from two that you find under the follow-ups above: the cancellation that can blame you,
  and the ranking in Replace with.
- **Code review, this round** (a fresh Opus reviewer at high effort, on everything that changed since): five small
  findings. Four are fixed, among them the launch that could still start after a refused Enter. The fifth is the advice
  to type a path, under the follow-ups above. The reviewer then checked the fixes and asked only that the pull request
  also mention the launch waiting for its checkout folder, which it now does.
- **Spec-compliance review, before the move:** each PR, and then the whole stack in two parts. The small corrections
  from the single reviews are made. The whole-stack review found one more missing red warning, again in #6649. An old
  Grok session whose permission a template had reset shows "Guarded", and a switch to an agent that only runs in YOLO
  said nothing. It is fixed and has a test. A last review of that fix found nothing else to fix.
- **Spec-compliance review, this round:** the whole stack again, in two parts: one part was clean. The other found one
  gap, fixed and checked locally: the short form of the rule about a launch waiting for its checkout folder didn't name
  the refused press that its full text names. Neither found a rule that needs your decision.
- **Approved rules:** you approved the wording of eleven rules on 2026-12-24. Nine have exactly that wording, and two
  say slightly more (see above). They cover what search finds, how the Model field behaves, what "Launch without" and
  Enter on an agent button promise, and what a refused launch shows (`R-5N5HH`, `R-6HS4Y`, `R-PZ31S`, `R-HX6HR`,
  `R-BFTM7`, `R-CE2QH`, `R-5BEXS`, `R-Q8HQG`, `R-TZDNA`, `R-EYQVX` and the new `R-P8CTX`).
- **The review of on-screen wording:** done. The plan had stopped for it, because the tool it needs was signed out where
  the plan ran. The agent that lands the plans ran it on its own machine (Gemini Neon at high effort) and said which
  findings to take. All nine are in:
  - Four as the reviewer wrote them: the texts for a failed effort list and for no matching model, and the two for a
    changed list of custom agents and for a YOLO setting that is still being saved.
  - One after a test showed that it is true: with the host not connected, a path typed in the search does choose the
    folder.
  - Four in the landing agent's own version: the texts for recent setups that couldn't be loaded, for a model list that
    arrives while you type, and for a setup that changed before the launch (two findings, one text).

### Landing

#### What else landed

Six plans landed together in this round.

- Before this one: `recipes-and-containers-settings` (#6683 to #6690); `screen-readers-hear-changes` (#6660 to #6670);
  `screen-readers-reach-controls` (#6651 to #6659).
- After it: `replies-match-session-changes` (#6712 to #6720); `agent-commands-answer-cleanly` (#6698 to #6703).

Three of the other plans meet this one, without conflict:

- `screen-readers-reach-controls` lets the keyboard scroll the launcher's messages. This plan keeps the form's height
  while the mouse button is down. The two fit.
- `screen-readers-hear-changes` has the launcher's refusals read out, and that covers this plan's new ones.
- `replies-match-session-changes` changes which launches your recent setups come from. This plan changes only how the
  search looks through them.

This plan had been moved to a recent main before it was delivered. Since then main had gained six of the fifteen plans
of the round before this one: `tests-direct-agent`, `rules-terminal-and-agents`, `rules-hosts-and-app`,
`rules-sessions-and-launching`, `trash-counts-and-warnings` and `rules-reach-their-code` (#6606 to #6695, with gaps).
One of them had moved the rule about the red permission warning (R-T7TEN) to another file. I made this plan's change to
it there (#6649). While I checked the round, you merged two more fixes in the app. #6734 ignores the later clicks of a
double-click on permission requests, forms and approval cards. #6739 puts the warning at the top of the question about
importing settings. Neither touches what this plan changes. The rest that main gained is bookkeeping.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all six plans against each other and against what main gained, partly in samples. They worked by
reading, before #6734 and #6739 came in. I read those two against the round myself. They found no broken rule, no bug,
and nothing that needs a decision from you.

I changed nothing in this plan apart from the moved rule. Its full text also lost two examples, and a reviewer confirmed
that it still says the same. No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- The rule about the red permission warning is shorter than the text you see described, as said above. What it requires
  is the same.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main,
  also those it calls "final". The results below are from after it.

#### Leftovers

The executor's six open points still stand, with the reasons and recommendations given in the report:

- In Replace with, Enter on "farhelm" is refused when a folder matches.
- Enter on "farhelm" takes an earlier setup when no folder matches.
- A refused Enter doesn't stop a launch while the Restart setting is being saved.
- A click doesn't open the folder field's closed list again.
- "Type a path instead." can't always be followed.
- A cancellation can blame you for a change that Farhelm made.

The landing's reviewers came across the last two again and agreed that they do no harm: where the folder can't change, a
typed path is refused with a reason, and after a cancellation that blames you, nothing wrong is launched. They also
noted these, which I left alone:

- **One guard can't be needed today:** a message for an answer given while the host's YOLO setting is being saved. The
  rule you approved names the case, so it stays.
- **Two drafts for the release call the same agent "Antigravity" and "Antigravity (TUI)".** The person who edits the
  release notes settles that.
- **The docs pages about the launcher** may not mention the new search and Enter behavior. Plans don't edit those pages.
  The next refresh of the docs covers it.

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
