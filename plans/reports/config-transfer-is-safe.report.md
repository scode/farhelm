### What this was about

**Settings → Export & import** saves your configuration to a file, or replaces it from one, to move to another machine.
Ten review findings showed that this could go wrong without telling you, or leave something behind:

- **Results you couldn't see.** From the code, the system's save and file windows don't always block Settings (nobody
  has seen this on a Mac yet). If you moved to another page before you chose a file, the import question opened over
  that page, and the page was left blank after the import. If Settings had closed, your choice was dropped without a
  word, so an export could look finished when no file had been written. When a confirmed import was refused, the reason
  could be below the visible part of the dialog.
- **Trust given to the wrong machine.** A file can hold an SSH host that is in fact the machine you are importing on. If
  this Farhelm hadn't identified its own machine yet, for example because another Farhelm still managed it, that host
  kept its permissions, credential choices and tunnels. You can't reach that example today, because the app doesn't open
  while another Farhelm manages the machine, but a planned fix changes that.
- **Leftovers that may hold credentials.** Quitting the app during an export left a partial copy, a hidden file, in the
  folder you chose. A large export could also briefly write temporary data, readable only by your account, to the shared
  temporary folder.
- **Wrong or useless words.** A failed transfer, including attaching, copying or saving a file elsewhere in the app,
  showed the app's internal web address instead of the cause. An export that couldn't be saved said that the file
  couldn't be read.
- **Two gaps in checks.** Right after you came back to the page, Export could start before you saw which options were
  checked. And a crafted configuration file could pass the check of its layout by using a different kind of space.

During triage on 2026-12-24 you decided to fix all ten. Your general answers were that whatever is dropped gets reported
where you acted, or in the notifications if you have moved on, and that your last choice wins. On the planning page you
approved the wording of the four rules about credentials, trust and dropped choices.

All ten are fixed. Choosing a file now brings Export & import back, so the question and its result are in view. A choice
made after Settings has closed, or after the app lost its connection, shows a notice that nothing was exported or
imported. Import is refused, with a reason, until this machine's own host has connected to this Farhelm once.

### Things you should know

- **Most of the new import refusal is for a case you can't reach yet.** Today the app's window opens only once this
  machine's own host has connected, and Farhelm remembers that. The plan `app-starts-and-explains`, which waits for this
  one, lets the window open while another Farhelm manages this machine. Import is then refused until you press Take over
  in Hosts. The question doesn't update by itself, so after Take over you wait for the host to connect and choose the
  file again. Until that plan lands, you can meet the refusal only if this machine's host changes its identity while the
  app is open.
- **Choosing a file cancels a close of Settings that is still under way.** If you pressed Close, Farhelm was still
  saving something first, and you then chose a file, Settings now stays open and shows the import question. This follows
  from "your last choice wins". The plan didn't spell it out, so I added it to the rule about imports (R-818J3).
- **An error from a save can be easy to miss during an import.** If a save on another page fails while Farhelm is
  checking your file, you stay on Export & import, or are brought back there for the question. The failed save's own
  error is on the page where you made the change.
- **Nothing is imported while something else is open.** With a question, dialog or menu open over Settings, or a Delete
  waiting or running in the list of leftover containers or sandboxes, choosing a file only shows a notice.
- **The refusal reason moved for two other dialogs as well.** Removing a host and the warning about tunnels from remote
  sessions share the import question's layout, so their reasons now also appear right above the buttons.
- **One more hole in the file check is closed.** The same check could also be passed with a hidden end-of-text
  character, after which the database ignores the rest. The code review found it, and it is fixed with the others.
- **A crash or a force-quit during an export can still leave a partial copy.** You decided against a cleanup at startup.

### Open questions and possible follow-ups

Nothing here has to be decided before this lands.

- **An import can still keep old trust in one rare case.** This machine's host gets a new identity when, for example,
  its database is deleted or restored from a backup while the app is open. Farhelm then refuses an import. But if you
  press Retry in Hosts and the host doesn't answer, Farhelm forgets the new identity. An SSH host in the file that is
  this same machine would then keep its permissions, credential choices and tunnels, as before this plan. Closing this
  means remembering the new identity across attempts, which the plan didn't include, so I left it out. I would leave it.
