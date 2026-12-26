### What this was about

Farhelm's written rules for hosts, sandboxes, the Mac app and dictation said things the app doesn't do, or contradicted
each other, in 21 places that you triaged. Anyone following such a rule could have "corrected" working behavior, or
built on a promise the app doesn't keep.

On 2026-12-24 you decided that a wrong rule is corrected to what the app does. For six of the findings you also accepted
the behavior itself, to be written down with its reason. This plan did that. Nothing in the app changes: no behavior,
saved data, message or text.

### Things you should know

**What the rules now accept, as you decided**

- If a host's supervisor restarts while a network drive that holds checkouts isn't responding, the whole host may stay
  unreachable until the drive responds, including sessions that don't use the drive. On the computer the app runs on,
  Farhelm itself may not open until then. The reason: both have to happen at the same time, and the host recovers once
  the drive responds.
- Update of a host where nothing answers acts on whatever machine the host's address reaches. If the host's entry has no
  recorded identity, that machine also gets the credentials, tunnels and permissions you chose for the host.
- On a Mac, uninstall normally refuses while Farhelm is open, before it stops anything. If the open app uses a data
  folder other than the default one or the one your shell selects, or is only just starting, uninstall may notice it
  only after it stopped the supervisor. It then removes nothing and says so. No session ends, and opening Farhelm starts
  the supervisor again.
- With Tailscale on for a host, `Match host` blocks in the SSH settings that name the host don't apply. `Host` and
  `Match originalhost` blocks do.
- A window closed maximized reopens maximized, even on a display its old size doesn't fit.
- A microphone that delivers no first audio within five seconds after macOS started the recording counts as failed. What
  you said before, for example before switching to it, is kept, and Farhelm asks you to reconnect it or choose another.

**What was corrected without a new decision**

- Renaming a host while an agent's request to remove it waits doesn't stop the removal. Only another address does.
- The rules no longer promise that automatic updates never delay the check Farhelm makes when you add a host. They can,
  because both kinds of check share four places.
- A sync of the host list also brings back a crashed host connection, and Retry clears the host's saved wait for a
  sign-in.
- A session shows no status, even if it was known to have exited, when Farhelm can't tell whether its agent still runs
  and won't find out by itself. Showing "exited" could be wrong then.
- Hosts panel: the hover text of a host that is too new names the protocol versions only when they differ. Always update
  saves the setting once and shows it as on only after that. A host's row explains only the step that prepares a
  snapshot, and the hover card explains every step.
- The list of hosts that need attention includes a host managed by another Farhelm.
- Mac installer: it clears what an interrupted run left behind before it looks at the installation, so a refused update
  may have done that much. `~/Applications` may be a link you made.
- The rule on saving a credential now quotes what Settings already shows: "Saved, but couldn't deliver to ...".
- The title bar Farhelm draws on Linux has a rule of its own (R-8DCBW).

**Where the texts differ from the ones in the plan**

You had approved the texts for uninstall, Tailscale and one of the two status rules. The changes to the uninstall and
Tailscale rules accept nothing new. The status rules now also name a second cause, which came with another plan, not
with this one.

- **Uninstall (R-VNP95).** The plan's sentence also accepted an app that uninstall can't notice at all, not even late.
  Your decision covers only an app noticed late, and so does the main uninstall rule (R-VXAVN). The sentence now says
  so. The open case is below.
