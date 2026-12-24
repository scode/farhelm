## What this was about

Some messages in the desktop app told you which setting to change and left you to find it. The TODO entry behind this
plan was about the first launch of a repository when no checkout folder is set. The session launcher already asks for
that folder in place, so you decided to keep that field as it is and to use the plan for something broader: one way to
open Settings at a given control, and a button beside each message that names one. The planning page listed ten such
messages. You took one out, the notice about a late Always allow answer.

The other nine now have their button. It opens the dialog with keyboard focus on the control that the message names:

- In the session launcher, after a press of Launch for a new sandbox: a missing Tensorlake API key opens Settings at the
  key field, a missing SSH key at **Create SSH key**, and a recipe with an invalid size, too small a disk or unavailable
  setup details at that recipe's **Edit**.
- In **Restart with…**, after you press Restart: a custom agent that no longer supports resumption opens at its
  "Supports session resumption" checkbox, and a deleted one at **Add custom agent**.
- For a host that reports a different identity than the one on record: **Open Host settings**, at the SSH destination.
  It is in the Hosts panel in the sidebar, with details shown, and on the card over an unreachable session. Sandboxes
  and containers don't get it (see below).
- On the banner that says What's new popups couldn't be turned off: Settings at that switch.

The launcher keeps what you entered while Settings is open, and when Settings closes it shows the new state without
being reopened. One message is an exception, described below.

## Things you should know

- **The Restart menu has one more entry, as you chose.** When **Restart with…** is greyed because the custom agent no
  longer supports resumption, "Open Settings → Custom agents" stands under it. It shows only then. If something else
  also stops the restart, the entry stays away, because turning resumption on would not help.
- **The message about resumption named the checkbox wrongly.** It said "Supports resumption". It now says "Supports
  session resumption", which is what the checkbox is called. That was also a finding in the review queue, and it is
  removed from there.
- **The launcher's button shows in the message after you press Launch**, not beside the greyed recipe, as you chose.
- **The message about unavailable recipe setup details goes away when Settings closes**, whether or not the recipe was
  fixed. Nothing checks it again until the next Launch, which repeats the message if it still holds. The message stays
  in one case: a quick launch that failed and shows only a "Session didn't start" notice. That notice tells you to open
  the launcher to see why, so the reason must still be there.
- **A checkout folder saved in Settings is now noticed too.** If the launcher shows its folder field and you set the
  folder in Settings instead, the field goes away when Settings closes. Launch then waits a moment, while Farhelm works
  out again where the checkout will go.
- **"Open Host settings" is greyed while the host is busy**, for example during a setup or an update. The plan didn't
  say. I made it follow the host menu's own **Settings**, which is greyed at those times.
- **A sandbox or container that reports a changed identity gets no button**, as the plan said, because Farhelm manages
  its address and you can't edit it.
- **Two buttons that existed already now land better.** "Open Settings → Tensorlake" above New sandbox's recipes and the
  one in Add host used to open the top of the page. They now land on the missing key.

## Open questions and possible follow-ups

- **Clicking the buttons on a Mac is not checked.** On a Mac a click doesn't move keyboard focus to the button, so
  closing the dialog has to return focus to wherever it was before. If that failed, you would have to click back into
  the session or the launcher before typing. The tests imitate a Mac's clicks on Linux and pass, but nobody has clicked
  each button and closed the dialog with Escape on a real Mac. The plan said to leave that out, because the work ran on
  Linux.
- **Registering a deleted custom agent again is still easy to get wrong.** The new button opens **Add custom agent**,
  but the old session can restart only if the new registration has the same ID and has "Supports session resumption"
  turned on. The form suggests an ID from the name you type and starts with resumption off, and nothing there says which
  ID the session needs. It worked that way before. I left it because the plan ruled out filling in the old ID. I
  recommend a small follow-up that at least names the needed ID in the message, since the button now leads people to
  this form.
