# Approval cards that move, and screen readers

## What this was about

This concerns the desktop app's approval cards (the cards that ask you to allow something an agent wants to do) and
presses made with a screen reader. Three problems from the review queue could make a press reach a button you had not
chosen:

- On Linux, answering an approval card with the mouse while a question was open underneath moved the keyboard to a
  button in that question. It could land on Delete, so the next Enter deleted a machine.
- An approval card could jump just as you clicked, because a line appeared above the terminal or the window was resized.
  A click meant for Deny could then land on Allow.
- A screen reader can list controls that are behind a dialog or scrolled out of view. Pressing one pressed whatever was
  drawn at that spot, which could be a dialog's Delete.

On 2026-12-24 you decided all three with one answer: "Ignore stray input everywhere". For these you chose that clicking
a card button leaves the keyboard where it was, that a card's existing short pause restarts when the card moves, and
that a screen reader's press counts only if the chosen control is really on top, with the fix in Farhelm's copy of its
UI library.

The plan did what that asks. A press on an approval card, on its buttons or on its scrolling text, no longer moves the
keyboard, on any platform. When a card's answer buttons move or change size, they pause for 0.7 seconds, dimmed as in
today's pause. One exception, in a very short window, is under the open questions. A screen reader's press on a covered
or scrolled-away control does nothing.

## Things you should know

- **The Add host dialog pauses too.** When you open it from a card and that card moves behind it, the dialog's buttons
  dim for 0.7 seconds. The plan chose this because the two share one pause.
- **In a window too short to show a whole card, a pause can start although no button moved.** There the whole approval
  area scrolls, and Farhelm restarts the pause whenever the distance it can scroll changes, for example because the
  window got taller. The spec-compliance review found that, before this was added, such a resize could move the buttons
  with no pause, which the plan had not foreseen. The cost is at most a short wait. Your own scrolling still starts no
  pause.
- **A move of less than half a pixel does not count as a move.** Nobody can see one, and without this, rounding could
  start a pause while you scroll.
- **Two existing tests changed; the plan expected the first not to.** The first shrinks the window and clicks Deny at
  once, which the new rule pauses. It now waits out the pause first. The second had relied on a click moving the
  keyboard to a card, and now checks that the keyboard stays in the field you were typing in.
- **No real screen reader was used.** The tests send the app the same request a screen reader sends. They fail when the
  new check is switched off.
- **The screen reader fix is in Farhelm's copy of its UI library**, as you decided, as one more separate patch of about
  90 lines there plus its test. It has to be carried along when that library is updated.
- The plan asked for no special release note. Each PR has the usual draft changelog entry, to keep or drop at release
  time. Nothing is needed from you now.

## Open questions and possible follow-ups

- **In a very short window, Farhelm itself can scroll the approval area without a pause**, when the keyboard returns to
  a card's button that is out of view. The buttons then move under the mouse, so a click meant for Deny could still land
  on Allow. Left over because it comes from reading the code only, needs a window shorter than one card, and the plan
  settled that scrolling this area starts no pause.
- **A screen reader may still be able to move the keyboard to a control behind an open dialog.** It can ask for that
  without pressing anything, and the UI library does it without looking at the dialog, although the page behind a dialog
  should not get the keyboard (R-1Q5TH). Whether Farhelm then moves the keyboard back into the dialog is not checked.
  Left over because it was so before this plan, the decision was about presses, and it comes from reading the code only.
- **A review queue item about the voice shortcut in Settings needs a second look**
  (`trailing-settings-voice-rebind-arms-without-focus.md`). It says that on a Mac, when an approval card over Settings
  has the keyboard, Change shortcut starts listening for keys but misses some of them. The way it gives to get the
  keyboard onto the card is a click on the card's text, which no longer does that. Left over because the item belongs to
  triage and not to this plan.

## The PRs

