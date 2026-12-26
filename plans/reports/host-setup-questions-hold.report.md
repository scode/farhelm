### What this was about

Adding and managing a host asks questions, opens menus and shows messages. In nine places these didn't do what they
showed. A click could land on another command than the one you aimed at, because the menu had changed underneath. An
Enter could take a machine over from another Farhelm after a click on the question's text. A refused command could leave
its only message in Hosts while you were looking at your sessions.

On 2026-12-24 you decided to fix all nine: a stray click or key must not turn into another action, advice that can't
work gets corrected, and what Farhelm refuses or drops is reported where you are, or in a notice if you moved on.

### Things you should know

**Questions in Add host and Host settings**

- After a click on the text of the take-over question, or of the one about discarding unsaved host settings, Enter
  cancels.
- If Add finds that another Farhelm manages the machine after you turned to something else, the dialog says that
  pressing **Add** again takes it over.
- The question that sets up a host again closes when that host is removed.

**A host's menu**

- It closes when its commands change while it is open, as a session's menu does. It stays open when a command only
  becomes greyed, and its title keeps the words it opened with.
- **Update and Re-run can now refuse to start.** Because the title stays, it can name an old address after a new one you
  saved took effect. Update and Re-run in that open menu then don't start. A line in Hosts says why, and while Hosts is
  closed a notice leads there. The plan didn't foresee this; the code review found it.
- When only **Remove**, **Delete** or **Uninstall** can act, it no longer starts on one of them, but on its first
  command, which is greyed. If you open the menu of an idle host with Up, it still starts on its last command, which is
  Remove or Delete, because Up asks for the end of the menu. The plan kept that.
- **Retry** does nothing if it was drawn as a reconnect and has since become a repeated deletion, or the reverse.

**While a session is starting**

- The commands that have to wait are greyed and say so, in the menu and wherever else they appear: **Update** and
  **Update all** in Hosts, **Sign in** where it retries the connection, **Remove** in the dialog that explains a
  refusal, and the button that confirms an uninstall. Screen readers get the reason too.
- Only a session started from this window greys them. While one starts that an agent or another window started, the
  commands work as before.
- The greyed **Update** in a host's row can still be reached with Tab, so that a keyboard user gets the reason.
- **Add** in Add host, and the buttons of an open setup or removal question, stay available and give the reason when
  pressed. The plan decided that.

**Review host on an agent's card**

- Pressing it again while its own Add host dialog is open does nothing. The card used to tell you to close the open
  dialog, and closing it denies the agent's request.
- When the dialog of another waiting request is open, the card says: "Add host is already open for another request.
  Finish that request first: closing the dialog denies it." The plan had "Another agent's", but one agent can have two
  requests waiting.

**New notices, while Hosts is closed**

- A new host's setup that didn't start says so, with a button that opens Hosts.
- A "don't ask again" that couldn't be saved says so, with a button to the setting.
- A command on a host that was refused, didn't start or has to be chosen again: "An action on build-box didn't finish.
  Open Hosts for details." The button shows that host's row. **Update all** has one of its own. A refused Update or
  setup of a listed host has none, because it already marks the host in the sidebar.
- With "Remove hosts without asking" on, a refused Remove now opens a dialog with the reason. Before, the reason was
  only in Hosts.
- The dialog that offers **Forget this host** after a refused Remove closes when that host is gone, as the question
  before it does.

### Open questions and possible follow-ups

- **A line in Hosts can go on blaming a session start that is over.** If a command didn't start because a session was
  starting, the line at the top of Hosts stays after the session has started. The new notice that leads to it stays as
  well. It is out of date, and nothing is lost by believing it. This case was added to one of the findings only after
  you had decided it, so your decision doesn't cover it and I left it out. It is queued for triage as
  `launch-refusal-line-outlives-launch.md`. I recommend showing the line only while a session is starting, which is a
  small fix.
- **Cancelling the sign-in of an Uninstall posts a notice.** If you choose Uninstall, Farhelm asks for an SSH sign-in,
  and you cancel that, a notice says that the action didn't finish, although you ended it yourself. The new rule about
  these notices says that every such result posts one. Telling a cancel from a failed sign-in needs a new piece of state
  for this one press. I recommend leaving it.
