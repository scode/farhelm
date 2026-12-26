# Rule texts: terminal, uploads and agents

## What this was about

Farhelm's written rules say what the app must do, and agents build and review against them. Reviews had found thirty
places where a rule about terminals, uploads, Settings or agents was wrong, incomplete, or contradicted another rule.
Most were wrong only on paper. In the others the app does something a user can notice, listed below, which you chose to
accept rather than change. The danger was that somebody would "fix" the app to match a wrong rule, or report the same
accepted behavior again and again.

On 2026-12-24 you decided to correct all of them, and to accept a number of rare behaviors in writing. That is done, in
14 PRs that change only rule texts, the lists that decide which rules a review reads, comments, a note for the docs, and
project records. The app behaves exactly as before.

These behaviors are now written down as accepted:

- **Four rare differences from the xterm terminal**, which no supported agent is known to trigger. In three, a character
  goes blank: when a program writes over a half-erased wide character (Chinese, Japanese, Korean, emoji), when a wide
  character at the right edge is cut, for example because you make the window narrower under a full-screen program, and
  when a program inserts text in a line that ends in one. In the fourth, a program copies to several clipboards at once,
  and Farhelm uses only the first it names. If that is the middle-click selection, the copy is lost without a message.
- **Time spent disconnected can count as time a terminal worked well.** Farhelm forgets a terminal's failures after 15
  seconds without a new one, and a connection drop doesn't stop that clock. So the error with the Reconnect button can
  show later, or never while drops and failures alternate. Farhelm still waits before each retry.
- **Closing Settings while a recipe is being deleted drops that recipe's unsaved edits without asking**, because the
  user has just agreed to delete the whole recipe. It matters only if the deletion then fails: the recipe is still
  there, and the edits are gone.
- **A link that an agent asks to open can open twice**, when the answer to its first request got lost and it tries
  again. A page opened twice loses nothing.
- **On Linux, a localhost link printed by a remote session opens the user's own computer, without a warning**, until
  tunnels come to Linux. The user gets an error or some other program's page. You accepted it because the Linux app has
  no installer and is run from a build.
- **The warning about disguised links catches common disguises only**, and sometimes warns about an honest link. Reports
  of further cases aren't wanted, because the real address always shows on hover. The plan limited this to the warning:
  reports that the address on hover is wrong are still welcome.
- **A permission question from a directly integrated agent** can leave out a detail that the agent puts only in its
  private protocol fields. As you chose, only the rule says so, and not the question.

The other corrections bring a rule in line with the app or with another rule. Among them: earlier output can't be
scrolled to while a full-screen program runs, a cut-off attachment is reported by name, Enter retries a refused action
only once the refusal is on screen, and the size limits for stored credentials are written down again.

## Things you should know

Three texts differ from the wording you approved, because reviews showed that the approved words were not quite true or
not enough:

- **How long a wide character stays blank** (R-PT2FR). You approved saying that a character which disappears in one of
  these rare cases comes back when the program redraws. For ordinary letters that is so. But a wide character drawn over
  one that was half erased, or beside one that was cut at the right edge, stays blank until the program erases the spot
  first. The rule now says that. The accepted cases are the same.
- **Deleting a failed session in a sandbox or container** (R-1P2ZG). The old rule said that deleting a failed session
  there never includes consent to stop its agent. The app includes it for most of them. You approved saying that such a
  delete includes your consent to stop the agent, except for a directly integrated agent that failed and isn't shown as
  ended. Read alone, that says there is no consent at all in the exception. There is one, limited to the failed run on
  the screen, as another rule you confirmed says (R-9BG71). The sentence now says so. No consent became wider or
  narrower.
- **The warning about disguised links** (R-6KVKF). You approved a short summary and a small change to the detail. The
  detail now also repeats what the summary accepts, because whoever triages reports is told to ignore an acceptance that
  only a summary states.

Also:

- **Two approved texts name two exceptions instead of one** (R-2N7QS and R-EYM56). They say that the general notice is
  all the user learns about work that a lost connection cut off. The exception you approved is the attachment. The plan
  about keeping dictated speech landed first and had already added the recording, so both are there, as the plan
  foresaw.
- **One finding is only half settled and stays in the review queue.** A review on 2026-12-25 added a second problem to
  the finding about Linux localhost links; see the open questions. The file is cut down to that problem.
- **An agent that repeats "I'm blocked" can send you the same phone alert twice**, when the answer to its first report
  got lost and the first alert has already gone out. The app already does this, because every report sends an alert
  (R-0880Z), so I didn't treat it as something new for you to accept. Two texts said, or would have said, that a repeat
  has no such effect, and now they don't.
