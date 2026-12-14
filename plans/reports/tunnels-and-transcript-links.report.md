### What this was about

Nine review findings from the trailing code review, all about clicking links in a terminal or in a directly integrated
agent's transcript (the Antigravity ACP view), and about localhost tunnels. You triaged each one on 2026-12-12 and
approved the rule wording for the product-level changes on 2026-12-13. Each finding got its own PR, in one stack:

- **Transcript links behaved worse than terminal links** (#5520). In an agent's transcript, a refused click on a remote
  `localhost` address could reopen its preview at once, so the next click went through. The refusal's explanation could
  sit under an approval card. A finished or failed file download stayed hidden behind an earlier refusal. In a window
  too small for the preview, a click silently did nothing. A preview stayed on screen after the reply scrolled away
  under a still pointer. A very long single line was scanned for links on every streamed update. All of these now work
  as they do in a terminal: a refusal holds until the pointer moves to another link, the explanation is raised above
  approval cards (the terminal's code for this is now shared), the download status replaces the refusal, a preview that
  could only fit over its own link is held back so the click explains itself, the hover is checked again after every
  paint, and a line over 8,192 UTF-16 units gets no links at all, web addresses included.
- **Tunnel failures were lost on a session switch** (#5529). Switching to another session while a Cmd-click tunnel was
  opening dropped the session's tunnel state, so a failure that came back meanwhile was never shown. The state of each
  session's tunnels, including failures you have not dismissed, now lives for the whole UI session, keyed by the full
  session identity, and shows again when you come back.
- **The tunnel notice rule promised too much** (#5531, spec only). It said every tunnel open failure shows in the
  session's notice, but a Tunnel and open answered on an approval card reports its failure to the agent's
  `farhelm agent open-url` call instead. The rule now says so, in the wording you approved.
- **The link click rules left out the terminal's link setting** (#5537, spec only). Two product rules said plain clicks
  open directly and remote `localhost` links offer Cmd-click tunnels, without saying that a terminal set to pass clicks
  only to the program does neither. Both now say so in the wording you approved; two transcript rule summaries now name
  the refusal and cancellation cases their details already had.
- **Display-only overlays did not count as covering a link's preview** (#5555). The quick-launch sequence pill, the
  launch pill and a keyboard-focus tooltip could sit over a preview, and a click still went through, which the product
  rules already called a known gap. The layer manager now records where those surfaces were drawn in the last frame, and
  the cover check counts them, in terminals and transcripts. The known-gap notes are gone from the three rules that
  carried them, in the wording you approved, and the module rule describing the gap is retired.
- **A busy refusal vanished when a tunnel close finished** (#5561). A Cmd-click during Close all was refused as busy,
  and the refusal disappeared as soon as the close batch ended. It now stays until dismissed, after the batch's own
  close failures.
- **A renamed host kept its old name in tunnel text** (#5570). The tunnel hover, pill, list and notices kept the host
  name from the last tunnel read. They now read the host's current name from the host list Farhelm already keeps up to
  date, so a rename shows at once.
- **Two copies of the same address in a reply shared one preview** (#5573). Moving straight from one copy to another
  left the preview at the first copy, and an Escape that dismissed the first copy's preview also hid the second's, so
  its click was refused. Each copy now has its own preview and dismissal.
- **The tunnel consent warning closed before your choice was saved** (#5580). Allow closed the "Allow tunnels from
  remote sessions?" warning at once, and a failed save showed somewhere else (over the terminal or transcript, on the
  approval card, or under the Settings switch) with no way to retry from the warning. The warning now stays open with
  its answers frozen until the save is stored, shows a failure inside itself, and lets you press Allow again. It is the
  same warning for a Cmd-click, an approval card's Tunnel and open, and the Settings switch. The keyboard rule listing
  dialogs whose empty space keeps focus now includes it, in the wording you approved.

### Things you should know

- **The terminal's spec declares two host rules, not the whole hosts part.** Planning's review suggested that the
  terminal module declare the whole "hosts and connections" product part for #5570. The final review found that the
  terminal follows only two of its rules (show a host's current alias; never look a host up by its display name), so the
  terminal's manifest names those two (R-SD8RV, R-G048R). That keeps unrelated host changes from pulling the terminal
  into their reviews. This departs from a reviewer's suggestion at planning, not from anything you decided.
- **No release note of its own for the transcript fixes.** The ACP transcript has not shipped yet, so the two transcript
  PRs (#5520, #5573) add their user-facing sentences to that feature's pending changelog entry instead of separate
  entries, as the changelog rules ask for fixes to unreleased work. The tunnel fixes (#5529, #5555, #5561, #5570, #5580)
  apply to terminals too, so each has its own entry.
- **A covered link is refused with the existing "covered" explanation**, not new "not visible" words. Your triage
  decision said "the standard 'not visible' explanation". I read that as the standard refusal, and an approval card over
  a preview already refuses with the "covered" words, so every cover now reads the same. Changing the words would be a
  one-line change.
- **What counts as covering.** The sequence pill counts only its visible capsule and candidate list, not the clear space
  around it. The launch pill counts as a whole, since it has no clear space. Shadows and focus rings do not count.
- **Tunnel state can outlive its views while an action is in flight.** Because #5529 keeps a session's tunnel state
  alive while an open or close for it is running, an Allow given before you switched away can still open the tunnel when
  you come back to that session before the action ends. The open follows your own Cmd-click and Allow on that session,
  and a close batch already kept the state alive the same way before this plan. If the session is closed elsewhere
  meanwhile, its "Allow tunnels from remote sessions?" warning can stay up until the open finishes.
- **The consent warning's follow-up runs only if the warning was still up when the save answered.** If the warning
  closes early (its session or card goes away, or the connection to the helm resets), the save still finishes at the
  helm, but nothing opens. A refused save leaves the Settings switch off with no extra line under it; the reason is in
  the warning.
- **Approval-card tunnel failures reach only the agent's command.** That was already the behavior; #5531 makes the rule
  say so. If the agent's connection is already gone when the failure comes back, nobody sees it. That predates this
  plan.
- **Where main had moved since planning, approved wording was merged, not replaced.** Another plan had already edited
  three of the rules this plan changes. For the transcript links rule (#5520), the summary keeps main's newer wording
  and adds the planned clauses. For the rule that the helm opens links (#5537), the summary keeps main's clause about
  Mac loopback links, approved on 2026-12-12 in another plan, next to your approved text. The transcript tunnel rule
  (#5537) only gained the refusal clause, because main had already rewritten the rest. In each case both approvals
  stand.
- **A busy refusal can still be lost on the open side.** #5561 fixes the close side. When an open is refused, its own
  refusal still replaces any busy refusal said while it was in flight. Appending there would be wrong, because a
  consent-gated open is sent after its click, so the order would be backwards. Close all also still drops the batch's
  earlier close failures when it stops early. Both predate this plan.
- **A kept close failure for a host Farhelm no longer lists shows no host name** after a session switch, because the
  only name it could use was the one from the last tunnel read. That is narrow: the host must be gone from the host list
  while the failure is undismissed.
- **Moving from one copy of an address to another and back reopens the first copy's preview**, even if you had dismissed
  it, matching how a terminal treats a dismissal (it lasts while the pointer stays on that link).
- **One screenshot golden changed its scene, not its pixels.** The session toolbar golden's tunnel pill now shows the
  host's registered name, which would have lost the long-name ellipsis the scene exists to show. The scene's host is now
  registered under a long name, and the golden passes with no pixel change.

### Open questions and possible follow-ups

- The ACP changelog paragraph says a line over "8,192 characters" gets no links. The limit is counted in UTF-16 units,
  which differ from characters for emoji and other characters outside the basic range. The curator may want to keep it
  as an approximation or word it precisely.
- Small spec tidy-ups the final review recorded, none of which changes behavior: the session pane declares the whole
  tunnels part though it only carries the failure notice (it could name that one rule, R-14Z7Z); a settings test cites
  the rule that a dialog cannot be dismissed while its save is in flight (R-YC8V2), which the settings module does not
  route; the link preview rule's detail (R-B0G0D) still says "terminal link" although transcripts now share it; and the
  launch pill's "no clear space around it" assumption is written down only in the layer code.
- The tunnel consent rule that says the warning stays open until your Allow is stored, and that nothing opens if the
  warning or its source went away first (R-CJBKS), lives with the approval cards, but its mechanics are now in the
  terminal's tunnel code, so a change there alone would not bring the rule into a review. Moving its warning half to the
  terminal module's internals would fix that routing.
- The open-side busy refusal and Close all's early stop (see "Things you should know").
- The docs page on working in a session does not say that passing clicks only to the program turns off the tunnel offer.
  The website manifest does not map the session list page to the tunnels part.
- The product rule that a click on a `localhost` link is refused until Farhelm knows where the session runs, and in a
  remote session needs the host-and-port hover on screen (R-47Y29), does not mention the terminal link setting either.
  With a terminal set to pass clicks only to the program, Farhelm does not open web links itself (the program gets the
  click), so the rule describes clicks Farhelm never handles there. I recommend qualifying it the way #5537 qualified
  its neighbors; changing it needs your word.
- Possible tests: a mutation check for #5529's tests; a file link covered by a display-only surface; a helm test pinning
  that approval-card tunnel failures go to the command; listing the new pill, rename and busy-refusal tests under the
  product rules they enforce.

### The PRs

- #5520 `fix: make direct-agent transcript links behave like terminal links`
- #5529 `fix: keep tunnel failures across a session switch`
- #5531 `docs: scope the tunnel failure notice to desktop-started opens`
- #5537 `docs: qualify link and tunnel click rules by the terminal setting`
- #5555 `fix: refuse link clicks under the sequence pill, launch pill or tooltip`
- #5561 `fix: keep a busy tunnel refusal when a close finishes`
- #5570 `fix: show a renamed host's new name in its tunnel hover and notices`
- #5573 `fix: give each copy of a transcript link its own hover display`
- #5580 `fix: keep the tunnel warning open until its consent save is stored`

### Checks

Test runs went through `scripts/record-test-run.py` and are identified by run id. Each PR was checked when it was built,
on top of the PRs below it, and the whole stack was checked again at its tip.

- **Whole stack, at the tip:** `cargo nextest run -p farhelm-gui -p farhelm-grid-model --lib`, run d21f7f3c: 4121
  passed. Its 4 skips are tests marked ignored by design (golden listing and harness-mark export helpers), not runtime
  skips. The tip changed after this run only in spec text, the terminal manifest and two code comments.
- **Per PR, targeted `cargo nextest run -p farhelm-gui --lib` selections** over the changed areas, plus a mutation check
  for each code PR except #5529 (the fix disabled, the new tests confirmed to fail):
  - #5520: runs b7966d71 (435 passed), 1149eacd (5 passed) and ec037d8e (651 passed); `-p farhelm-grid-model` run
    bd48d3d5 (25 passed); mutation runs 910f1b1c, f518dc25 and a53dbdc3.
  - #5529: runs 7c35a4b9 (59 passed), a08deb33 (1085 passed) and 22ce6c56 (1087 passed). No mutation check was run for
    it (none is recorded), so these tests were not shown to fail without the fix.
  - #5555: runs 57e097e5 (910 passed), d935a8f3 (6 passed), c08a17e2 (4 passed) and 8634cc8d (697 passed); mutation run
    2facd5ec.
  - #5561: runs 15afea2d (2 passed), b6442995 (98 passed) and 622d361d (2 passed); mutation run beab0d64.
  - #5570: runs 806f509f (2 passed), f1168064 (141 passed), ab256b50 (650 passed), afa851f8 (2 passed), 38c7b8d2 (141
    passed) and 109c53f2 (3 passed); mutation run 008fed25.
  - #5573: runs 5548b6e5 (2 passed), 54f04f97 (48 passed), bdfcb0ce (334 passed), ccde224d (2 passed) and 9ffc505d (48
    passed); mutation run 97120ab8.
  - #5580: runs e52c87e1 (84 passed), 021d0fe8 (216 passed), 55873d8f (99 passed) and 505cd0f8 (307 passed); mutation
    run 35351655.
- **Desktop screenshot goldens** (`scripts/check-gui-goldens.py --scene ...`): the sequence-pill and tooltip scenes for
  #5555 (runs 66e9163c and 5912ec73), the session toolbar for #5570 (run 4b63b67b) and the tunnel consent question over
  a terminal for #5580 (run 33214e60). All passed with no differences.
- **On every PR:** `cargo fmt --all -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings` (plus
  `-p farhelm-grid-model` for #5520), `scripts/check-test-sleeps.py` (no unexplained test delays),
  `releasing/check-changelog.py format`, `dprint` on the changed Markdown, and `scripts/spec-for check` (0 errors; its
  234 warnings are the same before and after this stack).
- **Failed runs kept as evidence, all fixed in this session before the PR was pushed** (wrong test premises or fixtures
  while the tests were being written, and one compile error from call sites not yet updated): 539f83f2, a086b16b,
  f78721a2, e5cd50bf (#5520); 0fae0d7e, 45dbec83, dcb3bdae (#5555); 208c458a (#5561); 466f1b93 (#5573); e6c6bd52,
  4aca61b5 (#5580). Run 97367990 is the expected golden difference before the #5570 scene change.

Reused: nothing from outside this session. The stack is not rebased onto current main; the landing monitor's careful
rebase handles that.

Skipped: the full workspace test battery and the end-to-end suites. Every change is in the desktop app's crate and the
link recognizer, which the tip run covers whole; nothing touches the helm, the supervisor, the wire protocol or stored
data. The two spec-only PRs (#5531, #5537) ran no tests.

### Review gate

Code review: each PR had its own fresh Opus 5.5 review at high effort, as you chose at planning. None found a blocking
problem. Their findings were fixed before the PR was pushed, among them:

- a refusal hold in the transcript could outlive its hover, and the raised refusal used the window's font instead of the
  transcript's (#5520);
- the sequence pill's recorded cover included its clear padding, so a click near the pill was refused (#5555);
- tests that redrew on purpose could not show that a host rename alone redraws the tunnel text (#5570);
- a fix to the unreleased transcript belonged in its pending changelog entry (#5573, which led to the same change for
  #5520);
- one failure path of the consent save never answered the warning, which would have left it frozen (#5580).

Declined: wording nits in text you approved word for word.

Spec-compliance review: each PR that changed a spec file had its own fresh review before its first push, and the whole
stack had one before delivery.

- #5531, #5537 and #5573: reviewed clean at this revision.
- #5529, #5570 and #5580: reviewed, then verified via delta review (a fresh reviewer checked the fixes).
- #5520 and #5555 (the latter in two parts, because its rules did not fit one reviewer): reviewed, then corrected
  locally (wording and citation fixes checked against the rules they cite).
- #5561 changed no spec file when first built, so it was screened against the plan's spec list instead; the spec fixes
  it gained at the end are covered by the whole-stack review below.
- Whole stack: reviewed in two parts, which found three things to fix: a rule's detail about which tunnel failures the
  notice keeps was out of date after #5561, the terminal's manifest (see "Things you should know"), and two code
  comments in #5561 that restated the tunnel notice rule loosely instead of citing it. After the fixes, a fresh delta
  review came back clean, and one out-of-date file-size figure in the terminal's spec allowance was then corrected
  locally. Disposition: reviewed, then verified via delta review.

The final review also recorded items that need nothing now; they are under "Open questions and possible follow-ups".

### Landing

#### What else landed, and how it met this plan

This stack was built on an older main. Since then main gained several plans and some smaller changes. Several touched
the same parts of the desktop app as this plan:

- settings-dialogs-and-focus: a Settings close that a refused save stops now scrolls to the refused switch, and focus
  returns where it was after the bulk and Templates questions.
- terminal-tabs-menus-and-streams: a copy failure stays on a terminal's file status line, and a stream that keeps
  sending undecodable messages is stopped.
- direct-agent-startup-and-replay and direct-agent-runtime-stability: mostly the supervisor, plus some changes to the
  Antigravity (ACP) transcript view.
- launcher-and-template-fixes and experimental-agent-labels: the launcher.

This was the round's only plan.

The rebase conflicted in the shared triage and review-queue records, where both sides were kept, and in one place in the
code. Main's Settings change had edited the callback the tunnel consent warning used to report a refused save back to
the Settings switch, so that a close stopped by it would scroll to the switch. This plan removes that callback, because
the warning now keeps a refused save inside itself and stays up until the save is stored. The plan's version stands.
Turning tunnels off still reports a refusal under the switch, and a close stopped by that still scrolls to it.

The cross-plan review, the monitor's own and an independent one, found no interaction without a textual conflict. It
checked these:

- Closing Settings while the consent warning is up or its save is out still waits for the save, and nothing closes
  Settings over the frozen warning.
- Main's focus-return change does not touch the consent warning, which this plan adds to the dialogs whose empty space
  keeps focus.
- Main's file status line rules agree with this plan's transcript refusal, which clears the line and gives way to a
  newer download status.
- Main's transcript changes reorder and fold rows. This plan's recheck of the link hover after every paint handles that.
- Main's tab closing and stream stopping leave this plan's per-session tunnel state alone.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in two shards and came back clean in both, with nothing to fix.
Every rule wording you approved on 2026-12-13 landed as approved. The reviews recorded points that need nothing now:

- Optional wording trims in two module rules.
- A close run that stops early still loses the failures it collected before stopping. This predates the plan, and the
  report already mentions it.
- A test that cites a prompt rule the settings module does not route. The report already mentions this.
- A suggestion to list the new desktop rename tests under the host alias rule, which today cites only helm tests.

The landing made one fix, after the review. Four Markdown files that the ninth PR edited were wrapped a little short of
the line width: one module rule, one product rule and two parity notes. The landing rewrapped them in that PR. No word
changed and nothing new was routed, so it closed locally without another review.

So: reviewed clean at this revision, then corrected locally (formatting only).

Nothing in the executor's report is made untrue by the landing.

#### Checks

Checks run now, on the rebased stack:

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets` clean apart from one warning already on main;
  every test target of the desktop app and the link recognizer through `python3 scripts/record-test-run.py`
  (`cargo nextest run -p farhelm-gui -p farhelm-grid-model`, 0e5cade4: 4287 passed; its 4 skips are tests marked ignored
  by design, the golden and harness-mark helpers).
- Locally: the full desktop screenshot golden comparison through the recorder (`scripts/check-gui-goldens.py`, 913fbe56:
  every picture matches), since the plan and main both changed drawing code; `python3 -B scripts/spec-for check` (0
  errors, the same warnings as main); `cargo fmt --check`; `python3 releasing/check-changelog.py format`;
  `python -B scripts/check-test-sleeps.py` (0 unexplained); `python3 scripts/check-agents-md.py`. `dprint check` on the
  changed Markdown files first found four files under-wrapped by the ninth PR; after the landing rewrapped them it
  passes, and `spec-for check` was run again at the final head.

Reused: all the runs above were on the head before the rewrap, which changed only line breaks in four Markdown files, so
they still cover the final head.

Skipped: the helm, supervisor, protocol and end-to-end suites and the full test battery, because the plan changes only
the desktop app and the link recognizer, which the runs above cover whole, and main's own changes since the plan's base
were checked when they landed.
