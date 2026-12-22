## What this was about

When you launch into a new Tensorlake sandbox, Farhelm normally asks first and shows the sandbox's CPU, memory and disk.
The setting "Create Tensorlake sandboxes without asking" turns that question off. A code review pointed out what this
means if the recipe changes at the last moment: say someone raises it from 2 to 64 CPUs just before you press Launch.
Farhelm then creates the larger, more expensive sandbox, although the launcher still showed the smaller one.

In triage you decided that this is what the setting means. Turning it on covers whatever size the recipe has at that
time, and Farhelm doesn't ask again. The product rules didn't say so, which left the finding open to being raised again.

This plan writes your decision down. It changes only spec text; Farhelm behaves as before.

## Things you should know

The rules now say the following:

- With the setting on, a launch that skips the question uses the size the recipe has when Farhelm accepts the launch.
  That is also true if you save a new size after pressing Launch, while the launch waits its turn.
- The same goes for a launch that continues from the question about setting up conversation reporting for an agent.
- The setting covers only your own launches. A launch an agent asks for still needs your Allow on its approval card.
- Farhelm can still ask while the setting is on, for example on the second try after a launch failed. If it asks, the
  size you confirm is binding: if the recipe has changed since, the launch is refused and you are asked again.

The plan had proposed wording for the rules. Some of it didn't match what Farhelm does, so the final text differs. For
example, it said the size is fixed when the launch is sent, but it is fixed a moment later, when Farhelm accepts it. The
decision itself is unchanged.

## Open questions and possible follow-ups

None. The matching decisions about Add host and about showing the size on agents' approval cards have their own plans in
the queue.

## The PRs

- [#5975](https://github.com/scode/farhelm/pull/5975/changes): the rules say what skipping the sandbox question allows.

## Checks

- Run now, all passing: the spec tree check (`python3 -B scripts/spec-for check`) and the Markdown format check
  (`dprint check` on the edited files).
- Reused: none.
- Skipped: all Rust, desktop app, website and installer tests, because only spec text and records changed. There is no
  changelog entry either, because nothing changes for users.

## Review outcome

- **Code review** (Opus, high effort): no serious findings. It compared the new text with the code and made six points,
  mostly places where the text wasn't quite true. All six are fixed.
- **Spec review:** reviewed, then corrected locally. Its one finding was that the text spoke of the setting being on,
  although Farhelm can still ask then. The text now speaks of launches that skip the question.
- **In-app wording review:** skipped, because no text in the app changed.