- **Later reviews of the Settings code read more rules**, because the lists that decide this lacked some security and
  sandbox rules. I added one more than the plan named: the rule on what closing Settings does to a recipe's unsaved
  edits (R-H6N07).

## Open questions and possible follow-ups

None of these blocks this work. This plan only corrects the thirty texts, so I left out whatever would change the app or
a rule you haven't decided on. Where the reason is another one, the item says so. Only the first is in the review queue;
nothing tracks the others unless the item says so.

- **What the Linux app says about a remote agent's localhost link.** When an agent on another computer asks to open its
  dev server's localhost address, the approval card says that the link points to your own machine. If you allow it, you
  get an error or some unrelated program on your computer. If you choose Always allow, later links do the same without a
  card. You accepted the unwarned click on such a link in the terminal, but not this card. I would correct the card's
  words. It is in the review queue (`trailing-linux-remote-loopback-link-unwarned.md`).
- **Importing a configuration while a recipe is being deleted.** The import question lists the unsaved Settings edits it
  would drop. If it is opened during the deletion, it leaves that recipe out. If the deletion then fails, the import
  drops the recipe's edits without having named them. A review found this by reading the code, and it was not tried. It
  was so before, and it stays unless you ask for a fix.
- **A slow recipe deletion also drops unsaved edits.** After 20 seconds Farhelm says that the deletion carries on, and
  closes the recipe's editor. If the deletion fails later, the recipe stays without the edits. Your reason for accepting
  the loss when Settings closes would fit here too, but you decided only that case, so I didn't write it into a rule. A
  review found this by reading the code, too.
- **Two more rule texts don't match the app.** One says that a terminal whose connection file is missing counts as
  ended, without the exception for a process that still runs (R-ESHTV). The other leaves out a case in which deleting a
  failed session is refused (R-JGQCF). The app does the safe thing in both. The reviews found them. I left them because
  they aren't among the thirty, nothing here depends on them, and the second is about consent.
- **A second way a permission question can lack a detail.** If a directly integrated agent sends the details in an
  update for an action whose start Farhelm never saw, Farhelm ignores the update, and the question shows only what the
  agent put in the question itself. A detailed rule already accepts this (R-2G0T3), but the product promise names only
  the private fields. I kept to the text you approved.
- **Two docs pages, "Work in a session" and the one on Antigravity,** say that the permission bar shows the full
  command, path or diff. That isn't quite true for the private fields. Regular plans don't edit docs pages, so I left a
  note for the next docs refresh.
- **Restart may resume the wrong conversation when one Grok runs inside another.** If the inner Grok reports to Farhelm
  first, Farhelm should switch back to the outer one's conversation. The tests cover this only for the old Grok. For
  Grok Build 2.x nobody has shown that it works, and the rule now says so. Your triage allowed that wording or a new
  test. The plan chose the wording, because a test would rest on a guess about how Grok Build starts its processes.
  Recording a real nested Grok Build would settle it.

## The PRs, one line each

