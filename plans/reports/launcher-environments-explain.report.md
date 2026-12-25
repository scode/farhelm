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