- **A lost status (R-4MQ7F and R-CZ0W6).** The plan named one cause: Farhelm permanently refused to reconnect to an
  agent that it shows in its own chat view. A change that landed before this plan (#6182, #6318) added a second, for any
  agent: Farhelm finds signs of a newer start of the session but can't read it. Both rules now name both causes. You had
  approved R-4MQ7F's text with the first cause only. R-CZ0W6's text was in the plan, but not among those you approved.
  The rule on dictation (R-D30DP), which the plan didn't list, repeated the old claim and was corrected too.
- **Tailscale (R-4B4CD).** "With one accepted limit" became "with an accepted limit". Execution found a second limit,
  about `%h`, so "one" would have been wrong. You haven't accepted that one, and the rule doesn't mention it; the
  question is below.
- **The Linux title bar (R-8DCBW).** Its summary also says that there is no bar in fullscreen. The sentence that the bar
  does nothing while a dialog is open is marked as undecided; the question is below.

Two smaller things: the microphone limit went into a rule that another plan had rewritten meanwhile, as this plan
foresaw, and one more status rule (R-A2A3P) already had its new sentence.

**One of the 21 was already done.** The list of commands that answer "accepted" had been corrected by #6242 before this
plan started, so there is no PR for it.

**Three notes for the docs writer were added.** Three docs pages need a correction that plans may not make themselves:
which changes refuse an agent's removal of a host, `Match host` with Tailscale on, and that uninstall asks before it
stops the supervisor. The notes wait for the next docs refresh.

### Open questions and possible follow-ups

- **While a dialog is open, the title bar Farhelm draws on Linux does nothing.** You can't move, minimize or close the
  window with it, so the window can seem stuck. The new rule describes this and marks it as undecided, because the
  review queue lists it as a defect (`open-dialog-freezes-window-bar.md`, which also covers dragging on a Mac). This
  plan allowed no program changes. Either accept it, or let the bar keep working while a dialog is open, which the
  finding describes a fix for. I recommend letting it keep working, decided when that finding is triaged and before a
  Linux release. With the quick switcher or the shortcut list open, a press on the bar closes that dialog instead.
- **With Tailscale on, `%h` in the SSH settings doesn't mean the host's name either.** SSH replaces `%h` with the
  machine's Tailscale address. A key file named after the host, such as `~/.ssh/%h.key`, isn't found then, and sign-in
  can fail, also in a `Host` block. You accepted the `Match host` limit, not this one, so the rule doesn't mention it. I
  recommend accepting it for the same reason and adding one sentence. The alternative is to pass the address to SSH in
  another way, which would lift both limits but changes how Farhelm connects.
- **A Mac app that uninstall can't see at all.** If a developer starts the app with their own `farhelm` program and
  their own data folder, uninstall may not notice it and removes the installed app while it runs. Reading the code
  showed no loss of data or sessions, but what the open app does once its files are gone was not examined. Your decision
  doesn't cover this case, so no rule accepts it, and it needs a decision: accept it, or have such an app mark its
  version as in use. It waits for triage in the review queue (`uninstall-misses-app-with-override.md`). I recommend
  accepting it, because it affects development only.
- **Two rules still promise a little too much about automatic updates.** They say that automatic updates never hold up
  setups, updates and uninstalls that you start (R-5PK8W, R-R4XDT). That holds for the work itself. But each of these
  starts with a check of the host. At most four such checks run at once, and an automatic update's check can be one of
  them. If all four places are taken, yours waits until one is free; a slow host can hold its place for many seconds.
  You approved the wording of the first rule (R-5PK8W) with this plan, and changing a promise is your decision, so I
  left both. I recommend that both promise only that the work itself is never held up, and that a similar sentence in
  the rule on those shared limits (R-WWEPC) is corrected with them.
- **An accepted limit on microphones seems to be out of date.** A rule still accepts that a microphone that stops
  sending sound data in the middle of a recording, without an error, can keep a sandbox awake indefinitely (R-AM9XZ). By
  the code, the app now ends such a recording after five seconds and keeps what was said. A pause in speaking is not
  affected. You accepted that limit yourself, and no finding of this plan is about it, so I left it. I recommend
  removing it from the rule in a small follow-up.
- **One case where a maximized window doesn't reopen maximized.** If you maximize the window within about a second of
  the very first launch and never restore it, Farhelm doesn't remember it. The corrected rule doesn't mention this. It
  was found by reading the code, is older than this plan, does little harm, and ends once the window has had an ordinary
  size. This plan allowed no program changes. I recommend leaving it.
- **The Mac installer can say "nothing was changed" after it cleared something.** The plan left this wording alone
  because the updater's message only goes to a log. Three other refusals with the same words do show in Terminal: a link
  or a file where the app needs a folder, and a folder where it needs a file. If an earlier run was interrupted, the
  installer has already cleared that run's leftovers by then, or put back an app it had set aside. None of your data is
  touched. This plan allowed no program changes. I recommend leaving it.
- **No test covers a removal that goes ahead after a rename, or an agent's edit refused because the host got another
  address.** The rules now state both clearly, and the code does both. I left them out because the plan asked for no
  tests here and the behavior isn't new. The risk is small: a later change could break either without a test failing. I
  recommend adding both with the next change to agents' host requests.

### The PRs

- #6624: a stalled network drive that holds checkouts.
- #6625: which machine an Update of a silent host reaches.
- #6626: a rename while an agent's removal request waits, with a note for the docs writer.
- #6627: which open Mac apps uninstall notices in time, with a note for the docs writer.
- #6628: `Match host` with Tailscale on, with a note for the docs writer.
- #6629: five rules about the Hosts panel and the attention list, with one new test case and one added check.
- #6630: a window closed maximized, with its test changed to cover it.
- #6631: the order in which the Mac installer works, and a linked `~/Applications`.
- #6632: a session whose status Farhelm can't find out.
- #6633: the five-second limit for a microphone.
- #6634: the words for a credential that couldn't be delivered.
- #6635: what revives a crashed host connection.
- #6636: what automatic updates can and can't delay.
- #6637: the title bar drawn on Linux.

### Checks

The builds and tests ran on a rented Linux machine, the other checks on the executor's.

- `cargo nextest run -p farhelm-gui -p farhelm-desktop -p farhelm-helm -p farhelm-supervisor -p farhelm --locked -E <filter>`
  on the tree of `f5dd7585bb`: every test that this plan changed or that a rule newly names, and all tests of the Linux
  title bar and the saved window size. 43 passed; run `960502fa-f6c4-41a0-9005-c8db0a5d115b`. A first run,
  `644eaeba-661e-4ff7-943a-a3ca3eec3e71`, didn't compile, because a new test case lacked two fields.
- `cargo nextest run -p farhelm-gui -p farhelm-helm -p farhelm --locked -E <filter>` on the tree of `4016a00630`, after
  comments were edited and one check was added to a test about a host that is too new: that test, the tests of the
  attention list and the one for Always update. 34 passed; run `abf26a8c-040f-4d7c-98fa-5ce0655f7f79`.
- `cargo clippy --all-targets -- -D warnings` for the same packages on the same two trees: clean.
- On the final commits: `python3 -B scripts/spec-for check` (0 errors), `dprint check` on the changed Markdown files,
  `cargo fmt --check`, `python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` and
  `python3 releasing/check-changelog.py format`: clean. I left the triage archive out of the Markdown check, because it
  already had formatting differences before this plan. The docs notes are excluded by the project's settings.

Reused: both test runs and Clippy, for the final commits. After the second run, only one entry in a list of rules, the
PR links in the triage archive and the three docs notes were added, and none of them is compiled.

Skipped, with the reason:

- The rest of the test suites, the end-to-end tests and the installer script's scenarios: only comments, rule texts,
  notes and test code changed, and no other test can show anything about them.
- Tests on a Mac: none was used. The rules about the Mac app, its installer and the microphone were compared with the
  code. The named tests for the app and the installer also run on Linux. The five-second microphone limit has no test,
  and its code builds only on a Mac.
- A changelog entry: nothing a user can see changes.

### The review gate

- **Code review.** A separate reviewer read each of the 14 PRs. They found the test case that didn't compile, a
  misleading sentence in several PR descriptions, and comments that still made an old claim. All of it is fixed.
- **Review against the rules, per PR.** Nine PRs were clean. Five needed small corrections, all made: #6626 and #6631
  (one outdated comment each), #6627 (the uninstall sentence described above, and a missing entry in the lists that say
  which rules apply to which code), #6632 (two missing entries in those lists) and #6637 (the Linux title bar).
