## What this was about

Replacing several sessions at once ("bulk Replace") starts a new session for each selected one and deletes the old one.
It must refuse a session whose agent still has a conversation to resume, because deleting the session loses the way back
to that conversation.

For an agent Farhelm runs directly, without a terminal (today only Antigravity (ACP)), that check looked at the agent's
state several times in a row. If the agent named its conversation and then exited around those looks, Farhelm could see
an ended session with nothing to resume, and delete it. The window is a fraction of a second. A code review found it; no
report of it happening is known.

Triage decided to fix this by looking once, and to stop and ask if the change came to more than about 100 lines. It came
to 149 added and 46 removed, so an earlier executor blocked the plan. The landing monitor answered on your behalf: land
it as it is, because the extra lines are tests, comments and one shared way to build a session's row, not a new feature.

Bulk Replace now takes a single look at the agent and decides from that. It makes the same check again right before it
deletes the old session. The session list builds each row from a single look too. That isn't meant to change anything
you see in the list.

## Things you should know

- **Bulk Replace refuses a little more than before.** "Unsaved" here means a conversation the agent named that Farhelm
  hasn't written to its database, so a Restart can't find it later. If an agent has ended and the last conversation it
  named is unsaved, bulk Replace now refuses that session, whether or not the timing was close. You can still replace it
  on its own, which gives up that conversation. One exception stays as it was: an unsaved conversation started by
  `/clear` ends when the agent's host process goes away, so it is not a reason to refuse. The landing monitor accepted
  the stricter refusal for you, and the changelog entry says it.
- **No test reproduces the exact timing.** It would have to make the agent exit between two of the old looks, and there
  is no longer a gap between looks to aim at. The new test covers the state the race leaves behind: an ended agent whose
  conversation is unsaved.
- **`TODO.md` already lists both calls** the landing monitor made for you, the size and the stricter refusal, under
  "Plan decisions to revisit".

## Open questions and possible follow-ups

No decision is needed. Three things are left for other plans or for landing:

- **Bulk Replace can still delete a session that shows a launch error while its agent is still running.** This was so
  before, and it is a different cause from the one this plan fixes. The queued plan `direct-agent-host-loss` covers it.
  That plan also lists, as work to do, two things this change already contains: refusing when the agent's host is gone
  and the conversation is unsaved, and one line of spec bookkeeping. Its executor will find them done.
- **An unsaved conversation can still be lost in one rare case.** If another Farhelm supervisor takes over the agent's
  host process right after the agent names a conversation, and that host then ends, this supervisor forgets the
  conversation without having passed it on. Bulk Replace could then delete that session without a refusal. This existed
  before and needs a change to how Farhelm lets go of a host, so it was left alone here. `direct-agent-host-loss` plans
  exactly that change, so I recommend nothing extra.
- **The plan `direct-agent-failed-before-host-column` has to be fitted together with this one.** It is still in
  progress, and it changes how Farhelm judges a session whose agent never got a host process. Part of that change is in
  code that the session list and bulk Replace no longer go through after this fix. If both land without anyone noticing,
  they merge cleanly, but the list and bulk Replace keep the old judgment for those sessions. It can't be done here
  because that change isn't on `main` yet. The landing monitor should carry it over when it rebases whichever of the two
  lands second.

## The PRs

- [#5967](https://github.com/scode/farhelm/pull/5967/changes): bulk Replace decides from one look at the agent.

## Checks

Run now, on the change moved onto a newer `main`:

- 469 tests, all passing (run `b0b9e636-dbab-4240-b3c6-9fce57331f41`): the supervisor's tests of bulk operations,
  directly run agents, session status and the periodic session update
  (`cargo nextest run --locked -p farhelm-supervisor --lib` with a filter for those four).
- Clippy for the supervisor with warnings as errors, Rust formatting, the test delay check, the changelog format,
  Markdown format and spec tree checks. All pass.

Reused from the earlier executor:

- With the old check put back, the new test fails, as it should (run `6c3ba2da-799f-4f57-ae22-f839e2f6359f`). That was
  before the code review's fixes. They changed how often the agent's state is read, not what bulk Replace refuses.

Skipped: the supervisor's other tests, because they don't touch bulk Replace, directly run agents or a session's status;
and the end-to-end, desktop app, website and installer tests, because nothing in those areas changed.

## Review outcome

- **Code review** (Opus, high effort): no serious findings. All its points were fixed except two: the size, which became
  the question the landing monitor answered, and the rare lost conversation described above.
- **Spec review:** reviewed, then verified via a delta review, which was clean. It added one missing link between the
  code for directly run agents and the rule on bulk actions. No rule text changed. Only the changelog wording changed
  afterwards, which needs no new review.
- **In-app wording review:** skipped, because no user-visible in-app text changed.