- **Quitting during an export can probably still leave a copy in Farhelm's own data folder.** This is a different file
  from the one this plan removes: Farhelm's working copy of the configuration, in a private folder that only your
  account can read. A rule says that only a crash leaves it behind (R-JVDBW), but from the code it looks as if an
  ordinary quit does too. I didn't try it. It is older than this plan, and the finding was about the folder you chose,
  so I left it alone. The copy can hold saved credentials. I suggest a small follow-up that tries it and removes the
  copy on quit.
- **The docs page about Settings doesn't mention the new refusal yet.** Code plans don't edit docs pages, so I left a
  note for the next docs refresh.

### The PRs

- [#6260](https://github.com/scode/farhelm/pull/6260/changes): says what went wrong when a transfer fails.
- [#6261](https://github.com/scode/farhelm/pull/6261/changes): keeps an export's temporary data out of the shared
  temporary folder, and closes the two holes in the file check.
- [#6262](https://github.com/scode/farhelm/pull/6262/changes): removes a partial export when you quit.
- [#6263](https://github.com/scode/farhelm/pull/6263/changes): makes Export wait until its page is on screen again.
- [#6264](https://github.com/scode/farhelm/pull/6264/changes): shows a refused answer's reason above the buttons.
- [#6265](https://github.com/scode/farhelm/pull/6265/changes): brings Export & import back when a file is chosen.
- [#6266](https://github.com/scode/farhelm/pull/6266/changes): refuses an import until this machine is known.
- [#6267](https://github.com/scode/farhelm/pull/6267/changes): shows a notice when you choose a file after Settings has
  closed.

### Checks

Run now, on a Linux test machine:

- The tests of file transfers, configuration export and import, Settings, confirmation dialogs, notices and host
  removal, on the final code: 1,021 passed (`cargo nextest run -p farhelm-gui -p farhelm-helm -p farhelm-helm-client`
  over that selection, run 0c7a41d6-b50d-4157-ac18-873de4a2a506).
- All tests of the desktop app's interface and of its connection code, with the configuration tests of the server side,
  shortly before the last corrections: 5,610 of 5,611 passed (the same command over a wider selection, run
  a0b15fc3-18fa-4141-96da-766855ada3ec). The one failure was a mistake in a new test of this plan. That test passes in
  the final run above.
- All tests of the desktop app's startup and quit package and of the package that holds the shared message types: 607
  passed (`cargo nextest run -p farhelm-desktop -p farhelm-proto`, run 90d2dbf6-781d-4851-a827-92eef3fedbd8).
- A check that the new tests would notice if a fix went missing. I undid fixes from every PR, though not every single
  one, in three rounds. Sixteen different tests failed, all of them written or extended for these fixes, and nothing
  else did (runs 7c96b29a-9382-40ac-9060-63a7aa31b269, cb7124b1-8237-4168-9829-c9610b050d53 and
  01cc7cbb-d03c-4431-a5a3-1824cfed2eea).
- The lint check with warnings as errors: clean (`cargo clippy --all-targets -- -D warnings` over the five changed
  packages, then again over the app's interface and the server side after the last wording changes).

Run now, on the development machine:

- The desktop app's reference pictures, on the final code: all match (`scripts/check-gui-goldens.py`, run
  770d32a7-249a-436a-8314-f7028809e053). This plan changed six: the notices, and the import question in two forms, each
  in light and dark. I looked at them and published them.
- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check`).

Five earlier runs each had one failure, always in a test this plan had just added (runs
33628924-8145-42ee-bcd3-9040be9ffaaa, 3bc4c184-a9fa-46d0-84f9-cb10b740d821, a0b15fc3-18fa-4141-96da-766855ada3ec,
37b121bd-ebce-47bc-9fbc-4225d3a5a352 and add385ca-ee75-47a6-a6f9-bab11c330a25). Four came from mistakes in the tests.
The other, 37b121bd-ebce-47bc-9fbc-4225d3a5a352, found a real flaw: in the smallest window, the line "Checking the
file…" was out of view. All are fixed.

Skipped:

- Quitting the real app during an export. The tests call the cleanup that Quit uses while a file is being written, but
  nothing pressed Quit in a running app.
- Any Mac: none was available to this run. That macOS leaves a save or file window usable after Settings closes was
  concluded from the code when this was planned, and I haven't seen it happen. The notice is right either way.
- The tests of the supervisor and of the end-to-end suite: nothing they cover changed.

### Reviews

- Code review: one fresh reviewer per PR. The most important findings were these. A failed save could take the page away
  under an open import question and hide the result. A crafted file could pass the layout check with a hidden
  end-of-text character. The first version of the refusal sent people to Hosts, where there is nothing to do while the
  host is still connecting, and didn't say to wait. All are fixed. I left one finding out: remembering a changed
  identity after Retry, described under "Open questions and possible follow-ups".
- Spec-compliance review: the import page's PR had a review that led to two behavior fixes, and a follow-up on those
  that asked for one more sentence in a rule. The reviews of the other PRs that change rules were clean, apart from
  small corrections to history notes. The review of the whole stack was then clean. Nothing needed your approval beyond
  what the plan had. After it, I corrected one sentence that the plan had given for the rule about imports (R-818J3). It
  said that the refusal can clear by itself just after the app starts, which the app can't show. It now says that the
  refusal clears once this machine's host connects. What the rule requires is the same, so I checked that myself instead
  of repeating the review. The other later changes touch no rule.
- User-facing text review: eight suggestions. I took six, such as "Settings had already closed" in the two new notices
  and "Your local host isn't connected to this Farhelm". I took the new words of a seventh but not its punctuation, and
  left out the eighth, which would have made one export error read unlike the others.

### Landing

#### What else landed

Four plans landed together in this round, and this one came last, after `keep-dictated-speech` (#6180, #6187, #6217 and
#6244), `direct-history-survives-restart` (#6258, #6259, #6268, #6273, #6274 and #6277) and `sandbox-setup-recovers`
(#6190, #6194, #6207, #6218, #6233 and #6245). It meets two of them. The first adds a notice beside this plan's notices,
and both are kept. The third gives the Delete buttons of leftover containers new internal names, and one of this plan's
new tests still used an old one. I corrected the test in #6265.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts:

- **A review of the whole product** (#6232), which only recorded findings. It added a second complaint to one of the ten
  findings this plan fixes. The first leftover below says more.
- **Host updates** (#6196 to #6201, #6203, #6205 and #6206). They change how Farhelm recognizes a host, which the new
  import refusal relies on. They open no new gap there.
- **Approval cards and screen readers** (#6184, #6192 and #6219), **questions before something hidden is lost** (#6253
  to #6257) and **folders and templates in the launcher** (#6222 to #6229). They changed some of the same dialogs,
  notices and Settings pages, and one rule about templates that this plan also shortened. Both sides are kept.
- **Slow deletes and failed starts** (#6208 to #6216) and **Restart and conversations** (#6185, #6188, #6202, #6204,
  #6220, #6221 and #6231). They work on other parts of Farhelm.

The rest was plans and their bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. Nothing needs a decision from you. One of them found a bug, which I fixed in #6267:

- **Discard could close Settings over an export.** From the code, the system's save window can stay open while you use
  Settings, though nobody has seen this on a Mac yet. You could then press Close, get the question about unsaved
  changes, choose where to save, and press Discard. Settings closed while the export was still being written. The export
  could be cancelled by that, and you never learned how it ended. It was possible before this plan too. Discard now
  waits for the export. If the export fails, Settings shows why. If it succeeds, Settings asks about your changes once
  more, and Discard then closes it. The rule said that Settings asks only once, so I added this exception to its text
  (R-NS0X3). The fix has a test.

On their advice I also corrected five open review findings in #6267, because they quoted words this plan changed or
named findings it had settled. In #6260 I kept one part of a finding open, as the first leftover says.

#### What changed in the report

- "All ten are fixed" is true for the findings as you saw them during triage. The part that was added to one of them
  later is not fixed.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's three follow-ups still stand, with the reasons given in the report: old trust that an import can keep in
one rare case, a private copy that quitting may leave behind, and the docs page. One of the landing's reviewers read the
code for the second and also expects that an ordinary quit can leave that copy. It can hold credentials, so I agree with
the executor that a small follow-up is worth it.

From the landing's reviewers. I left all of these alone:

- **An import can keep old trust in a second case, which the report doesn't name.** If the file holds an SSH host that
  is in fact this machine, but the Farhelm that wrote the file never learned that host's identity, this Farhelm can't
  recognize it. The host then keeps its permissions, credential choices and tunnels. It was so before this plan. I left
  it because there is nothing in the file to compare.
- **A copy that the host cuts short still blames the wrong connection.** When you copy a file's contents and the host
  drops out halfway, Farhelm says that it lost the connection to the helm. This is the later addition to the finding. I
  left it because it was never triaged and needs its own fix. It stays in the review queue as
  `cut-short-copy-blames-helm`.
- **You can miss how an export ended.** If you are on another Settings page when it ends, the result is only on Export &
  import. If you stay on that page, the result can be below the visible part. It was so before this plan, and an open
  review finding covers the second case (`export-result-below-fold`). And if an export fails while Settings asks about
  unsaved changes, pressing **Discard** or **Save** closes Settings and you don't see the failure. My fix above covers
  only an export that is still running when you press Discard. I left the first because the result is still there when
  you go back. I left the last because it is older than this plan, rare, and needs its own fix and test. I added it to
  the same finding, and I suggest fixing it as a follow-up.
- **In one very rare order of events, Settings may ask about a change that was just saved.** You close Settings while
  something is still being saved, choose an import file, which cancels the close, and press Close again before the save
  ends. This came with this plan. I left it because the reviewers only read it from the code, and nothing is lost.
- **Three things are less tested than they look.** The test for quitting during an export calls the cleanup itself, so
  it would not notice if Quit stopped calling it. The test for an import file that names this machine as an SSH host
  checks only the look at the file, not the import. And nothing tests a file chosen while the Delete of a leftover is
  already running. I left them because related tests cover the same code.
- **Two queued plans quote the rule I changed** in its old words: `rules-terminal-and-agents` and
  `settings-pages-keep-edits`. I left them because I land those plans too, and I have noted in my log that the new
  exception must stay.
- **Five other open review findings** have small outdated references: they call this plan queued, or name a finding or a
  piece of code that is gone. What they complain about is still true, so I left them.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 62f855b9. Merging gives
the commits new ids. The first full set of checks ran on commit e790cfec, all four plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: in dictation, in the question about
unsaved changes in Settings, and in one sentence about setting up a Tensorlake host. So I ran the lints and all unit
tests again, on commit cf4531dd. After that only text changed: a few open review findings, the text of two rules, and
one changelog sentence. No code or test did. The end-to-end tests and the reference pictures from before the fixes still
count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On cf4531dd, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On cf4531dd: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5539 passed, and the 19
  others are ignored by design (run 57af9f84-6dd3-4cd1-9d66-0afa17094e96).
- On cf4531dd: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5788 passed, and the 15 others are ignored by design (run 5b59a46a-3168-41df-a7f1-7b9ac0ac73e0).
- On 62f855b9: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of
  49 steps of the first passed, and the step that pastes is always skipped on Linux (run
  8f4b40ea-437d-465a-89eb-10b99c0b37de). The second, which starts, updates and ends the app, passed (run
  c3be2231-8fd7-4900-9257-1b06a790eaea).
- On e790cfec, before the fixes: the same lints passed, and so did the second set of unit tests (5788 passed, run
  5d270db5-1326-4168-87b1-e789954b0844). Of the desktop app's tests, 5537 passed and 1 failed (run
  31b52653-a0d6-4d62-8399-6b41abae101c). The failure was the new test of `config-transfer-is-safe` that still used an
  old name for a Delete button. Two of the landing's reviewers had predicted it. It is fixed and passes now.
- I stopped one earlier run, because the merge of `sandbox-setup-recovers` with main did not compile yet.

On a rented cloud machine (Linux on x86_64):

- On e790cfec: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run 4f88ae94-3f83-4405-bb92-2294b21258ce). One of the 657
  checked nothing, because it needs zsh and the machine had none.
- Before that, the same command failed to build, for the reason given above, and ran no tests.
  `cargo check --locked --workspace --all-targets` passed once the merge was right.
- On cf4531dd: do the tests notice a missing fix? I ran the three tests that cover the landing's fixes in the app, and
  the corrected test about the Delete button. All four passed (run e33943a6-6141-4ae7-9433-bf3e322f008f). With the three
  fixes taken out, the three tests failed, as they should, and the corrected test still passed (run
  30f4c48d-a46f-45a0-87e8-119f80aefb68).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, before the landing's fixes; nothing differs (run
  a3af8ab1-d6db-45c1-a6e2-ff666cc3d825). The app's code was the same as on e790cfec. The fixes draw nothing new.
- These passed on 62f855b9: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
  `python3 -B scripts/check-gui-lints.py` passed before the fixes.
- `dprint check` (Markdown formatting) passed on the review findings that the landing changed. In the whole repository,
  it names only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `keep-dictated-speech`, whose Mac microphone code
  has never been compiled, and for quitting during an export in `config-transfer-is-safe`.
- A real microphone, a real Tensorlake account and real agents. The last two cost money and need their own request. The
  tests use stand-ins.
- The end-to-end test that builds a real container image. These plans don't change how images are built.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