- [#6606](https://github.com/scode/farhelm/pull/6606/changes): Four more accepted differences from xterm, and what a
  full-screen program does to earlier output.
- [#6607](https://github.com/scode/farhelm/pull/6607/changes): What a lost connection says about uploads and recordings,
  and when a terminal's faults are forgotten.
- [#6608](https://github.com/scode/farhelm/pull/6608/changes): What closing Settings does while a recipe is being
  deleted.
- [#6609](https://github.com/scode/farhelm/pull/6609/changes): Reviews of Settings changes are shown the security and
  sandbox rules.
- [#6610](https://github.com/scode/farhelm/pull/6610/changes): Where focus returns, hovering submenus, waiting
  announcements, and the present words of the Welcome link and of the version number's hover.
- [#6611](https://github.com/scode/farhelm/pull/6611/changes): What agents may retry when an answer is lost, template
  name limits, and what a host sends unasked.
- [#6612](https://github.com/scode/farhelm/pull/6612/changes): Unavailable models, switching back to an outer Grok,
  missing socket files, and reading saved screens.
- [#6613](https://github.com/scode/farhelm/pull/6613/changes): The terminal host's document gives the right read limit.
- [#6614](https://github.com/scode/farhelm/pull/6614/changes): Enter retries a refused action only once the refusal is
  on screen.
- [#6615](https://github.com/scode/farhelm/pull/6615/changes): The size limits for stored credentials.
- [#6616](https://github.com/scode/farhelm/pull/6616/changes): A permission question can leave out private details.
- [#6617](https://github.com/scode/farhelm/pull/6617/changes): Localhost links on Linux open without a warning.
- [#6618](https://github.com/scode/farhelm/pull/6618/changes): The warning about disguised links catches common
  disguises only.
- [#6619](https://github.com/scode/farhelm/pull/6619/changes): The consent for deleting a failed session in a sandbox or
  container.

## Checks run, reused and skipped

The first three ran on every PR in its final form.

- `python3 -B scripts/spec-for check` (the rules' own checker): no errors. From #6617 on it gives one more warning than
  before, because the approved text about Linux links points to an entry in `TODO.md`.
- `python3 scripts/check-agents-md.py`: no errors.
- `cargo fmt --all --check`: clean. Three PRs change Rust files, and only comments in them.
- A small program that feeds the rare wide-character cases to the terminal emulator Farhelm uses. It showed how long
  each blank lasts.
- No test suite ran, locally or in CI, because no compiled code changed. Nothing was reused from an earlier run.
- No review of user-facing texts, because no text in the app changed.

## The review gate's outcome

- **Code review:** a fresh Opus agent at high effort reviewed each PR. Everything it asked for was fixed. The most
  useful findings: the approved words about a half-erased character weren't true, and the finding about Linux links had
  gained an undecided half that must not be deleted. The fixes had no second code review; the rules reviews below read
  them.
- **Rules review, PR by PR:** all 14 were reviewed, and six needed changes, all of them to wording, records or the lists
  that decide which rules a review reads. The most useful findings were the consent sentence and the repeated alert,
  both described above. One fix changed which rules a later review reads, so it got a short review of its own, which was
  clean.
- **Rules review of the whole stack:** done in four parts. It found one gap: after two contradicting rules about waiting
  announcements became one, a planner of announcement work was no longer led to it. That is fixed, and a short review of
  the result found that my text about wide characters still promised too much. I confirmed that by running the terminal
  emulator and corrected it with the reviewer's words, without another review.
- **Nothing needed a decision from you.**

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help`
  (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623).
- After it: `rules-hosts-and-app` (#6624 to #6637); `rules-sessions-and-launching` (#6638 to #6647);
  `trash-counts-and-warnings` (#6671 to #6674 and #6681); `rules-reach-their-code` (#6691 to #6695).

Five of the other plans meet this one. In each case both changes are in, and the texts agree:

- `tests-direct-agent` closes one way in which a permission request could hide its command. This plan writes down
  another, which stays: details that an agent puts only in its private fields.

- `settings-pages-keep-edits` also changes the rule on closing Settings (R-NS0X3). It now names both exceptions: the
  recipe being deleted, and a page with a failed save that is shown first.
- `terminal-links-open-whole` changes rules about links and the terminal in the same files.
- `launcher-environments-explain` adds a rule: in a scrolling dialog, a key answers a question only when its whole
  button is in view. This plan's text on retrying a refused action with Enter agrees with it.
- `rules-reach-their-code` changes the same lists that decide which rules a review reads.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps). While I checked the round,
main also gained #6706 and #6709, which record reviews, TODO entries and opinions of the product council, and #6708,
which corrects the words of one refusal about configuration imports. The rest that main gained is a change for dictation
apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found two mistakes, which I corrected. Nothing needs a decision from you.

- **Deleting a failed session in a sandbox or container (#6619).** The report explains why this text differs from the
  one you approved. It said that the consent is "limited to the failed run on the screen, as another rule you confirmed
  says". That other rule (R-9BG71) allows a little more: such a Delete also ends leftovers of earlier runs, if Farhelm
  can verify that they are the session's. The text now says that the consent is limited as that rule says. No consent
  changed, only the description.
- **A missing entry in a list (#6611).** Whoever changes how an agent's requests reach you is now also shown the rules
  about notifications.

I also gave one file of rules about Settings its exception to the size limit in #6608 instead of in the round's last
plan. Otherwise the check of the rules would have failed on main while the plans in between landed. Three fresh
reviewers then read all the corrections that the landing made after the first reviews. They confirmed both corrections.
The exception to the size limit came after the first reviews too. It is a line that only the rule check reads, and that
check passes. No new words appear on screen because of the landing, so the wording review was not repeated.

#### What changed in the report

- On deleting a failed session, "There is one, limited to the failed run on the screen" should read: "There is one, and
  another rule you confirmed says how far it goes (R-9BG71)."
- "Three texts differ from the wording you approved" still holds. The rule on closing Settings is a fourth text that
  differs from the plan's, because it also names the other plan's exception.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. Two rule texts still don't match the app:
the one on when a terminal with a missing connection file counts as ended (R-ESHTV), and the one that leaves out a case
in which deleting a failed session is refused (R-JGQCF). The app does the safe thing in both. Nothing in this round
changed them, and nothing else tracks them. The landing's reviewers added none.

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
