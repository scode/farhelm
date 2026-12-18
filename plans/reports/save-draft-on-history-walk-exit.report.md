### What this was about

In a directly integrated agent's prompt box (an Antigravity (ACP) session), pressing Up walks back through earlier
prompts and sets aside whatever the user was typing. Down past the newest entry brings that unsent draft back. Every
other way out of the walk threw the draft away for good, with no copy anywhere: sending a recalled prompt, running a
recalled `/clear`, `/model <choice>` or `/effort <choice>`, pressing Ctrl+C over a recalled entry, typing into a
recalled entry, or pasting over its command name. The TODO entry came out of the `prompt-history-drafts` review.

At planning (2026-12-17) you chose to cover all five of those exits, edits and pastes included, and for Ctrl+C over a
recalled entry to keep the cleared entry first and the draft after it, so Up brings the draft back before the entry. You
also chose no release note.

What the plan did: each of those exits now puts a non-empty unsent draft into the session's prompt history, the same
place a draft cleared with Ctrl+C already goes, so Up brings it back. Down still puts the draft straight back in the box
and adds nothing to the history. A send or command the app refuses, and Enter on a bare `/model` or `/effort` (which
only fills in the choices), do not end the walk, so the draft stays where Down finds it. An empty box at the start of
the walk adds no blank entry.

### Things you should know

- With prompts waiting, the draft is not always the very next Up after Ctrl+C. The history keeps its fixed order:
  earlier prompts, then kept drafts, then prompts the agent is holding, then prompts still on their way. The plan
  required that order to stay. So if the agent holds a prompt or one is still being sent, Up shows that prompt first and
  the draft one press later. The draft still comes back before the entry Ctrl+C cleared, which is the order you chose.
  The review gate found this. I kept the fixed order and worded the rule to say so, rather than moving drafts after the
  waiting prompts. A test pins the case.
- The kept draft is text only. Files attached to the box stay in the box (and go with a recalled prompt that is sent),
  never in the history, as for a draft cleared with Ctrl+C.
- A draft that held an agent command completed with Tab keeps that, so recalling it later still sends the agent's
  command; a `/clear` the user typed still runs Farhelm's `/clear` when recalled. A command pick the slash menu lost
  when the connection dropped is not kept with the draft, as the plan says, so a typed `/clear` recalled from the
  history is Farhelm's again.
- The saved draft lives in the open session view's memory, like a draft cleared with Ctrl+C; nothing is written to the
  draft kept for the app session.
- A neighboring plan in flight, `clear-put-back-banner-on-replace`, touches the same code for a different concern. The
  order for combining the two was agreed in both plans, and their behaviors do not conflict.

### Open questions and possible follow-ups

None.

### PRs

- #5686 fix: keep the unsent draft when leaving a prompt history walk (all of the plan: the code, 14 new tests plus
  history checks added to three existing walk tests, the spec edits, the TODO entry's removal and the changelog
  fragment).

### Checks

Run now, on the delivered commit:

- `scripts/record-test-run.py --runner nextest -- cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`:
  454 of 454 passed (run d6034556-d121-4bb8-b424-5471aabcc792).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`: clean.
- `cargo fmt -p farhelm-gui --check`: clean.
- `python -B scripts/check-test-sleeps.py` (isolated interpreter): 0 delays without a reason.
- `python3 -B scripts/spec-for check`: 0 errors.
- `python3 releasing/check-changelog.py format`: ok.

Run earlier on the first version of the commit, before the review gate's two fixes:

- The same direct_agent selection: 452 of 452 passed (run 74aa8584-ca48-43a5-91f7-40f1edc63f39).
- Two deliberate breakages of the new code, run through the recorder and then reverted, to show the tests catch them.
  When the code that saves the draft saved nothing, the 8 tests that expect a saved draft failed and the 7 tests for
  refusals and stepping back passed (run b6796eab-2957-4ca0-a094-6e3ff72c297e). When it dropped the completed command
  and saved empty drafts, both targeted tests failed (run 55961467-6204-4436-b4e3-fa64ecd827b5). These runs are not
  evidence of a pass.

Skipped: everything outside the GUI crate's direct-agent tests. The change is confined to one view's in-memory prompt
history, with no protocol, storage, supervisor or helm change.

### Review gate

- Code review gate (one fresh agent on GPT 6.3 Astra at medium effort, as the plan demands): two findings, both fixed.
  The first was the Ctrl+C ordering with waiting prompts described above; the rule's wording now states it and a test
  pins it. The second was a missing test for Up stepping back out once the history emptied under the walk; that test was
  added.
- Spec-compliance review (one review covering both the PR and the whole plan, since this is a one-PR plan): reviewed
  clean at the delivered commit. The four rule edits the plan listed are made: the summary line and the detail of the
  rule about the draft outliving the view (R-F8PMQ), the slash menu's handling of recalled text (R-51AQN) and what Enter
  sends (R-P8XKC). Three match the plan word for word. The detail of the draft-outliving-the-view rule ends with the
  ordering qualification above, which the review judged a faithful statement of two things the plan approved together,
  not a change needing your decision. Record-only notes: the plan's "recalled on the first Up press" is not literal
  while prompts are waiting, and the new entry in the spec's change history for these rules carries the UTC date
  2026-12-18 although your decisions were on 2026-12-17.
- User-facing text review: skipped. The stack adds or changes no user-visible in-app wording.
