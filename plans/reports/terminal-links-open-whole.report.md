# Links and paths in the terminal open whole

## What this was about

Farhelm turns web addresses and file paths that a program prints into links: you click an address to open it and a path
to download the file. Reviews of the whole product had found eleven cases where that, or a click near it, went wrong. On
2026-12-24 you decided to fix all of them. For the user, this is what changed:

- **Chinese and Japanese text.** Such text puts no space after a full stop, comma or closing bracket, so the mark and
  the rest of the sentence became part of the link. The address opened a wrong page, and the path could not be clicked.
  A link now ends before these marks. Opening brackets and the wide `！ ？ ： ；` still get in the way; see the open
  questions.
- **Parentheses and Markdown bold.** A Wikipedia address was cut at its parenthesis and opened another page. An address
  in Markdown bold took one of the asterisks along, and a bold localhost address with a port could not be clicked at
  all. All of these now open what was printed.
- **Very long addresses**, such as a sign-in link that wraps over many rows. Past about 2,000 characters, a click could
  open the address cut short. It now opens whole from any of its rows. Above 8,192 characters or 129 rows it is no link
  at all, because opening a part of it is worse.
- **A colon after a path**, as in a compiler's `src/a.c:12:5: error`, kept the path from being a link. It no longer
  does.
- **Two long paths, one per line.** Farhelm could take them for one path broken over two lines, and neither could be
  downloaded. When the host has no readable file at the joined path, Farhelm now offers each line's own path.
- **A double-click on a link in a terminal** opened two browser tabs, or saved a file twice, when the program handled
  the mouse. It now counts once.
- **An Option-click that opens a link** also typed arrow keys into the program. It no longer does. On ordinary text, or
  on a path whose file can't be downloaded, it still moves the cursor.
- **The copy key right after a drag.** When a program handles the mouse itself, a drag selects nothing in Farhelm, and a
  hint explains that. The hint stayed away if you pressed the copy key at once, which is when you need it. It now
  appears.
- **The message at the top of a terminal or chat**, such as "Download failed". A click on it puts it away, but the same
  click also reached the text under it and could open a link nobody saw. It now only puts the message away.
- **A selection after the scrollback was cleared.** When new output scrolled the screen for the first time, the
  highlight jumped to other lines, and copying took text you had not selected. The selection now stays on its text.

## Things you should know

- **The last fix needs the new version on the host.** The host has to send one more message than before. A session on a
  host that still runs an older version behaves as it did. Nothing breaks either way.
- **Some links that worked are gone, on purpose.** A short address deep inside a very long stretch without any space,
  such as minified JSON, can no longer be clicked, because it can't be told from a part of a longer address. An address
  or file name that itself contains one of the Chinese or Japanese marks is cut there. While a message is up at the top,
  the text under it can't be clicked until the message is gone.
- **Two listed paths need one more question to the host.** Farhelm still asks about the joined path first, each time the
  pointer comes back, so the link shows up a little later there.
- **An address ends in a few more places than your decision named.** It now also ends where a Markdown link's text meets
  its target (`](`), before an opening parenthesis that is never closed, and at a quote or asterisk opened further back
  on the line when a semicolon, or a comma and another quote, follows. Without that, allowing parentheses and quotes
  inside an address would have broken more links that work today.
- **One rare kind of link got worse.** When a quote or asterisk was opened further back on the line and other text
  directly follows the closing one, as in `'See https://a.test/x'and`, the quote and that text now become part of the
  address, and it opens a wrong page. Before, it opened the right one. From the address alone the two can't be told
  apart, so I accepted this and the rules say so.
- **A double-click on the message at the top is swallowed whole.** Its first click already removes the message, so the
  second would have gone to the text under it again. That goes one step beyond the plan's wording. The notice about a
  failed tunnel is not changed; see the open questions.
- **A click also puts away "Downloading…" or "Copying…".** The transfer goes on, and its result is still shown. One
  exception to all of this: an explanation shown over an approval card still lets clicks through to the card.
- **A click on the message at the top no longer throws a dictation away** while you hold Right Option. A click on the
  terminal's text still does. A rules review found this by reading the code, and it was not tried. I left it, because
  the message is not part of the text and the rule names only that (R-6VHWT). The old behavior is a small change away if
  you want it.
- **The hint about selecting text also stays away once the program has ended or the connection has dropped**, even if
  the connection is back at once. Without this, the change to the copy key would have let the hint appear over a program
  that is gone, or say that nothing was copied when a copy had got lost with the connection.
- **Three findings had grown since you decided on them, and only the decided part is done.** Reviews on 2026-12-25 added
  a second problem to each. Their files stay in the review queue, cut down to the new problem, which is described below.