- **A failed uninstall is still reported only in Hosts.** An uninstall that starts and then fails posts no notice. The
  sidebar just stops showing "Uninstalling", so you can believe that Farhelm is gone from the machine. The plan left it
  out because your decisions here cover commands that are refused or don't start, not a run that fails partway. It is
  queued for triage as `failed-uninstall-reported-only-in-hosts.md`. I recommend giving it a notice of its own, which
  can lead to the host's row the way the new ones do.
- **The docs page about agents' requests names a button that doesn't exist.** It says **Open add dialog**, and the app
  says **Review host…**. That was so before this plan. I left it because code changes don't edit docs pages. The next
  docs refresh should correct it.

### The PRs

- #6565: the questions keep focus on **Cancel**, say how to continue, and close with their host.
- #6566: a host's menu closes when its commands change.
- #6567: the menu no longer starts on Remove when nothing else can act, and Retry does only what it showed.
- #6568: no advice to close an agent's own Add host dialog.
- #6569: host commands that have to wait for a session start are greyed and say why.
- #6570: a notice when a new host's setup doesn't start, or a "don't ask again" isn't saved.
- #6571: a notice when a command on a host is refused after you moved on.

### Checks

The builds and tests ran on a rented Linux machine, the pictures on the development machine.

- The whole stack before the last wording fixes: 2881 tests passed, covering hosts, menus, questions, notices, sign-in,
  the session list, approvals, settings and the launcher; run `0e07dd79-31c2-459f-b54d-eee81a4a6257`.
- Each PR built and tested alone, the last four after the wording fixes. The launcher's tests are not in these runs:
  they all ran with the whole stack, and the wording fixes don't touch the launcher. All pass:
  - #6571: 2042 passed; run `56d4ac98-1a4d-4d4f-b7b0-15eecc17d880`.
  - #6570: 2034 passed; run `a9f32e6b-6c47-471e-b32f-8668d42c961d`.
  - #6569: 2027 passed; run `1e355eb8-72c8-4406-89c5-53da36281fa1`.
  - #6568: 2018 passed; run `cb9b518f-4e57-4533-ad08-89a64a335974`.
  - #6567: 2015 passed; run `6c748839-4c72-4584-9662-cb7b3d55e60a`.
  - #6566: 2014 passed; run `cddc9694-019a-41fc-8c90-e8f44fe7bc86`.
  - #6565: 2010 passed; run `bb64c70d-e11a-47ed-b4c2-1a6977dae664`.
- The app's reference pictures of hosts, menus, dialogs, questions, notices, settings, approvals and the session list
  (`check-gui-goldens.py`): all match, before the last wording fixes, which no picture shows; run
  `21818725-514d-488a-96ac-623478e20d11`. There is no picture of the new notices or of the greyed commands: they use the
  look of the existing ones, and the pictures don't show every notice.
- Clippy, tests included: clean, for the whole stack and for each PR. The changelog format check and the test sleep
  check: clean. `spec-for check`: 0 errors.

Reused: none. Skipped, with the reason:

- The tests of the rest of the app, the helm and the supervisor: nothing in them changed.
- The end-to-end tests and a real host: every change is in what the app draws and sends, which its own tests run against
  a fake helm.
- The Mac and the installer: nothing in the change is specific to them.

### Reviews