- **Review against the rules, whole stack.** Four reviewers read the finished stack against all the rules it touches.
  They found one more missing entry in those lists, for #6632. It was added, and a further reviewer found the result
  clean. After that, only the PR links in the triage archive and the three docs notes were added. I compared the notes
  with the rules they cite myself.
- **Review of in-app wording.** Skipped, because no text in the app changed.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help`
  (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623);
  `rules-terminal-and-agents` (#6606 to #6619).
- After it: `rules-sessions-and-launching` (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681);
  `rules-reach-their-code` (#6691 to #6695).

Two of the other plans meet this one. `rules-sessions-and-launching` and `rules-reach-their-code` add to the same list
for the session list that decides which rules a review reads. Both sides are kept.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps). Two of them matter here:

- `tests-host-setup` changed the app, not only tests. Farhelm now looks at a host again just before a confirmed setup or
  Update, also when nothing answers there (#6522).
- `voice-stops-and-sends` added a ten-second limit on sending a dictated message to the rule in which this plan writes
  its five-second limit on a microphone's first sound. The rule has both (#6633).

While I checked the round, main also gained #6706 and #6709, which record reviews, TODO entries and opinions of the
product council, and #6708, which corrects the words of one refusal about configuration imports. The rest that main
gained is a change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found one text that was no longer quite true, which I corrected. Nothing needs a decision from you.

- **Update of a host where nothing answers (#6625).** You accepted that this acts on whatever machine the address
  reaches. Since #6522 that has an exception. If the address begins to lead to another machine after Farhelm has shown
  its plan, Update stops when the machine differs in its processor, home folder, service folder or, on a Mac, its user's
  session, and nothing answers there either. It also stops when Tailscale names another machine. The details of the rule
  now say so. One reviewer asked for this correction, and I agreed. The other three thought that the old text could
  stand, and two of them offered a sentence like it as an option. What you accepted still holds for every machine that
  was already there when the plan was made.
- **Two summaries about dictation (#6633).** Together with main's additions their file was over its size limit, so I
  shortened them. All four reviewers compared them with the plan's texts and found the same meaning.

Three fresh reviewers then read all the corrections that the landing made after the first reviews. All three found that
my first wording for Update still said too much: Farhelm compares the processor, the folders and the Mac user only when
nothing answers at the new address either. The rule now says that. I checked this last wording myself against the code
and the rules it names. No new words appear on screen because of the landing, so the wording review was not repeated.

#### What changed in the report

- "Update of a host where nothing answers acts on whatever machine the host's address reaches": add "If the address
  changes only after Farhelm planned the Update, and nothing answers at the new one either, Farhelm usually notices and
  stops."
- "Where the texts differ from the ones in the plan": add the three texts above.
- The outdated limit on microphones (R-AM9XZ) has an entry in the review queue
  (`rule-says-silent-microphone-unnoticed.md`), which the report doesn't name.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons and recommendations given in the report. The landing's reviewers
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
