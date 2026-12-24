### What this was about

In an Antigravity (Farhelm) session, Farhelm can hand prompts back to you: the host rejects them, the connection drops
before they are confirmed, you take them back from the queue, or the agent restarts. If you are already writing
something else, or the agent restarted, they go to the prompt history (Up) instead of the editor, and a note above the
editor quotes the first one. It used to count the others only after the quote, and the note is cut to two lines. So a
long first prompt hid the count, and you never learned that other prompts had come back too.

A second note had a similar gap. When the agent ended with several prompts still being sent, Farhelm dropped them all
but named only the first, as if it were the only one.

At planning you chose that the second note says how many prompts were lost. Keeping their text is separate work, because
you want it kept on the host and not in the open chat.

### Things you should know

- **The count now comes before the quote.** For example: "Rejected by the host, and 2 other prompts came back (Up
  recalls them): fix the tests".
- **The note about lost prompts counts them.** "The agent ended, so this prompt and 2 more were lost: fix the tests". If
  the agent failed to set up or lost its session, it reads "The agent cannot take prompts, so this one and 2 more were
  lost: fix the tests". Their text is still gone, as before. Prompts that had already come back are not counted: they
  are still in the prompt history, or in the draft that returns with the editor after a Restart. As before, this note
  replaces the one about them, so nothing on screen mentions them any more.
- **No offers that can't work.** After the agent has ended there is no editor, so these notes no longer mention Up or
  attaching files again. If a Restart brings the editor back while a note about returned prompts is still up, it offers
  both again.
- With one prompt the notes read almost as before. A rejected or taken-back prompt with files now says "press Up to
  recall, then re-attach its 1 file", with "then" in place of "and", and the taken-back one starts with "Taken back from
  the queue" instead of "Removed from the queue".
- The count no longer says why the others came back when their reason differs from the first one's. The cost is that a
  prompt the connection cut off can be counted without being called unconfirmed, so you might send it again although the
  agent got it. The plan accepted this for having one sentence that is always true.
- **The final words differ a little from the plan's.** The plan had ", and 2 more came back" in every note, and allowed
  the wording review to polish it. "Connection dropped before confirmation, and 1 more came back" doesn't say what came
  back, so the notes about rejected, taken back and cut-off prompts now say "1 other prompt" or "2 other prompts". The
  two notes about a Restart already say "this prompt" and keep "2 more".
- **In a narrow pane the number shows, but what follows it may not.** At 320 px, the narrowest supported main pane, the
  words before the quote can push the quote out of view, as the plan expected. The longest note, about a Restart, then
  ends at "…before confirming this prompt, and 2 more…", and at the largest text size at "2 mo…". The number was visible
  in every note, with 2 and with 12 others, at the default and the largest text size. Screen readers get the whole note.
- The Up hint and the number of files to attach again come after the count, so there they are cut off too. That is a
  step back for the files: before, the shorter notes had room for them. See the question below.

### Open questions and possible follow-ups

**Should the reminder to attach files again always be visible?** When several prompts come back, some with files, and
the main pane is narrow, the reminder is now cut off. Someone could recall a prompt and send it without its files. From
the length of the words I estimate that this happens below about 500 px; I did not measure where it starts.

- Leave it. It takes a narrow pane, several returned prompts and files at the same time. I recommend this.
- Give the reminder a row of its own, as refused attachments have. It is then always visible, but takes one more row
  above the editor.

I left it because the plan fixed both the order of the words and the two-line limit.

Two other gaps remain, both older than this change and out of scope in the plan:

- The text of prompts lost when the agent ends. TODO.md has an entry for that work.
- You take a prompt back, the connection drops, and the agent has ended by the time it returns. If Farhelm can't tell
  whether the agent got that prompt, the note says the connection dropped before confirmation, where the written rule
  says to name it as dropped. If another prompt was still being sent, the note about lost prompts replaces that one. If
  an earlier note was up, the prompt is only counted. This stays in the review queue.

### The PRs

- [#6074](https://github.com/scode/farhelm/pull/6074/changes): the notes' new order and words, tests, the written rules
  and the changelog. It also removes the TODO.md entry and two review queue entries this finishes (the hidden count, and
  Up being offered after the agent ended), and narrows two related queue entries to what remains.

### Checks

Run on this change:

- The desktop app's tests for this chat view, through the test recorder
  (`cargo nextest run -p farhelm-gui -E 'test(direct_agent)'`): 831 passed, run `9bf69408-b8f6-43c2-9098-51de24dbf9a5`.
  They include a new test that lays out every one of these notes, with 2 others, in a 320 px pane with the real fonts,
  at the default and the largest text size. Only two code comments changed after this run.
- Three earlier runs of the same tests. `ebfa3fbe-e2b1-47a7-aa26-bbc7e7b8a3da` stopped at the new layout test, which
  then asked for all of "came back" to be visible; that is the cut described above. The test now asks for the words
  through the number. `0a0bb1f5-971b-456a-a9e7-356d2c63ac3d` passed before the code review's fixes, and
  `42ba9acf-e9e7-4296-a4f7-88baad02d210` before the wording review's.
- The measurement with 2 and 12 others, run `fda71f64-545b-48db-9676-c0c259d089fe`. It fails on purpose, to print what
  it measured, and is not in the PR. The wording review later changed only words after the number.
- Source checks, all passed: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `dprint check` on the changed documents, `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format`,
  `scripts/spec-for check`, `scripts/todo-picker.py check` and `scripts/check-agents-md.py`.

Skipped:

- The desktop app's other tests. The code and its words are used only by this chat view, and a search found no other
  test or picture that shows these notes.
- The helm, supervisor and web suites, because none of their code changed.
- A run with a real Antigravity agent, because the notes depend only on what the host reports, which the tests supply.

### Review gate

- Code review (opus, high effort): it found nothing wrong in how the notes work. One medium finding: a review queue
  entry describing this same problem, which the plan had missed, was still there; it is now removed. Three low ones,
  also fixed: an outdated code comment, two tests missing from a queue entry's list, and one wording no test spelled
  out.
- Spec-compliance review by one fresh reviewer: clean, nothing to fix and nothing that needs your decision. One written
  rule changed, about prompts that come back (R-A70GF), in the plan's words. You confirmed the part about lost prompts
  on 2026-12-23. Two parts were not put to you: the order of the count, and no longer offering Up or attaching files
  after the agent has ended. The plan says they need no decision: you asked for the first, and the second fixes a review
  queue entry about notes that still said "Up recalls it" then. The review came before the last two wording changes and
  a comment fix. I checked that no written rule quotes those words, so it was not repeated.
- User-facing text review (Gemini 4 Neon, high effort): two proposals, "2 other prompts" and "then re-attach", both
  applied.
