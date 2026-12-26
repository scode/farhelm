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
