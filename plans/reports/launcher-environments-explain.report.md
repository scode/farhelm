### What this was about

This plan settles thirteen findings from reviews, nearly all about the session launcher: messages that were lost or
named the wrong button, presses that acted on something you had not seen, and one computer shown under two names. In
triage you decided to fix twelve of them, mostly under general answers such as "fix them all" for messages that say
something untrue. The thirteenth, the held Escape, was recorded without asking you, because a written rule already said
that Escape closes one thing per press. What a user met before:

- You answered "Start, and don't ask again on this host" to a YOLO question and edited the launch while that was being
  saved. If saving failed, the launcher said nothing. Only the host's row in Hosts showed the error, so you would easily
  think that the host no longer asks.
- Enter or Space could answer a question whose button was half scrolled out of view.
- Holding Escape a moment too long to close a list in the launcher closed the launcher too, with everything typed in it.
- Restart with or Replace with could wake a sandbox, which starts its charges, although the launcher still showed the
  host as connected.
- A container recipe that the chosen host doesn't offer said "Checking build status…" for good.
- The computer Farhelm runs on was "Local (this machine)" in some places and "this machine" in others.

### Things you should know

- **A failed save is reported in the launcher.** If your edit has taken the YOLO question away and the save then fails,
  the launcher says so beside its main button, with the reason, in the same words the question uses. With the question
  still open, the question says it, as before.
- **A question in a scrolling dialog answers a key only when its whole button is in view and has been on screen.**
  Otherwise the first press only scrolls it into view. Cancel still answers while any part of it is visible, and
  questions on a session's row in the sidebar are unchanged, as you decided. The button's one-pixel border may still be
  cut off; its words may not.
- **A held Escape closes one list.** A new press of Escape still closes the launcher at once. The same now holds for
  anything that opens without taking the keyboard, such as a link's address shown on hover. The slash command menu of a
  directly integrated agent counts as a menu, so there a quick second Escape is ignored as well.
- **In Restart with and Replace with, a press no longer wakes a host you saw as connected.** This covers a click, a
  click held down while the host falls asleep, and Enter. The launcher then shows "(Suspended)" or "(Stopped)", now in
  Restart with too, and the next press wakes the host. In these two actions a long host name now wraps in the Host
  field, so that this word is never cut off. New and Clone are unchanged in both respects; see the open questions.
- **The note about a container recipe tells the states apart:** still being checked, not available on this host, or
  status couldn't be loaded, with the reason and in the launcher's warning color. With no recipe chosen it says at most
  why the host can't be used.
- **Restart with marks an edited wrapper prefix and edited custom permission flags as "● Changed".** A field that still
  holds what it opened with is never marked. So a stored wrapper that is over today's limits is not marked until you
  edit it, and choosing Custom marks the permission, not the still empty flags field.
- **"Local (this machine)", or your alias, now shows in five more places:** Restart with, the "Restarting on" and
  "Replacing on" lines, Rename, the card of an unavailable session, and the quick switcher, where typing "local" (or the
  alias, if you set one) finds its sessions. A remote host that is really called "this machine" keeps that name.
- **Five smaller fixes in the launcher:**
  - canceling the question about creating a sandbox leaves no invisible Tab stop;
  - Reset choices and Save as template can't throw away a launch at the moment an answer about YOLO or hook setup starts
    being saved;
  - messages that ask for another press use the button's real name (Launch, Replace, Restart or "Stop and restart"; the
    last one is quoted, because "Press Stop and restart again" reads as two steps);
  - no build animation runs behind a hidden launcher;
  - a long progress message ends in an ellipsis.
- **The closed Recipe field's hover help shows the whole label and, for a new sandbox, its size.** The template editor's
  field shows the whole label too; it has no size to show.