- **Nothing was tried on a Mac or by hand.** All checks are automated tests on Linux. The changes contain no code that
  is specific to one system, apart from Option on a Mac being Alt elsewhere.

## Open questions and possible follow-ups

Your decisions for this plan cover none of these. I left each one out for that reason, and none blocks this work. All
but the last are in the review queue, where you can decide on them.

- **Curly quotes and the ellipsis character** still become part of an address or path when they follow it directly. They
  are common in English text, and the fix is small, so I would do this one first
  (`cjk-punctuation-joins-printed-links.md`).
- **Two more cases in Chinese and Japanese text.** A path right after an opening bracket, as in `（src/main.rs）`, still
  can't be clicked (`full-width-opening-bracket-breaks-path-link.md`). A wide `！ ？ ： ；` still becomes part of the
  link before it (`full-width-marks-join-printed-links.md`). The plan left both out, because your decision named only
  stops, commas and closing brackets. They would go well with the quotes above.
- **A double-click on a link in a directly integrated agent's chat** still opens two browser tabs, and can save a file
  twice. The terminal's fix can be carried over, but a sentence this plan added to the rules says that the chat judges
  each click on its own, and it would have to change (`double-click-opens-link-twice.md`).
- **Several long paths that a program broke over two lines each** are still no links, although a single such path is one
  (`two-long-paths-joined-as-one.md`).
- **A second click on a file link that was just refused** because its preview was partly covered shows nothing in a
  terminal: the explanation goes away and doesn't come back. This was so before, and the plan left it out on purpose
  (`terminal-second-click-refused-file-silent.md`).
- **A double-click on Dismiss in the notice about a failed tunnel** can still reach the text underneath with its second
  click, and open a link there. This was so before. The plan left the notice out because it already keeps a single click
  from that text. The last rules review found the second click by reading the code, and I left it because it is outside
  the plan. Nothing tracks it, so it stays as it is unless you ask for it.

## The PRs, one line each

