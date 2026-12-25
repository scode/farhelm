### What this was about

A dictated prompt was lost whenever something interrupted it. The microphone failed, the agent exited, the host
disconnected or was suspended, the upload failed, you switched to another session, or Farhelm quit. In each case
everything said so far was gone, and it had to be said again.

You decided on 2026-12-24 that dictated speech is kept in all these cases. Farhelm now saves a recording on the computer
you dictated on and keeps it until its prompt has been handed over to the session or you discard it.

The work was built in a first round. The plan was then blocked, because the review of the new wording could not run on
the machine that built it. The answer of 2026-12-25 had the landing monitor run that review. This second round applied
its findings.

### Things you should know

- **Farhelm never sends a kept recording by itself.** Its session shows a bar with the reason, the length, and Discard,
  a microphone button, Continue and Send. When that bar isn't on screen, a notice says where the recording is. If the
  session has been deleted, the notice offers to send the recording to the open session.
- **Farhelm never discards a recording on purpose.** Only you do: with Cancel, Escape while recording, Discard, or by
  pressing another key while holding the dictation key.
- **Switching away right after Send** no longer stops the upload. The prompt isn't typed into a session you left. The
  recording waits there, and the next Send types the prompt without uploading again.
- **A lost connection or a suspended host right after Send** keeps the recording for a new Send, because there is
  nothing to upload to. Quitting Farhelm starts no upload for a recording that was still waiting its turn. The next
  start says that it wasn't sent.
- **Second copies.** When Farhelm can't tell whether an upload got through, the bar says that sending again may add a
  second copy on the host, and so does the Send button's hover text. In this round a review found that the warning
  disappeared if you pressed Send again and that attempt failed for another reason. It now stays until you record more,
  the upload succeeds, or you send the recording to another session.
- **What can still be lost.** Leaving a session while recording can cost about the last tenth of a second, a crash about
  the last second, and a power loss more. A recording counts as delivered once its prompt is handed to the terminal's
  connection. If that connection breaks at that very moment, the prompt can be lost and the copy on your computer is
  already deleted, but the uploaded file is still on the host. These limits come from the planner, not from a decision
  of yours. New sound is saved about every tenth of a second, without forcing it onto the disk each time. The last tenth
  is given up so that nothing has to keep running for a session view that is already closed. A recording was defined as
  delivered once the prompt is in the terminal.
- **Recordings stay on disk** without an expiry or a total limit, readable only by you, until you send or discard them.
  The planner chose this because an automatic limit would throw speech away. Ten minutes take about 19 MB. Uninstalling
  keeps them like other user data, and a settings export leaves them out.
- **Rules changed beyond the plan's list.** Four product rules in the spec needed small additions to agree with your
  decisions. If a chat's agent ends during the upload, a recording waits for a new Send instead of becoming an
  attachment (R-1S9PD). Open session on a recording's notice shows the agent's tab, not the shell tab you used last
  (R-NQFDG). When the app loses its connection to the helm and starts over, it keeps a recording whose upload that cut
  off (R-B403W). A fourth rule said that everything you start in a chat session carries on after you leave it. It now
  names the exception: a recording stops, and what you said is kept (R-CZFGC).

### Open questions and possible follow-ups

Nothing here needs a decision before you approve.

- **Double-click on Discard.** With two kept recordings in one session, a double-click on Discard may discard both,
  because the second takes the first one's place. Holding the button down is safe. Left over because guarding against a
  quick second click (a delay, a question, or an undo) is a product choice.
- **Right-to-left text in one older message.** If changing the microphone in the menu fails with a reason in Hebrew or
  Arabic, that message can still show its words out of order. Left over because it is older than this work and in a
  message this work doesn't change.
- **User docs.** The page about working in a session still says that these interruptions discard a recording. Code
  changes may not edit those pages, so a note for the next docs refresh covers it.
- **macOS is untested.** The part that talks to the Mac's microphone changed too. It can't be compiled or run on Linux,
  where this was built, and no Mac was available. Until someone builds it and tries it once on a Mac (dictate, switch
  away, come back, press Send), we don't know that it compiles or records there. Do this before the next release. It
  need not hold up your approval.

### The PRs

- #6180: a recording survives a failed microphone, a quit or a crash.
- #6187: it survives an agent's exit, a lost host, and switching away while recording.
- #6217: it survives a failed or cut-off upload.
- #6244: a recording you have sent still uploads after you switch away.

### Checks

Run in this round:

- The whole GUI and desktop test suites (`cargo nextest run -p farhelm-gui -p farhelm-desktop`, run
  fc3221f8-3c6d-4a29-a248-d81a4f117d33) at 3af2be058810: 5673 passed, 19 skipped. The skipped ones are always skipped in
  a normal run: 14 benchmarks, and 5 that are run by hand or by the picture check. Clippy was clean and all reference
  pictures matched, so no picture had to change in this round.
- After that only two test files and one sentence of a rule changed. The voice, upload and notice tests
  (`cargo nextest run -p farhelm-gui -E <filter>`, run fc81ec46-879e-4306-a6ed-5022fbb1a156) ran with the changed test
  files, at 0eb3d29541fb: 341 passed. Clippy is clean for the GUI there. The sentence came last and touches no code.
- The lints for the GUI, crate layering, test delays, changelog drafts and agent instructions pass.
- The spec check reports four errors, all on main and not from this work: the queued plan
  `restart-finds-the-conversation` cites a rule (R-NEB0H) whose pull request hasn't landed yet.

Reused from the first round: a check that the tests of two fixes really fail without them (a press that could hit the
next recording's Discard, and an error text from the host that could reorder Farhelm's own words). The same nextest
command with a filter, run f2be0610-fe8c-4c25-bb40-4728d6c24c78, at f9b4fbf3e2e6 with the two fixes taken out, failed as
it should. This still applies: the wording around that error text changed in this round, but not the two protections,
and their tests passed again in the full run above.

Skipped: tests of the helm, the supervisor and the installer, because the work changes no behavior there. Nothing ran on
macOS, because no Mac was available.

### Review gate

- **Code:** every PR had an independent review, and all findings were fixed. The small code changes of this round had
  one too. It found the disappearing warning described above and three minor points, all fixed. A second reviewer
  checked that fix and asked only for more test cases, which were added.
- **Rules:** the whole stack was reviewed in the first round, then corrected and verified by a second, narrower review.
  This round's changes and the move to a newer main were reviewed again, with nothing to fix. All three optional remarks
  were taken. The last, the sentence about leaving a chat session, went in without another review, because it is text
  only.
- **Wording:** the landing monitor ran the review on the model the repository's rules require. All twelve findings were
  taken:
  - The three upload errors read more clearly, end properly, and name the host where a copy may already be there.
  - The reasons for "not sent" say plainly what ended or was waiting.
  - The bar no longer says "1 more uploading" when the recording it shows isn't uploading.
  - The hover texts of Discard, Send, the microphone button and a waiting Continue say what will really happen.
  - The notice about a deleted session, and its Send button, read properly when a session has no title.

  Two went slightly further than the words. If a chat has no free attachment slot after Send, the recording now says so
  as a reason, instead of repeating a button's advice. When Farhelm's own service can't be reached, the technical
  details go only to the log. The wording review didn't run again. The attachment-slot reason and the warning that now
  stays use sentences the review had already covered, and the shorter text for Farhelm's own service carries out its
  finding.