- **Where the work departs from the plan or adds to it:**
  - While a recipe is being built, the note says so even if an earlier build failed. The plan had the earlier failure
    win. Work that landed after the plan was written (#6238) shows running work first, and a test requires it, so the
    rule (R-2D97P) says that.
  - The rule about a quick second Escape (R-B6QNX) has three words more than the text in the plan: a fresh Escape can
    still close another layer that is open, but only one "that takes focus". Without them the sentence would be untrue
    for a direct agent's slash menu.
  - Undo on the launcher's permission warning had the same fault as Reset choices, so it got the same fix.
  - The click held down while the host falls asleep, in Restart with and Replace with. The plan covered a click on the
    outdated button and Enter; the code review found this third way.
  - The empty flags field described above. The plan would have marked it as soon as Custom was chosen.
  - The wrapping Host field. The plan asked that the screen say the host sleeps, and a sandbox's generated name alone
    could fill the field and push that word out of sight.
- **The held Escape change is right at its size limit.** Triage set the limit: over about 100 lines of code, tests and
  rule text, the work had to stop and come back to you. The change had grown to 124 added lines. Before delivering I
  made it smaller without changing what it does. Counted by added lines it is now at 100, with 25 removed, not counting
  the changelog and the triage records.

### Open questions and possible follow-ups

- **In New and Clone, a press can still wake a sandbox the launcher showed as connected, which starts its charges.** It
  takes a sandbox that falls asleep while the mouse button is down, or, if the folder isn't the one the launcher filled
  in by itself, just before the press. This comes from reading the code; I did not try it. I left it because the finding
  and the plan are about Restart with and Replace with, which also end a running session. It needs a task of its own.
- **In New and Clone, a long host name can still hide "(Suspended)".** Their Host field is a menu button of one line and
  cuts what doesn't fit; hovering shows all of it, and a screen reader reads all of it. I left it because the plan is
  about Restart with and Replace with, and a menu button that grows needs a layout choice of its own. It needs a task of
  its own.
- **The container recipe note can still say "Ready on" a host for a recipe that can no longer run there.** This happens
  when the recipe was built on that host and its base was then changed to one that only works for Tensorlake sandboxes.
  Launch refuses with the right reason, so only the note is wrong. It should be rare. It was so before, and the plan
  keeps the note as it was for a recipe the host has built. It needs a task of its own.
- **Approval cards and the Trash dialog still say "this machine".** The finding behind this plan didn't cover them, so
  the plan left them out. Both are already in the review feedback queue, recorded at your request while this was
  planned, and wait for triage. Nothing is needed from you here.

### The PRs

- [#6591](https://github.com/scode/farhelm/pull/6591/changes): say in the launcher that the YOLO setting wasn't saved.
- [#6592](https://github.com/scode/farhelm/pull/6592/changes): the five smaller launcher fixes, and Undo on the
  permission warning.
- [#6593](https://github.com/scode/farhelm/pull/6593/changes): a question in a scrolling dialog takes a key only when
  the whole button shows.
- [#6594](https://github.com/scode/farhelm/pull/6594/changes): a held Escape closes one list.
- [#6595](https://github.com/scode/farhelm/pull/6595/changes): in Restart with and Replace with, no press wakes a host
  you saw as connected, and the Host field shows the host's state and wraps.
- [#6596](https://github.com/scode/farhelm/pull/6596/changes): the closed Recipe field's hover help shows the whole
  label and size.
- [#6597](https://github.com/scode/farhelm/pull/6597/changes): the container recipe note tells its states apart.
- [#6598](https://github.com/scode/farhelm/pull/6598/changes): "● Changed" on an edited wrapper prefix and edited custom
  flags.
- [#6599](https://github.com/scode/farhelm/pull/6599/changes): one name for the computer Farhelm runs on, in five more
  places.

### Checks

The stack was finished by one agent and stopped for the review of its wording. A second agent, which wrote this version
of the report, moved it onto a newer `main`, applied that review and made the held Escape change smaller.

Run now, on Linux, on the stack as delivered:

- `cargo nextest run --locked -p farhelm-gui --lib` (the app's whole library suite): 5910 passed, 19 skipped because
  they are marked to run only on request. Run `d8d1da72-8457-49d0-a688-4208b4a6d684`.
- `python3 scripts/check-gui-goldens.py` (every reference picture drawn again and compared): all match. Run
  `86f1ca11-5ae0-4c9c-a2b9-077962657ae1`. Only the smaller held Escape change came after it, and that draws nothing.
- 8 deliberate mistakes in what changed since the first agent's work (the name on the unavailable card, the two wording
  changes, and the smaller held Escape change): each made a test fail. None is in a commit.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` on the finished stack, and with `--tests` on each
  lower PR by itself: clean.
- `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py` and
  `cargo fmt --check -p farhelm-gui`: no errors.

Reused, from the first agent's work on the older `main`:

- 53 deliberate mistakes, put into the code one at a time to see whether the tests notice: each made a test fail. One
  needed two overlapping checks removed together, because either alone still stops the press. None is in a commit. I did
  not repeat them. The code they test is the same, apart from the unavailable card, the two messages and the held
  Escape, which the 8 mistakes above cover. The results are in the plan's working log
  (`plan/launcher-environments-explain`).
- The look at the changed pictures. Five scenes changed, each in light and dark. One shows the long host name wrapped,
  one the word "(Suspended)" in Restart with. In the other three only the thin line after the host got a little taller.
  They are published, and the comparison above shows that they still hold.

Skipped:

- macOS. The changes do nothing specific to a platform, and the pictures are kept for Linux only.
- The end-to-end, installer and other suites. Only the app's own code changed, and its library suite covers what these
  fixes touch.
- Real sandboxes and containers. The tests use a stand-in for the helm; nothing changed in how the helm wakes or creates
  a host.

### Review outcome

- **Code review, one independent reviewer per PR:** no blocking fault. The smaller findings were fixed in the PR they
  belong to. Two fixes that came later, from the review against the written rules, had no second code review: the
  wrapping Host field and the warning color of a failed status read. Both have tests, and the rule reviewers read them.
- **Review against the written rules:** the seven PRs that edit a rule file were reviewed one by one. Three came out
  clean. Four needed fixes, among them the two just named; the PRs whose behavior or rule references changed were then
  checked by a second review, which asked for one more reference. After that the whole stack was reviewed and came out
  clean. Later I corrected one comment, one rule heading, one test reference and a few pixels of padding in the Host
  field, and checked those myself. No rule change needs your approval beyond what the plan lists.
- **Review of the user-facing text:** the landing monitor ran it, on `gemini-4-neon` at `high` effort, because that
  service was signed out where the plan was built. It made two suggestions, and the monitor's answer said to take both.
  Both are in. When saving the YOLO setting fails after an edit, the message no longer starts with "Not launched." or
  "Restart error.", since it says itself that nothing was started. And a button name of several words is quoted, as
  described above. The tests that quote these messages were changed with them. No rule, changelog entry or reference
  picture quotes them.
- **The move to the newer `main`:** changes that landed meanwhile had rewritten the card of an unavailable session,
  which the PR about one name for this computer also changes. The card keeps its new words and takes the shared name. At
  first the result didn't compile, which a second look at the rebased stack found. That is fixed, and the checks above
  ran after it. Neither this nor the two wording changes got a new code or rule review: both sides had been reviewed,
  and the rules that apply are the same ones as before.
- **The smaller held Escape change:** a fresh independent reviewer compared it with the earlier version, against the
  code and the rules it touches, and found the same behavior and nothing to change.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581).
- After it: `session-pane-cards-offer-help` (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589);
  `tests-direct-agent` (#6620 to #6623); `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to
  #6637); `rules-sessions-and-launching` (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681);
  `rules-reach-their-code` (#6691 to #6695).

Three of the other plans meet this one:

- `launcher-lists-stay-steady` also changes the search of the quick switcher. I joined the two (#6599): a session is
  found by the name of its host as this plan shows it, and by its folder with or without `~`.
- `session-pane-cards-offer-help` can move the question about starting without approvals from a session's row to the top
  of the session or onto its card. There, this plan's stricter check applies: a key answers only when the whole button
  is in view.
- `rules-terminal-and-agents` refers to this plan's rule about questions that scroll.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps). One of them had changed a
sentence of the rules about the keyboard right next to one that this plan changes. I joined them (#6594). While I
checked the round, main also gained #6706 and #6709, which record reviews, TODO entries and opinions of the product
council, and #6708, which corrects the words of one refusal about configuration imports. The rest that main gained is a
change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and nothing that needs a decision from you.

I changed nothing in this plan apart from the two joined places and the bookkeeping. The landing made small fixes in
other plans of the round. None changes this plan. No new words appear on screen because of the landing, so the wording
review was not repeated.

#### What changed in the report

- "Questions on a session's row in the sidebar are unchanged" holds for the row. Since `session-pane-cards-offer-help`,
  such a question can also show in the open session, where the check is the stricter one.
- "The move to the newer `main`" is about an earlier move, by the executor.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's four follow-ups still stand, with the reasons given in the report. The first is the one that can cost
money: in New and Clone, a press can still wake a sandbox that fell asleep a moment earlier. The landing's reviewers
added none.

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