- [#6184](https://github.com/scode/farhelm/pull/6184/changes): a press on an approval card leaves the keyboard where it
  was.
- [#6192](https://github.com/scode/farhelm/pull/6192/changes): a card's answers pause when they move or change size.
- [#6219](https://github.com/scode/farhelm/pull/6219/changes): a screen reader's press on a covered or scrolled-away
  control does nothing.

## Checks run, reused and skipped

Run on the finished stack, and passed:

- Every unit test of the desktop app: `cargo nextest run -p farhelm-gui --lib`, 5346 passed (recorder run
  `f55e4485-8157-49ae-9e6d-ffccbf2bf911`). 19 are left out by default, such as benchmarks and the screenshot scenes.
- The tests of Farhelm's patches to its UI library, in the form `.agents/validation.md` gives (recorder run
  `039bafa2-e530-4fc9-bbc5-dcb628cc3533`). The new patch file reproduces the changed library exactly.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and `cargo fmt`.
- `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  `releasing/check-changelog.py format`.

The protections in the first and third PR were also switched off once, to see their tests fail. On the second PR, the
two tests added for review findings were seen to fail before the fixes.

Skipped:

- Trying it by hand in the app, on Linux or a Mac, and with a real screen reader. The tests draw the real cards and
  dialogs and send real clicks and keys, but in a simulated window.
- The screenshot comparison. A card that is not paused looks as before, and the paused look already existed.
- Everything outside the desktop app. Nothing there changed.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) had four findings on the first PR, two on the
  second and two on the third. All are fixed. The most serious one was in the second PR: on some screen scales,
  scrolling a card area could have started a pause. The fixes were tested, but not sent through another code review,
  because each was small and did what the reviewer had asked for.
- The spec-compliance review found wrong or missing rule text and comments on the first PR, corrected without repeating
  the review. On the second it found the resize in a very short window described above, and one rule summary that said
  too much. Both are fixed, and a review of only that fix was clean. The third PR was clean. The review of the whole
  stack found one test missing from a rule's list of tests, also corrected without repeating it. No finding needed a
  decision from you.
- The review of on-screen wording was skipped, because no on-screen text changed.

### Landing

#### What else landed

This plan landed first in its round. After it came `deletes-finish-or-say-why` (#6208 to #6216), about deletes, stops
and failed starts that don't go to plan, and `folders-stay-with-their-machine` (#6222 to #6229), about folders and
templates in the session launcher. Neither changes how approval cards work. The first of them shares one piece of code
with this plan, the box that scrolls long text, and each changes a different part of it.

Main had also gained work since this plan was built. Three changes meet it, none with a problem:

- Allowing something in a chat with an agent now needs the answer to be fully inside the window, so Farhelm may scroll
  the main area sideways first (#6172). An approval card that is up at that moment moves with it, so its answers pause
  for 0.7 seconds. The same happens when you scroll that area sideways yourself in a narrow window. That is what the new
  rule asks for: it lets off only scrolling inside the approval area.
- The sidebar's menus now close when their items change (#6175 and #6176). On Linux, a press on a card used to take the
  keyboard out of an open menu, and now it doesn't.
- `/clear` runs only over a conversation that is on screen, and input from before a reconnect is refused (#6168 to
  #6170). Those checks look at the reconnect card, not at approval cards.

The rest doesn't affect this plan: clearer warnings before an import or an uninstall (#6146 and #6148), the logout
warning (#6138 and #6155), removed credentials (#6136, #6137, #6149, #6158 and #6159), other chat fixes (#6171 and
#6173), failed restarts (#6140, #6154 and #6163), deletes that spare what you use (#6164 to #6166), waiting launch
forms, bulk actions and links (#6177 to #6179), saved trust (#6147, #6156, #6157 and #6160), and restored backups (#6181
to #6183). What remains were records of decisions, plans and review findings (#6139, #6162, #6167, #6174, #6186, #6189,
#6191, #6193, #6195, #6230 and #6232).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug in the code beyond the short-window gap that the report names under its
open questions, and nothing that needs a decision from you.

On their advice I corrected two texts. No code changed.

- **The rule about the pause promised slightly too much.** It said that a card's answers pause whenever they move,
  except when you scroll the approval area yourself. The code leaves out all scrolling of that area, also the rare
  scroll that Farhelm makes itself, which is the short-window gap in the report. The plan's own conditions say that
  scrolling the area starts no pause. You had approved the sentence with the words "not by the user's own scrolling of
  the region". It now says "not by scrolling of the region", and the more detailed rule behind it says so too (R-6DGH0
  and R-4VRJV). The two reviewers did not agree here: one asked for the correction, the other found the approved
  sentence fine. If you want a pause for Farhelm's own scrolling as well, that is a change to the code and a small
  follow-up.
- **The draft changelog entry about clicks on a card said that only Linux was affected.** That is true of the card's
  buttons. A click on the card's command, message or a long folder name moved the keyboard on a Mac too, with the same
  risk of landing on Delete. The entry's background text now says so. The report's own description of the first problem
  has the same gap: it names only Linux.

#### What changed in the report

- The report's third follow-up, a second look at a review finding about the voice shortcut in Settings, is settled. That
  finding was dropped from the queue, by your decision, before this plan landed (#6162).
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's first two follow-ups still stand, with the reasons given in the report: the pause that Farhelm's own
scrolling of a very short approval area doesn't start, and the screen reader that may move the keyboard to a control
behind a dialog. Main had both before this plan.

From the landing's reviewers, one small thing that I left alone:

- **While a dialog is open, a click on a card's long text no longer lets you scroll that text with the keyboard.** The
  mouse wheel still scrolls it, and without a dialog Tab still reaches it. This is new with this plan. I left it because
  the plan chose it: the same click is what used to lead the keyboard to Delete.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 4f312688, on the newest
main. Merging gives the commits new ids.

The tests ran on commit 2c15e5de, which has all three plans on a slightly older main. After it, the landing corrected
the wording of one product rule and of the detailed rule behind it, one draft changelog entry and two comments, and main
gained only plans, review findings, triage decisions, TODO entries and a design note. No code that runs has changed
since, so the results still count.

On the test worker (Linux on arm64); nothing failed:

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`.
- The unit tests of the desktop app and of the terminal's data model,
  `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5455 passed, and the 19 others are ignored by
  design (run 494cfc4a-35c6-47a4-8029-3b6988501b4b).
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  36f260d6-b359-4ba7-8d20-8eff59467a29).
- The unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
  5424 passed, and the 15 others are ignored by design (run e3171453-81c4-4592-8034-a42fffd2432f).
- 406 end-to-end tests of attachments, new sessions, restarts, chat sessions, starting and stopping, terminals that
  outlive the supervisor, and duplicate hosts (run 77bc195c-8447-4b5e-8802-b4ba30db3bb3). One of them skipped the part
  that needs zsh.
- On 4f312688, the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`: 48 of
  49 steps of the first passed, and the step that pastes is always skipped on Linux (run
  2376423f-e98e-43cc-b3d6-a11116ad5ff2); the second, which starts, updates and ends the app, passed (run
  bd862f5c-93c8-4c40-b5ed-89ab8710d5eb).

On a rented cloud machine (Linux on x86_64); all passed:

- 150 end-to-end tests of containers, Podman, sessions that agents start, terminal tabs, uploads, new sessions, restarts
  and stops (run 3764b751-e9ad-4a29-ae7c-d79ed09f70e3).
- The tests of Farhelm's patches to its UI library, among them the new one for a screen reader's press,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the seven tests that
  `.agents/validation.md` names (run 80eb1af1-3148-4e01-ab22-235d37966834). A first try did not start, because I gave
  the recorder a wrong option.
- The test that stops real Podman containers,
  `cargo nextest run --locked -p farhelm --test e2e --run-ignored only -E 'test(/^scoped_podman_real::/)'` (run
  b735d9c5-5e3e-48fd-a448-1030b4f47259, on 4f312688).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on 2c15e5de; nothing differs (run
  9a25fa81-3854-4d0f-bbd2-d94fcd3103fa).
- These passed on 4f312688: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/todo-picker.py check`. `python -B scripts/check-test-sleeps.py`, with the isolated interpreter,
  passed after the last change to a test file. `python3 -B scripts/check-gui-lints.py` and
  `python3 -B scripts/test-gui-agent.py` passed on 2c15e5de.
- `dprint check` (Markdown formatting) passed on the Markdown files that the plans change, except three that fail on
  main too: the archive of triage decisions and the two lists of the repository's checks.

Skipped:

- A real screen reader. The tests send the app the request that one sends.
- Trying the changed cards, notices and launcher by hand in the running app. The tests draw the real ones, in a
  simulated window.
- A real sandbox from a paid provider that is still being set up when its session is deleted, because it costs money.
  The tests use a stand-in.
- Two real machines behind one host entry. The tests simulate the change.
- The three tests that install or uninstall a real Farhelm. They skipped themselves and count as passed, because the
  built program wasn't where they look for it. The plans don't change installing or uninstalling.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available. That matters most for the end of a failed start in
  `deletes-finish-or-say-why`, which is mainly about Macs. Most of its tests turn off systemd, as on a Mac.
- On-demand CI. Landing does not require it.
