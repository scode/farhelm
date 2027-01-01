# Show Codex task names above the prompt

## What this was about

When Codex (Farhelm) starts subagents, Farhelm lists up to three of them above the prompt. Each row showed a random
nickname that Codex makes up, so you couldn't tell which one was the review and which one the build. Codex also reports
the task name that the parent agent chose, but Farhelm threw it away once the row appeared. Long names and assignments
were also cut off in these one-line rows, with no way to see the rest.

You had agreed to prefer the task name, leave off the `/root/` that starts every one of them, keep nested names and show
the assignment on hover. That is what this does.

- A row now says `ui/review` for the task `/root/ui/review`, so it stays distinct from `host/review`.
- Without a task name the row falls back to the nickname and role, then to a number such as “Subagent 1”. It switches to
  the task name when Codex reports one.
- Hover over a row to see its whole name and what it was asked to do. Claude (Farhelm) subagents use the same rows, so
  they get the hover too. Their names stay as they are.

## Things you should know

- The new name also appears in the title of a permission request from a subagent, and in the warning after `/clear` that
  work is still going on. A request already on screen keeps the name it came with.
- The hover stays away while a permission request or a question waits, even a question you have put away. The rows sit
  right above those, and the hover could cover what you have to answer. It comes back by itself afterwards.
- Claude's text can include progress that changes every few seconds. An open hover keeps the words it started with, or
  you could never finish reading it. Hover again for the latest.
- Hover shows all that Farhelm has, which isn't always everything the parent wrote. Farhelm keeps at most 256 bytes of a
  name and 256 of a Codex assignment.
- A subagent that is already running when you update Farhelm keeps its old name until Codex next mentions its task name.
  For one that never comes up again, that is until it ends. Nothing that Farhelm saved says what the better name is.
- The protocol and the saved session format are unchanged.

## Open questions and possible follow-ups

**Recommendation for the subagent rows: stop here.** The task name is what the parent agent typed, and hover now shows
what the row cuts off. Two things remain that could still bother you.

- Terse names. The parent agent can pick a terse name like `fb1`. Farhelm shows it as it is, and the assignment beside
  it or on hover usually explains it. A subagent whose assignment Codex doesn't report has only the terse name. Guessing
  a better one would mean reading the subagent's conversation or summarizing it, and you ruled out both. I don't think
  it needs another step.
- Cut-off names. A long nested name still fills the row and pushes the assignment out of view. Hover covers that. If you
  find yourself hovering all the time, the next step would be to shorten the middle of long names. I would only plan
  that after you have used this for a while, since I have only seen made-up names in tests and not real sessions.

The rest of the direct agent effort doesn't depend on this.

**Clippy fails on main.** CI's lint command treats warnings as errors, and the main this was built on already has some,
so a CI run would fail there whatever this plan does. The warnings I saw are in the protocol, supervisor and desktop
code: four types with one very large variant and three lines in tests. None is in a file this plan changes. I left them
alone because they are outside the plan, and each large type needs a choice between changing the code and allowing it. I
recommend one small cleanup PR of its own.

## PRs

- [#7550](https://github.com/scode/farhelm/pull/7550/changes) names Codex subagents by task and adds the hover.

## Checks run, reused and skipped

Run now, on Linux x86-64 with four test slots and no retries:

- 207 tests of the Codex connection and the subagent rows passed on the delivered revision `acf2b087` (run
  82a7edf8-a6c0-4aee-91c0-160975c08447). They cover both orders in which names can arrive, missing and hostile names,
  sessions adopted from an older build, and the hover in a narrow window with the longest texts a row can have.
- Clippy on both changed crates. It has no warning in a file this plan changes.
- Formatting, changelog, TODO, test delay and spec checks passed.

Reused: the 48 tests of the Model, Effort and Permissions strip by the prompt passed in an earlier run of 255 (run
5b230694-5f3d-4a21-aa60-d531eeb98ced). After that I only changed two tests, so the result still holds.

Skipped:

- Screenshot comparison. No reference screenshot shows subagent rows. Only the name in a row changes, not its layout or
  styling.
- Real Codex and Claude sessions. They spend vendor turns, and the plan rules them out. I checked the task name fields
  against the schema that Codex 0.180.0 generates.
- The rest of the test suite. The change stays inside the Codex subagent list and its rows.

```sh
cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E 'test(direct_agent::codex::) | test(pinned_time::)'
cargo clippy --locked -p farhelm-supervisor -p farhelm-gui --all-targets
```

One attempt in between didn't compile because of a missing import in a test, which I fixed.

## Review gate

An independent Opus review found no problem in the code. It asked for two stronger tests, one for a name that arrives
before Codex confirms the subagent and one proving that the hover isn't cut off. Both are in.

The whole-stack spec review was clean at the delivered revision. The rule changes are the ones you approved with the
plan. I skipped the user-facing text review because the change adds no wording of Farhelm's own to the app. The hover
only shows the agent's words.