- **Code review** (Opus, high effort), once per PR, and once for the fixes made after the reviews. It rated nothing
  high. Its most important findings: Update and Re-run could go to an address the menu didn't show (#6566), and Enter on
  the greyed **Remove** in the refusal dialog removed the host as soon as the session had started (#6569). Everything is
  fixed, except the notice after a cancelled uninstall above and one optional test. Choosing a command on a host takes
  that host's older notice away, and only Retry is tested for this. I left the others untested, because they all call
  the same function as they start.
- **Spec-compliance review**: reviewed clean for the whole stack, then corrected locally: after it, only the wording of
  a few messages changed, and no rule quotes those. Before that, the five PRs that change rule texts were reviewed one
  by one. Their findings are fixed. The most important one: Update and Re-run didn't say why they did nothing after an
  address change.
- **Rule texts.** You approved two texts word for word, about when a menu or question closes by itself and about which
  messages have a button to a setting (R-2805S, R-9BKQW). Both are in place. Two others also carry words that other
  plans had added since (R-X9EF2, R-V5WP6). Two differ from what the plan proposed, and the rest are as proposed:
  - The rule about **Review host** says "another waiting request" where the plan said "another agent's" (R-G4PW5), for
    the reason above. Its summary now also says that the reason names the other request.
  - The rule about what waits for a session start says "every launch this window sent" where the plan said "every
    launch" (R-X9EF2). That is what the app has always done.
- **Four rules changed that the plan didn't list.** Three name the menus that close by themselves, and would have been
  untrue without a host's menu (R-V4P1S, R-KR9GC, R-PZA4M). The fourth says that a host's open menu keeps the title it
  opened with, because it is the exception to "the app shows the newest state" (R-H800G). None changes what you decided.
- **User-facing text review** (Gemini 4 Neon, high): seven wording fixes, all applied, one of them shortened. The
  notices about a "don't ask again" now name the setting to turn on, and the notice about a command says "didn't finish"
  where the plan had "needs another look". You hadn't approved these words one by one; the plan left them to this
  review.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550).