- [#6573](https://github.com/scode/farhelm/pull/6573/changes): Links end before Chinese and Japanese stops, commas and
  closing brackets.
- [#6574](https://github.com/scode/farhelm/pull/6574/changes): Addresses with parentheses or in Markdown bold open
  whole.
- [#6576](https://github.com/scode/farhelm/pull/6576/changes): Long wrapped addresses open whole, or not at all.
- [#6577](https://github.com/scode/farhelm/pull/6577/changes): A path that a colon follows is a link.
- [#6578](https://github.com/scode/farhelm/pull/6578/changes): Two long paths on two lines are offered one by one.
- [#6579](https://github.com/scode/farhelm/pull/6579/changes): A double-click counts once, an Option-click types
  nothing, and the hint appears after the copy key.
- [#6580](https://github.com/scode/farhelm/pull/6580/changes): A click on the message at the top only puts it away.
- [#6581](https://github.com/scode/farhelm/pull/6581/changes): A selection keeps its text after the scrollback was
  cleared.

## Checks run, reused and skipped

Run on a rented Linux machine, on the final code (only rule and archive texts changed after it):

- The whole test suite of the desktop app that runs by default, `cargo nextest run --locked -p farhelm-gui`: 5,873
  passed, and the 19 that are off by default, mostly benchmarks, did not run (run
  `d1474b14-cbea-43bf-ad83-131bc74ab84b`).
- The supervisor's tests of how screens are sent and how files are downloaded: 105 passed (run
  `03aa7e7e-bec1-472a-9007-fad04a66ddc9`).
- `cargo clippy` for the app and the supervisor was clean.

Run on the machine this plan ran on:

- The tests of the code that recognizes links (`cargo test --locked -p farhelm-grid-model`): 146 passed (run
  `74f2461e-d1d6-4838-b2af-341f954d7d71`).
- `scripts/check-gui-goldens.py`, the app's full screenshot comparison: no difference (run
  `173fc3e3-4421-4d54-a872-d173f97032ff`).
- Formatting, the rules checker, the changelog format and the check on waits in tests passed.

The case where a connection drops and is back at once was found by a review. I took its fix out once and saw the new
test fail. The other new tests were not all tried without their fix.

Earlier runs failed for three reasons, all settled before the final runs. The new code had faults: the explanation of a
refused click could get lost. Some of the new tests had mistakes. And 22 existing tests clicked text that the message at
the top now covers; I moved their text to lower rows and kept what they check.

Skipped:

- **Anything on a Mac, and a try by hand.** No code here is specific to macOS, and the plan asked for neither.
- **The rest of the test suite.** Nothing in the helm, the installer or the website changed. The supervisor changed in
  one place, the messages that carry the scrollback, and I ran the tests of that.

## The review gate's outcome

- **Code review:** each PR had one review by a fresh Opus agent at high effort. Everything it found was fixed, except
  two points about very long text that I accepted: short addresses deep inside it are no longer links (see above), and a
  worst case of 8,000 characters of repeated parentheses takes 28 ms. The most useful findings: a double-click on the
  message at the top still reached the text under it, and in some cases the second click on a refused link opened it.
  The fixes made after these reviews had no second code review; the rules reviews below read them.
- **Rules review, PR by PR:** all eight were reviewed. Most findings were wording. Two led to changes in behavior: the
  second click on a refused link, and the hint about selecting text after a dropped connection.
- **Rules review of the whole stack:** run in three parts before the PRs were pushed. It found that a rule about clicks
  after a dismissed message did not name the double-click on the message at the top as an exception (R-6V6DF). I added
  that. A shorter review of the result found my sentence too wide, because it also covered the notice about a failed
  tunnel. I corrected it with the reviewer's words, without another review. Afterwards only the PR links in the triage
  archive changed.
- **Review of the texts users read:** skipped, because no text in the app is new or changed. One existing explanation,
  that a link's destination has changed, can now show in one more case.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571).
- After it: `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help` (#6600 to #6605);
  `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623); `rules-terminal-and-agents`
  (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637); `rules-sessions-and-launching` (#6638 to #6647);
  `trash-counts-and-warnings` (#6671 to #6674 and #6681); `rules-reach-their-code` (#6691 to #6695).

Three of the other plans meet this one:

- `menus-and-help-stay-clear` places the preview of a link exactly inside the window, so a click near the edge is
  accepted. It also keeps the last tunnel error until the next link is really opened. Neither gets in the way of this
  plan.
- `rules-terminal-and-agents` corrects rules about the terminal in the same files. The texts agree.
- `tests-supervisor-stops` repairs tests in one of the same files.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps), and ten of the twelve plans
of the round before that one. `terminal-scrolls-and-draws` and `hosts-reconnect-with-reasons` had changed what a
terminal does when it is hidden and how the wheel scrolls. I joined one rule and one helper of the tests by hand (#6577
and #6580). While I checked the round, main also gained #6706 and #6709, which record reviews, TODO entries and opinions
of the product council, and #6708, which corrects the words of one refusal about configuration imports. The rest that
main gained is a change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found one real fault, which I fixed. Nothing needs a decision from you.

**The fault: an address on the same line as a very long text was no longer a link.** For example, a log line with
`https://api.test/x`, a space, and then 20 KB of minified JSON. The plan stops reading a line after about 8,000
characters, so that a click never opens part of a longer address. It then gave up on every address in the line, also one
with a space between it and the long text. Now only an address that runs into that limit without a space is left out
(#6576). The rule says so, and new tests cover both sides.

Three fresh reviewers then read all the corrections that the landing made after the first reviews. They found no wrong
or cut address. They did find two weak cases in the new tests and two comments with a wrong reason. I corrected those,
and checked with two deliberate mistakes in the code that the test fails when it should. The first mistake fails at one
of the corrected cases, the second already at an older one. No new words appear on screen because of the landing, so the
wording review was not repeated.

#### What changed in the report

- **"A short address deep inside a very long stretch without any space … can no longer be clicked"** is right now. As
  delivered, it also applied to an address next to such a stretch, as described above.
- **"One rare kind of link got worse."** Two examples from a reviewer, worked out from the code:
  `f('see https://a.test/x',arg)` now opens `https://a.test/x',arg`, and `/* https://a.test/x*/` takes the `*/` along.
  Both opened correctly before. The report accepts this, and the rules say so.
- **The same holds for long minified JSON.** A line such as `{"url":"https://a.test/x","data":"…"}` with more than 8,000
  characters and no space offered its link before and doesn't now. The quote marks show where the address ends, so
  Farhelm could tell. The plan and the rule count only spaces, and I kept that. If you miss such links, that would be a
  small follow-up.
- "On the final code": the checks named there are from before the landing's rebase.
- The PRs are no longer drafts. The results below are from after the rebase.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. You have since put one of them into TODO.md
with #6706: the second click on a refused file link. The note about dictation still holds too: with Right Option held, a
click on the message at the top no longer throws the recording away.

The landing's reviewers added one, described above: an address in long minified JSON without spaces is no longer a link,
although its quote marks show where it ends. I left it because the plan's rule counts only spaces, and changing that
goes beyond the plan. Nothing tracks it, so it stays as it is unless you ask for it.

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
