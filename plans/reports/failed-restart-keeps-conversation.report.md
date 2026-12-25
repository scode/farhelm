# A failed restart keeps the conversation

## What this was about

This concerns sessions in Farhelm's chat view, Antigravity (Farhelm) sessions. Three problems from the review queue
could make such a session lose its conversation:

- A Restart failed, and Farhelm could not confirm that it had cleaned up. The session then showed an empty history, and
  the next Restart deleted Farhelm's copy of the old one.
- A Restart failed, and Farhelm could not save that it had undone it, on a full disk for example. The session could then
  not be opened, stopped or restarted until Farhelm restarted on that host, and its history was then lost.
- Restart/Replace on several marked sessions started an ended session over although its agent had begun a conversation
  Farhelm had not saved yet. The old session disappeared from the list.

On 2026-12-24 you decided all three with one answer: nothing typed or shown is lost silently, and "a failed restart
keeps the old conversation". You allowed exceptions for rare circumstances that would be very complex to fix.

The plan did what that asks. After a failed Restart, the next one brings the history back, including what the agent
wrote just before the failure, and it names the messages that were still waiting for the old agent. There are two cases
where it starts without the old history and two where it is refused instead; all four are below. The history also comes
back when several restarts fail in a row, and when Farhelm on that host restarts in between. A session whose failed
Restart could not be undone on disk stays open with its history, and can be stopped and restarted once Farhelm can save
again. Restart/Replace on marked sessions now leaves a session with an unsaved conversation alone, and its row says why.

## Things you should know

- **A Restart can now be refused where it used to go ahead with an empty history.** If the old history is there but
  can't be read, Restart stops nothing and says what to do: try again, or, when the saved copy itself is unreadable,
  update Farhelm on that host or delete the session. Farhelm gives the read ten seconds.
- **A Restart is also refused when the old agent was in a different conversation from the one Farhelm had saved.**
  Otherwise one conversation would continue under another's history. The error names the saved conversation, and Restart
  with, naming that conversation, goes ahead with the history shown. The plan asked for this.
- **The limit you accepted when the undo can't be saved is there as agreed.** If Farhelm on that host restarts before
  the session does, the session can't be opened or stopped until you press Restart, which brings the conversation back.
- **After a failed Restart with other settings whose undo can't be saved, the session has the new settings while showing
  the old agent's conversation.** The old agent's model and effort are not carried over to the new settings. Code review
  also found that an old agent unable to continue conversations would have blocked every further Restart of the new
  settings. The plan had not foreseen that problem; it is fixed too.
- **Restart/Replace on marked sessions now also refuses some sessions that never had a conversation.** If the process
  running an agent ended before Farhelm had read all of its output, Farhelm can't tell whether the agent had started a
  conversation, so it leaves the session alone and the row says so. The session's own Replace still starts it over.
  Before, such a session was replaced. The rule that a session which can't be verified is not replaced already asked for
  this; the plan's outline had not covered it.
- **The history can't be brought back when the process holding it is gone,** after a reboot of that host for example.
  The next Restart then shows an empty history, as before, although the agent still continues the conversation Farhelm
  had saved for it, if there was one. The plan left this out of scope, because Farhelm keeps the history only in that
  process.
- **After one kind of double failure the next Restart still starts without the old conversation.** Suppose Farhelm had
  already caught up with the new agent when the Restart failed, and the process holding that new agent then ended too.
  The next Restart does not go back to the older history, because it would be missing the failed run's part without
  saying so, and the older history is then gone from Farhelm. The plan chose this: showing the older history would hide
  that a part is missing. It takes two failures, so I did not reopen the choice. If Farhelm on that host restarts in
  between, it no longer knows about that run, and the next Restart does show the older history, without the failed run's
  part.
- **Messages that were waiting can be named twice after such a Restart:** once above the line that separates the old run
  from the new one, and once below it. Only the lower one is certain to stay when the agent replays its history.
- **When a failed Restart also can't be undone on disk, the error is now one sentence.** It says why the agent didn't
  start, that the undo couldn't be saved and why, and to restart the session once Farhelm can save on that host. The
  reasons in parentheses are the system's own words and can be technical, as in other Restart errors.
- The plan says no release note is needed. Each PR still carries its draft changelog entry, as every fix does, so the
  release will have entries to keep or drop.

## Open questions and possible follow-ups

- **An agent process that ended while Farhelm was not running is still started over by Restart/Replace on marked
  sessions.** If the agent had begun its first conversation in that time, after a reboot in the middle of a start for
  example, the session's offer to resume it is lost. The agent's own copy of the conversation is not touched. Left over
  because it is a product tradeoff: Farhelm knows nothing about such a session, so refusing would refuse every chat-view
  session without a saved conversation after every reboot, and those are what the command is for. The review queue item
  stays open, cut down to this case and the next two.
- **After a failed Delete, a plain Restart can still miss a conversation Farhelm had not saved.** It then resumes an
  older conversation or is refused. Left over because the plan covered only marked sessions here, and because the
  conversation Farhelm remembers may be one the agent had already left, which a Restart must not resume on a guess.
- **One more rare case of the same kind may remain.** It needs a Restart that resumes a particular conversation to fail
  while its new process may still be running, and that process to end before it ever answers. Restart/Replace on marked
  sessions could then start the session over, and its offer to resume that conversation would be lost. Left over because
  this comes from reading the code only, nobody has shown it end in a replaced session, and Farhelm behaved the same
  before.