- After it: `terminal-links-open-whole` (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to
  #6599); `session-pane-cards-offer-help` (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589);
  `tests-direct-agent` (#6620 to #6623); `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to
  #6637); `rules-sessions-and-launching` (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681);
  `rules-reach-their-code` (#6691 to #6695).

Three of the other plans meet this one:

- `trash-counts-and-warnings` closes the Trash questions once nothing they name is left. This plan had added a similar
  check for its own questions. One check, the stricter one, now serves both.
- `rules-sessions-and-launching` rewrites a rule to which this plan adds a sentence, and the texts are joined.
  `trash-counts-and-warnings` only adds tests to the list under another rule that this plan changes.
- `launcher-lists-stay-steady` uses the same words for things that wait for a session to start.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps), and eleven of the twelve
plans of the round before that one (#6301 to #6459, with gaps). Several of them changed the same commands: updating all
hosts four at a time, setting up a host again, removing a host that takes long, and forgetting a sandbox. I joined them
with this plan by hand, mostly in #6569 and #6571. While I checked the round, main also gained #6706 and #6709, which
record reviews, TODO entries and opinions of the product council, and #6708, which corrects the words of one refusal
about configuration imports. The rest that main gained is a change for dictation apps on a Mac (#6675), a test fix
(#6676) and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and nothing that needs a decision from you. They checked the two choices
below on purpose and agreed with them.

**Two things about the app were decided at landing:**

- **Uninstalling Farhelm from a host while a session starts (#6569).** Since the round before the last one (#6422), main
  showed a dialog with the reason if a session began to start under the open question and you then confirmed. This plan
  greys **Uninstall** in the question at that moment and says why, so the dialog could never open. I removed it. The
  entry for the release now describes the greyed button.
- **Removing an SSH host that takes longer than 20 seconds (#6571).** Farhelm then says in Hosts that the removal
  carries on. If Hosts is closed, this plan's new notice now appears for that case as well: "An action on build-box
  didn't finish. Open Hosts for details." Otherwise you would not learn of it. The rule on these notices (R-1AZV3) says
  so, and a new test checks it.

I also corrected one comment that a reviewer found incomplete (#6571). Three fresh reviewers then read all the
corrections that the landing made after the first reviews. They had nothing to add here. The two choices above were part
of what the first reviewers read. Later I only added "doesn't finish in time" to the entry for the release about the new
notice, and checked that myself. No new words appear on screen because of the landing, so the wording review was not
repeated.

#### What changed in the report

- "A command on a host that was refused, didn't start or has to be chosen again" gets the new notice: so does the slow
  removal described above.
- "Two differ from what the plan proposed": it is three rule texts now, because of the same removal.
- "After it, only the wording of a few messages changed": the landing also made the two choices above.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's four follow-ups still stand, with the reasons given in the report: the line about a session start that is
over, the notice after a cancelled sign-in, the failed uninstall that only Hosts reports, and the docs page that names a
button wrongly. The landing's reviewers added none.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 97ee7bdf, on top of
what main gained while I checked: #6706, #6708, #6709 and bookkeeping of plans. None of the runs below includes those.
#6708 changes only the words of one refusal and its release entry, in files that this round doesn't touch, and no test
of this round quotes that refusal. Merging gives the commits new ids. "The fixes" below are the landing's own, made
after the first reviews. The notes of these plans describe them. One changes what the app does: which addresses in the
terminal are links. The others change comments, tests, the text of rules and a release entry.

On the test worker (Linux on arm64):

- On commit 97ee7bdf: the tests of the terminal's text model, which decides what is a link,
  `cargo nextest run --locked -p farhelm-grid-model`; 146 of 146 passed (run 637bdbdd-33d7-4e9e-97b9-5a5afe043dc3).
- With two deliberate mistakes in the code for links, the test of long addresses fails, as it should (runs
  3d98059c-7906-46dc-9b0e-85c280919ad9 and 3b6d55fd-c655-4e52-a670-2d9931561665). Without them it passes (run
  3cf6c1b8-050f-4e43-b61f-ef664f92f0b8).
- On commit 47c68c16, which differs from 97ee7bdf only in one rule, one comment, that test and a release entry: all unit
  tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6130 passed, and the 19 others are
  ignored by design (run 013cdbc8-bc8f-41b2-9c54-97d67a5c85d1).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 520ba46e,
  before the fixes. Of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  685bef50-75a9-4ad2-b864-46ef9cbc7436). Every step of the second passed (run 008b01e3-709c-48aa-b35e-154db50634a0).
  Neither has a step about links.

On a rented cloud machine (Linux on x86_64), on commit c279e0b3, before the fixes. Outside the app, they change only
comments and the text of rules, and the text model was tested again as said above:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7624 passed, one failed,
  and the 180 others are ignored by design (run 9cffc016-b91c-4562-8e9c-b70d12e53c11). The end-to-end tests are among
  them, also the one that builds a real container image. One of those that passed checked nothing, because it needs zsh
  and the machine had none.
- **The one failure is a fault in a test, not in this round's work.** The test is
  `github_checkout_dispatch_paths_preserve_authority_and_require_configuration`. It lets the program that keeps a
  session's terminal refuse to start, and checks that Farhelm reports the refusal. Its stand-in for that program
  sometimes ends before Farhelm can look at it, and Farhelm then gives another reason. I ran the test 400 times as it is
  on main, and it failed 164 times. With a stand-in that first reads what Farhelm sends it, it failed in none of 400.
  The ids of these two runs were not kept. No plan of this round changes that test or its stand-in, so I left it. After
  the round I will record it in FLAKES.md and TODO.md, with that fix.

Two earlier runs, while I fitted the plans to main, had failures of my own making, which are fixed. Two of 965 tests
around the joined code still expected what one side alone did, and once the app's tests did not compile (runs
9fa8524a-dd8a-4690-8b5f-ea2dffbc37a2 and c42300e3-dc5a-44ad-a435-68b7d02a28d0). All of these tests are in the later run
of the app's tests above.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit 47c68c16, which differs from 97ee7bdf as said above: the tests of the app, of the desktop program around it,
  of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6506
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51871181232.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 65dd9589, before the fixes. Nothing
  differs from the plans' own new pictures (run 3f81641f-3660-445e-9721-e84383eb42fc). The fixes don't change how
  anything is drawn.
- These passed on 97ee7bdf: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The first of them also passed at each of the
  round's 118 commits.
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app, passed on commit
  753e20b1, an earlier state of the round. Since then the tool has not changed, and in the app's own code only comments,
  rule text and one test have.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- The tests of the installer. Of what they cover, the round changes only a comment.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