- **The docs pages don't mention the buttons.** Nothing on them became wrong. The pages on stopping and restarting,
  custom agents and Tensorlake sandboxes could mention the shortcut at the next docs refresh. I left them because
  regular changes don't edit docs pages.
- **The message about a changed identity gives a sandbox or container advice it can't follow.** It suggests choosing
  Adopt, which the host's menu offers, or fixing the SSH destination in Host settings, which can't be edited there. It
  said so before. I left it because the plan kept that message's words. I recommend a small follow-up that names only
  Adopt there.
- **Messages worded by the helm or a host still have no button**, only those that the app words itself. The app would
  have to be told which setting such a message is about, and that changes what the helm and the app send each other. The
  plan left it out. I see no need for it now.
- **The Sign in button's hover help can cover the next host.** In the Hosts panel, the hover help of **Update** and of
  the new **Open Host settings** shows beside the sidebar, but that of **Sign in** shows over the rows. A reviewer
  noticed it. It was so before, and I left it because the plan doesn't touch signing in. It looks like a small fix.
- **A test of the screenshot tooling fails, and did before this plan.** One of the 47 tests in
  `scripts/test-gui-screenshot-batch.py` reports 93 problems in the list of screens that a development script
  photographs for review. The app isn't affected, but the test can't show a new mistake in that list until it is
  repaired. It fails the same way on the commit this plan started from. I added this plan's new screen to the list and
  left the other problems, since they come from other changes. I recommend a separate small cleanup.

There are no open questions.

## PRs