- **One reason a refused Restart can show still says "the terminal host closed the connection".** It appears in
  parentheses when the process holding the old conversation goes away while Farhelm reads it. The wording review meant
  this case to say "the process holding it ended". Those words are in place, but code review found that nothing leads to
  them today. Left over because the sentence the user does see is shared with terminal sessions, so changing it goes
  beyond this plan and needs its own wording review.
- **A session whose failed Restart could not be cleaned up or undone is listed as unknown, even when Farhelm has seen
  the old agent exit.** The rule on how ended runs are listed can be read as asking for the exit instead (R-N0Z5E). Left
  over because it was so before this plan, the plan asked for exactly this listing, and changing it is a question about
  the session list, not about restarts.

## The PRs

- [#6140](https://github.com/scode/farhelm/pull/6140/changes): the next Restart after a failed one brings the old
  conversation back.
- [#6154](https://github.com/scode/farhelm/pull/6154/changes): a session stays usable when undoing a failed Restart
  can't be saved.
- [#6163](https://github.com/scode/farhelm/pull/6163/changes): Restart/Replace on marked sessions leaves a session alone
  when it has an unsaved conversation, or when Farhelm can't tell.

## Checks run, reused and skipped

Run after the wording changes and after moving the stack onto the main of 2026-12-25, and passed. Only one new test was
made stricter afterwards; it and the three related tests were run again (recorder run
`06a6ba01-d086-4441-aee1-5bea93bdccb3`, 4 passed), and so was clippy:

- Every unit test about these sessions: `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent)'`, 516
  passed (recorder run `6a905913-c800-4b81-a490-fdad7fa276b8`).
- The end-to-end tests of these sessions: `cargo nextest run -p farhelm --test e2e -E 'test(direct_agents::)'`, 34
  reported as passed (recorder run `50396d7d-cee0-48d3-9d67-8a55f900ff55`), but one of them checked nothing, because zsh
  was not available.
- `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings` and `cargo fmt -p farhelm-supervisor -- --check`.
- `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  `releasing/check-changelog.py format`.

Earlier, two fixes made after the first PR's code review were switched off on purpose, to check that their tests fail
without them. They did (recorder runs `bc5dcee6-ee12-4baa-90b8-32aeb561138c` and
`b32f2e8a-e1a1-4335-932f-ae30a2b390a5`).

Earlier runs failed while I was writing the code and tests:

- One failure was a real mistake in the first PR, which never left this work: an old agent process with nothing to bring
  back was kept after a failed start (`621cfe45-568d-4b68-8d2d-bc07653b2ba3`).
- The others were wrong fixtures or expectations in new tests (the same run, `9cbc7843-38d7-49ad-a5fd-247b8266831b`,
  `0acca538-2207-4efd-bc54-fa9eefc993b6` and `c94939bd-5fd2-4b63-a4f3-f62c7a2cf5bd`), or code that did not compile yet.

Reused: nothing. The same tests had also passed before the wording changes (`ca6739ef-6c86-4592-95b7-18fe0a2df1e2` and
`ec73c638-caa3-4911-ad49-232013456535`).

Skipped:

- The tests of the rest of Farhelm's host service and of the helm, and the desktop app, installer and provisioning
  tests, because only the code for these sessions changed.
- A run against a real Antigravity account, because the tests' stand-in agents can fail at the chosen moment and a real
  one can't.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) had three findings on the first PR, five on the
  second and three on the third. All are fixed except one on the second PR, which assumed that a Restart with new
  settings can change the kind of agent. It can't. The most serious one was in the first PR: messages waiting for the
  old agent were not named after a real failed start. The fixes were tested, but not sent through another code review,
  because each was small and did what the reviewer had asked for. The wording changes at the end did get a code review
  of their own (the same reviewer model, afresh). It found no bug and had two small points. One made a new test
  stricter. The other is the leftover about "the terminal host" above.
- The spec-compliance review checked the first two PRs, then all three together, then each later set of fixes on its
  own. It found that Restart/Replace on marked sessions still replaced a session whose output Farhelm had not finished
  reading. That is why such sessions are now refused, and the later passes found two more ways into the same case, also
  fixed. The other findings were rule texts that said slightly too much or too little, all corrected. The last pass was
  clean. Three things changed after that pass, and I checked them myself instead of repeating the review: one sentence
  in a rule, the error messages listed below, and one new test's name added to a rule's list of tests. No finding needed
  a decision from you.
- The review of on-screen wording could not run where this plan was executed, because the required tool was not signed
  in, so the plan blocked on it once. The landing monitor ran it on its own machine, with the required model, over all
  three PRs, and answered the block with five findings. I took all five, in the words it proposed, so it was not run
  again. Only words changed: what is refused, and what can be tried again, is as it was. The two sentences for
  Restart/Replace on marked sessions needed no change. The five:
  - When Restart can't read the old conversation, the error now starts "Farhelm couldn't read this session's
    conversation history" and no longer mentions an "agent host", which sounded like the machine.
  - Two findings: the reasons that can follow in parentheses are now "the process holding it ended" and "timed out after
    10 seconds".
  - The error for a failed Restart whose undo couldn't be saved is now the single sentence described above. Before, its
    parts were joined in the wrong order.
  - The error for a Restart that can't read the session from Farhelm's database now says "reading this session's saved
    state".
