### What this was about

This is about the sessions Farhelm draws itself, over the agent's own protocol (ACP). Antigravity (ACP) is the only
agent that uses them so far. As such an agent works, it tells Farhelm about each tool call: its title, the files it
touches and its content. When it then asks permission for a call without repeating those details, Farhelm shows you the
ones it already has.

If one detail came in a form Farhelm couldn't read, a negative line number for example, Farhelm ignored the whole
message. The call kept its older details. So an agent could report a harmless command, change it to a dangerous one in a
message with one unreadable detail, and ask permission. You would see the harmless command and allow the dangerous one.

You decided in triage to read each detail on its own and refuse to ask about a call with an unreadable one. Farhelm now
does that. It cancels the request, so the agent hears a refusal, and shows a warning. Once the agent reports the call in
full again, permission requests about it work as usual.

### Things you should know

- A permission request that is itself partly unreadable was already refused, but the warning said it "offered no
  choice". It now says the details can't be shown in full. If the request also came from a conversation you had left,
  the warning says that instead.
- I went slightly beyond the plan: an unreadable call ID counts as an unreadable detail too. The old code refused such a
  permission request, and reading it as having no ID would have let it through. For the same reason, a request that
  names its conversation in an unreadable form counts as being from another conversation.
- If the agent's list of choices has one Farhelm can't read, the whole request is still refused as offering no choice,
  so you never see only some of the choices.
- The tool's drawer now shows whatever could be read. Before, it stayed as it was, or was empty for a new call.
- When Farhelm refuses a request because of the call's earlier details, the warning gives one of two reasons: those
  details "hold what Farhelm cannot show", or Farhelm "did not keep" them. It now stays on the first until the agent
  reports the whole call again. Before, an update with only new content switched it to the second, which was wrong. This
  also applies to calls with an image or anything else Farhelm can't show. The request is refused either way.
- The plan expected no rule text to change, but two rules needed clarifying to match what you decided. The rule on
  permission requests now says that a detail Farhelm can't read never counts as left out (R-2G0T3). The rule on state
  saved across restarts now correctly describes what Farhelm remembers about a call with details it couldn't read or
  show (R-AE47K).
- A session that was running before the update isn't corrected after the fact. If the older version had already ignored
  an unreadable message, that call keeps its older details until the agent reports it again, and a permission request
  can still show them. Farhelm can't repair this, because the older version kept no trace of the message.

### Open questions and possible follow-ups

- One case needs another PR too: a file diff whose old or new text the agent sent as something other than text. Farhelm
  still reads that text as empty or missing and lets you approve the call, so the diff you see can be wrong. The plan
  `acp-diff-non-string-text-reject` (#5959) fixes that and is waiting to land, so I didn't repeat it here. This should
  land after it or together with it.
- One gap remains. If an update's call ID is unreadable, Farhelm can't tell which call it is about and ignores it. If
  the agent then asks permission for that call without repeating its details, you see the older ones. I left this
  because the queued plan `lost-tool-details` already covers it. This PR does refuse a permission request whose own call
  ID is unreadable, which that plan also lists, so its executor will find that part done.

### PRs

- [#5963](https://github.com/scode/farhelm/pull/5963/changes): the fix, two new tests and a changelog entry. It also
  removes the review finding from the queue and archives its triage record.

### Checks

- Run: all 305 tests of the supervisor's code for these sessions, passing (recorder run
  `3cc33459-707c-44ba-9fdb-22ebc8fc8a7a`). Only a comment and the rule, history and changelog text changed afterwards.
  The command was `cargo nextest run -p farhelm-supervisor --lib`, filtered to that code.
- Run: the new tests with parts of the fix taken out. Each time a test failed, as it should:
  - without the refusal itself (recorder run `4040281e-6705-49c8-8504-e1240c837b39`);
  - without the check for an update that brings only an unreadable detail (recorder run
    `eb5f0022-0d97-461c-a5dd-f9841674c6ec`);
  - with an unreadable conversation read as none (recorder run `58341d23-3104-423d-b4a2-ae074c8860f2`);
  - with the old way of choosing the warning's reason (recorder run `f4da267a-9ade-4686-ae53-5340460bef1b`).
- Run, all passing: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format` and `scripts/spec-for check`.
- Reused: none.
- Skipped: a real agent, because the case needs malformed data that a real agent can't be made to send on request. Also
  the rest of the supervisor's tests and the desktop app, helm, browser and installer tests, because the change is
  limited to reading an ACP agent's messages.

### Review gate

- Code review (opus, high): found no way for an unreadable detail to get an unseen action approved. The two cases under
  "Open questions" were there before and are left to their own plans. It had four findings, all fixed. The main one was
  that the warning could give the wrong reason after a partial update. The others were a gap in the tests, a repeated
  test helper and an inaccurate comment.
- Spec-compliance review: the first pass found nothing wrong in the code but asked for the two rule clarifications above
  and an entry in the spec's change history. They were made, then verified by a second review of the changes, which was
  clean. One comment and the changelog's background note were corrected locally afterwards, and the PR link was added.
- User-facing text review: skipped, because no wording was added or edited. Some cases now show a different existing
  warning.