- [#6089](https://github.com/scode/farhelm/pull/6089/changes): the shared way to open Settings at a control, used first
  by the What's new banner.
- [#6093](https://github.com/scode/farhelm/pull/6093/changes): the launcher's buttons for sandboxes and recipes, and
  noticing the fix when Settings closes.
- [#6094](https://github.com/scode/farhelm/pull/6094/changes): the buttons for custom agents that can't restart, the
  Restart menu's entry and the corrected checkbox name.
- [#6095](https://github.com/scode/farhelm/pull/6095/changes): the buttons that open Host settings. The TODO entry is
  removed.

## Checks

Run on Linux, on all four PRs together unless a line says otherwise. The final runs passed. Where an earlier run had
failures, its line says so, and they are explained below.

- On the final version, the desktop app's tests of the Hosts panel with Host settings, of the session view, of **Restart
  with…**, and of the launcher's sandboxes and recipes: `cargo nextest run -p farhelm-gui --lib --locked`, limited to
  those, 802 passed (run `9a9f9ae8-0f75-45e8-80d6-b7b142f67c05`).
- The whole launcher, the Hosts panel and the session view, after every change to how the app behaves or looks except
  the two wording fixes, and before the correction of the one test that failed in it: 1,419 of 1,420 passed (run
  `d6b217b0-ec1a-426f-b071-e9936fa8f9d4`). The one failure is described below.
- Settings, the launcher, hosts, the session view, the session list, the What's new popup and the sandbox wording, on
  the version before that one, without the reviews' last two fixes (where a hover help shows and the height of a warning
  sign): 2,523 of 2,526 passed (run `a72b82d0-28f5-4c32-a0d0-948904cc9128`). Nothing in Settings, the session list,
  What's new or the sandbox wording changed after it.
- For the first PR, the What's new tests, 6 passed (run `e9b0575d-9ebe-4118-b9d1-52a6167ac402`), after a run of the
  Settings, What's new, hint, notice and main window tests in which 439 of 440 passed (run
  `fc08ac81-16e8-4ce0-8c70-a4af73ed75f0`).
- A render of every screen in the app's picture catalog, compared pixel for pixel with the published pictures,
  `python3 scripts/check-gui-goldens.py --update`, on the final version (run `be6b22f7-6ccd-46b8-ab56-c494c1700da4`) and
  on the first PR alone (run `d685760a-65ac-4340-9201-a4bab5288594`). Across the plan exactly the five expected screens
  changed, one of them new. I looked at each in light and dark, and published the new pictures.
- `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings` for each PR.
- `cargo fmt --check`, the test-sleep check, `scripts/spec-for check`, `scripts/check-agents-md.py`, the changelog
  format check and `scripts/todo-picker.py check`.

No test in these runs reported that it skipped itself.

Failed, all through mistakes in this plan's new tests, never in the app:

- The one failure in the first PR's run: the test answered the app's startup requests in the wrong order. Its rerun is
  the run of 6 tests above.
- A trial run of the second PR (run `1bae7027-381e-4f34-9e3b-ee22278d5497`, 4 of 1,196 failed): three tests clicked the
  gear in a window that doesn't draw one, and one expected a recipe that can't start to be chosen already.
- The three failures in the run of 2,526 tests: two tests looked up a line of text in a way that finds only buttons, and
  one recorded what the launcher held too early.
- The one failure in the run of 1,420 tests: the test wanted **Open Host settings** to send the helm nothing at all, but
  the dialog reads the checkout folder and the list of credentials when it opens. The test now allows reads and nothing
  else.

All of these are corrected and passed in a later run listed above.

Failed before this plan too: one of the 47 tests in `python3 -B scripts/test-gui-screenshot-batch.py` (see "Open
questions and possible follow-ups").

Reused: none.

Skipped:

- The rest of the desktop app's tests, because nothing they exercise changed. The hint, notice and main window tests ran
  on the first PR only, the one that changes a notice.
- The helm's, supervisor's, command line's and end-to-end tests, because the change is only in the desktop app and in
  text files.
- Anything on a Mac: see "Open questions and possible follow-ups".

## Review gate

- **Code review** (Opus, high effort, one per PR): no defect in how the app behaves. Its findings were about tests,
  comments and texts, and all were taken.
- **Review against the written rules**: reviewed, then verified via delta review, then corrected locally. Each PR was
  reviewed, then all four together. The review of all four found one mistake: in the Hosts panel, the hover help of
  **Open Host settings** covered the next host's row, where the rules want it beside the sidebar. I fixed it, and a
  second review of the changes since then found nothing wrong in the app's code. It found that one test couldn't see the
  difference. I corrected that without another review, and the corrected test passed in the final run of 802 tests.
  Nothing needs a decision from you.
- **A look at the changed screens** by a fresh reviewer: one finding. The warning sign in the launcher's message sat
  higher than the sentence beside it. It is level now.
- **Review of the user-facing wording** (Gemini 4 Neon, high effort): two fixes applied, both to texts the plan had
  written out. The hover help on the launcher's button now reads "Open Settings to fix this. Your draft stays here."
  instead of "Open this setting. …", because adding an agent or creating a key isn't a setting. The second line of the
  Restart menu's entry now reads "Turn on session resumption for this agent", with the checkbox's own name.

### Landing

#### What else landed

This was the only plan in its round. While it was being built and waiting to land, main gained one other change: a
session whose start failed now stays in the list when Farhelm can't confirm that its cleanup worked (#6090). It also
changed what the app says about any session whose launch failed, in the questions before Delete and Replace and in
Restart's help: "launch failed" instead of "never started". The two changes meet only in the Restart button's menu,
where #6090 reworded the help of the ordinary Restart entry and this plan adds an entry. They don't affect each other.

#### What the landing fixed

Neither fix changes Farhelm itself.

- The comment on one new test quoted the hover help of the Restart menu's new entry without the word "session". It now
  quotes the words that the app shows.
- An entry in the review feedback queue listed parts of the app whose spec files don't name another part that they use.
  Its effect is on reviews: whoever changes such a part isn't told to read all the rules that apply. This plan corrected
  one of them, custom agents, but left it listed. Earlier changes had corrected all the others except one, the Settings
  page for containers. The entry now lists only that one.

#### The landing's review

Two reviewers shared the written rules between them, checked the rebased plan and read its code and tests for bugs. They
found no bug in the app, and nothing in the rules that needs you. They worked by reading and ran no tests. I made the
two fixes above after their review, and they needed no second one because they change only a comment and that entry.

#### Leftovers

Three are from the landing's review, and I left them:

- **After you close Settings with the keyboard, Enter can press Launch.** This concerns only the message about
  unavailable setup details. If you open Settings from its button with the keyboard, the message and the button are gone
  when you close Settings, whether or not you changed anything. Keyboard focus then moves to the closest control, which
  can be **Launch**, so pressing Enter again would press it. Usually Farhelm then asks before it creates a billed
  sandbox, or repeats the message if the details are still unavailable. It creates one without asking only if you had
  turned that question off before you opened the launcher and the details have arrived meanwhile. The focus ring shows
  where you are, and holding Enter down never launches. I left it because focus moves this way in the whole app when a
  control goes away, so another place for it here would be a decision about how the launcher should behave. A reviewer
  found this by reading the code; nobody has tried it.
- **A folder that you typed in the launcher but didn't save is lost** if you then save a checkout folder in Settings
  instead. The launcher's field goes away when Settings closes, as the plan wants, and your text goes with it. Before
  this plan, the field stayed until you reopened the launcher. I left it because the folder saved in Settings is the one
  that Farhelm uses from then on.
- **On a Mac, Add host can still ask for a Tensorlake API key that you just saved.** If you click its button, save the
  key and close Settings, the message stays until you switch the host kind to SSH and back or reopen Add host. The
  launcher doesn't have this problem. I left it because it is older than this plan and already in the review feedback
  queue. It was found by reading the code; nobody has tried it on a Mac.

The executor's leftovers still stand:

- Nobody has clicked the new buttons on a real Mac and closed the dialog with Escape. The executor left it because the
  plan ran on Linux. The landing had no Mac either.
- Registering a deleted custom agent again is still easy to get wrong, because nothing says that it needs the same ID
  and session resumption turned on. The executor left it because the plan ruled out filling in the ID, and recommends a
  small follow-up that names the needed ID in the message.
- The message about a changed identity suggests either **Adopt** in the host's menu or correcting the SSH destination.
  For a sandbox or container, the destination can't be edited. The executor left it because the plan kept that message's
  words, and recommends naming only Adopt there.
- Messages worded by the helm or a host have no button. The plan left them out, and the executor sees no need for them
  now.
- The hover help of **Sign in** can cover the next host in the Hosts panel. It is older than this plan, which doesn't
  touch signing in.
- One test of the screenshot tooling still fails, as it did before this plan. The executor recommends a separate
  cleanup.
- The docs pages don't mention the new buttons. Code plans don't edit them, so they wait for the next docs refresh.

#### Checks

Checks run now, on Linux, on the rebased plan. The tests and `cargo clippy` ran on the test worker (Linux on arm64),
everything else on the development machine. The tests, `cargo clippy`, the pictures and `check-gui-lints.py` ran on
commit d6df82be, before the two fixes, which change no code that runs. The checks of formatting, rules and documents ran
again on the final commit d4094b70.

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5204 passed, and the 4 others
  are ignored by design (run c3bf38bb-9aaa-4289-b7dd-0289982f7559). The report's runs covered only the parts of the app
  that the plan touches.
- The tests of the desktop app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  6c01109d-38e4-4b99-a6b9-35612ce1ac8d).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all matched, the five that this plan adds or
  changes included (run a36707f7-b284-4022-ba15-69a6ef8e667c).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plan changes.
- `python3 -B scripts/test-gui-screenshot-batch.py` still fails in one of its 47 tests, with the same 93 problems as in
  the report. They are older than this plan.

Reused: the executor's review of the on-screen wording and its look at the changed screens, both of the plan before the
rebase (delivered as a65ca53f). They still apply because the rebase left the plan's code and words unchanged.

Skipped:

- A Mac. None was available. See Leftovers.
- The tests of the helm, the supervisor and the command line, and the end-to-end tests. The plan changes only the
  desktop app and text files.
- The desktop app's end-to-end smoke test, which doesn't press these buttons.
- The installer's tests. Nothing in it changed.
- On-demand CI. Landing does not require it.
