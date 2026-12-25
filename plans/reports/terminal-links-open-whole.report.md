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
