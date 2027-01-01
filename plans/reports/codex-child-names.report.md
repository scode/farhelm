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

### Landing

This was the only plan in the round and it came through the rebase without conflicts or changes. While it was being
built, main gained a larger machine for the release tests (#7545), notes from your latest plan reviews (#7546, #7547,
#7549) and a correction to the rule about what Farhelm may still send after an agent fails to start (#7548). During the
landing it also gained three fixes: clearer guidance when a host changes during Uninstall (#7551), prompt history that
survives a cancelled input-method edit (#7554) and the sleeping-host label beside Restart and Replace (#7555). Two
planning changes landed then too (#7552, #7557).

Two of these come close to this plan. #7548 edits the same rules file and #7554 edits the same part of the desktop app.
I checked everything main gained against this plan, and so did an independent reader. None of it affects the subagent
names or the hover.

Because main had changed a rule in that file, I had the whole change reviewed again for spec compliance by two
independent readers, one for naming and one for the hover. They found nothing to fix and no bugs. The fixes that landed
afterwards change no rule this plan relies on. #7554 edits a file this plan also edits, but it only changes what happens
when you cancel an input-method edit in the prompt. So I didn't repeat that review.

I made one small addition to a test (#7550), which one of those readers suggested. The test checks that the hover stays
away while a question you put away is still waiting, then comes back by itself. The first part could have passed just
because the row had moved away from the pointer, so the test now also confirms that the row is still under it. I found
no fault in the hover, and the app's code is unchanged. I checked this one myself, without another review.

On Linux x86-64, with four test slots and no retries:

- The desktop app's whole library suite, on the revision that landed: all 8,485 tests passed with no runtime skips (run
  `f85053d4-0cf9-4caf-91f2-2b6118543880`, `cargo nextest run --locked -p farhelm-gui --lib`).
- The supervisor's library suite, just before main gained the last three fixes: 3,423 of 3,424 tests passed with no
  runtime skips (run `aef259dd-77f5-4898-8540-399f5fc2e771`, `cargo nextest run --locked -p farhelm-supervisor --lib`).
  I reused this result, because nothing that changed afterwards touches that code.
- Clippy on both changed crates with all targets, on the revision that landed. It gives seven warnings, all already on
  main and none in a file this plan changes. CI's Clippy treats warnings as errors, so it still fails on main because of
  them. The executor left them because they are outside this plan and the large types need a choice between changing the
  code and allowing it. I agree, and its suggestion of one small cleanup PR still stands.

The one failure is `github_checkout_dispatch_paths_preserve_authority_and_require_configuration`, which this plan
doesn't touch. `FLAKES.md` has had it since 2026-12-26 with the same message and a known cause: a stand-in program in
the test exits before Farhelm looks at it. Run alone four more times, it failed twice (runs
`30c3816a-238d-4d52-af14-9143e023d16a` and `fb787a75-1ffc-4f9f-a72d-f0d950dffd7f`) and passed twice (runs
`208471e1-9cbe-4b65-ad8f-9360b5112550` and `92174a1a-6ee9-4a4e-a3b0-0162ebc5ee3a`). It is still open, because fixing it
is separate work from this plan. `TODO.md` already has an entry for it, with a fix that worked when tried, so it needs
no new follow-up.

My first two versions of the added check expected too much. The first assumed the row doesn't move at all when you put a
question away, but it shifts by a few pixels (run `4bccf6f5-6c97-428c-ba26-1a7740b390f0`). The second assumed the row
also stays under the pointer while the pane is dimmed because its host is unavailable. The prompt box is hidden then, so
the row drops out from under the pointer (run `46b4a9b2-45ab-401b-87e3-151df85b3768`). Both were mistakes in my check,
not in the app. The hover still comes back when the pane does, and the test covers that. The check now covers only the
question you put away, and only asks that the row is still under the pointer. It passed in the desktop suite above.

`cargo fmt --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and `dprint check` on the changed
Markdown all passed.

I skipped the screenshot comparison, since no screenshot scene shows subagent rows, and real Codex and Claude sessions,
which the plan rules out. I didn't repeat the user-facing text review, since the landing changed no wording in the app.
