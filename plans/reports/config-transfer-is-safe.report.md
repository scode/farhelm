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
