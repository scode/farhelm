### What this was about

In an Antigravity (Farhelm) session, Farhelm asks you before the agent runs a command or edits a file. The agent's
request can leave out the command or the diff, and Farhelm then fills it in from what the agent said earlier about that
tool. If one of those earlier messages was lost, the request could show an old command, an outdated diff or only a short
title, and still offer Allow.

Earlier plans made Farhelm cancel such requests, with a warning, after lost output, a message over 4 MiB, a message
whose details about a tool were partly unreadable, or more than 256 tools running at once, when Farhelm forgets the
oldest. Two kinds of damaged message were left, and you decided on 2026-12-22 to cover them too:

- a line that starts like one of the agent's messages (with `{`) but is broken. Half of an emoji in a diff is enough to
  make a whole message unreadable;
- a message about a tool that doesn't readably say which tool it means.

Farhelm now treats both like a message over 4 MiB. The cases I know of that still aren't covered are under "Open
questions".

### Things you should know

- After such a message, Farhelm cancels requests about tools that were already running until the agent sends that tool's
  full details again. It cancels requests about tools it hasn't seen start, and ones that name no tool, until the agent
  finishes a turn or you use `/clear`. Tools the agent starts afterwards can be approved as usual. All of this survives
  a supervisor restart.
- Farhelm can't tell what a broken line was about, so any broken line that starts with `{` starts the cancelling,
  including one that had nothing to do with a tool. Lines that start with anything else, such as banners and log lines,
  still don't matter. That includes a message that lost its first character.
- The warning you see for a request about a tool Farhelm hasn't seen start has new words: "the agent asked for
  permission about a tool call whose details may have been in a message that was too large or damaged; the request was
  cancelled". Messages over 4 MiB now get the same words, because Farhelm saves one reason for both. A request about a
  tool that was already running gets the existing warning that Farhelm did not keep its earlier details.
- A message about a tool that doesn't say which one no longer draws a tool in the conversation. You see a dim line
  instead, once for messages that start a tool ("unhandled tool_call without a readable ID") and once for messages that
  update one ("unhandled tool_call_update without a readable ID").
- Your decision also covers a request that gives its own tool in a form Farhelm can't read. An earlier plan already
  cancels those, so this one only adds a test. The plan listed a sentence about it for the rule on permission requests,
  but the rule already says it, so I left the sentence out.
- A permission request already on screen, a pending setting change, the turn and a running `/clear` are not affected.
- The plan has no release note of its own, but asks to extend the draft entry for messages over 4 MiB if that hasn't
  been released yet. It hasn't, so the entry now covers these two kinds as well.

### Open questions and possible follow-ups

- **A damaged message that arrives while `/clear` is running doesn't count.** A later request can then show an older
  command, or only a short title, and still offer Allow. That can happen in the old conversation, if the clear fails, or
  in the new one, if the message arrives while Farhelm is still setting its mode, model and effort. Two earlier causes
  have the same gap: messages over 4 MiB, and a tool forgotten because more than 256 were running. The reports on
  `acp-overlong-tool-call-guard` and `acp-max-open-tools-eviction-guard` recommend covering it. I left it because the
  wording you approved for this plan says "in a ready session", which the rule already takes to exclude a running
  `/clear`, and widening a rule about permissions is your decision. You can accept the gap, or have all three causes
  covered in one small plan, at the price of a few more cancelled requests right after a `/clear`. I recommend covering
  them together.
- **A damaged message that arrives while a session is starting doesn't count either.** For messages replayed when a
  conversation is reopened, that is what you approved. Otherwise the agent would have to use a tool before you have
  asked it for anything. The report on `acp-overlong-tool-call-guard` recommends keeping it that way for messages over 4
  MiB, and I recommend the same here.
- **An update that names a tool Farhelm never saw start is still ignored,** even when its other details can't be read. A
  later request about that tool then shows only what the request itself says. You approved this as an accepted gap, and
  the rule now states it (R-2G0T3). It needs nothing further.
- **A tool update sent in the form of a request is still ignored without any cancelling.** An agent that adds a request
  number to its updates would trigger this, and a later permission request could then show old or missing details and
  still offer Allow. The protocol says updates carry none, and I know of no agent that does it. I left it because the
  plan excludes messages that can be read but aren't in a usable form. I don't recommend a follow-up unless such an
  agent turns up.

### The PRs

- [#6035](https://github.com/scode/farhelm/pull/6035/changes): cancel permission requests after a damaged message that
  may have been about a tool.

### Checks

Run now, on Linux, and passed:

- The supervisor's direct agent tests,
  `cargo nextest run -p farhelm-supervisor --lib --locked -E 'test(direct_agent::)'`: 341 passed (run
  `7d6e4086-5831-4df4-bf7b-decf9e08dc6e`). This is the delivered code. The version before the code review passed too,
  with the same 341 tests, because what I added after the review went into one of them (run
  `350ecd5e-13ee-42dc-8074-05faf4fc8534`).
- `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings`, `cargo fmt --check`, the test-sleep check,
  `scripts/spec-for check`, the changelog format check and `scripts/todo-picker.py check`, all on the delivered code.

Failed, with the cause found and fixed:

- The first run of the same tests had five failures among 341 (run `325a8f69-e245-49ec-8f2f-4273a188bc2a`). All five
  were in the tests. One still expected the old warning. One new test looked at the wrong tool. Three older tests cut a
  saved half-written message short with a line break, which now counts as a damaged message, so I made them finish it
  the way an agent would. I made the same correction in two tests that still passed.

Failed on purpose:

- To check that the plan's five new tests catch the problem, I ran them against two deliberately broken copies of the
  version before the code review. In the first, broken lines didn't count but banners did, messages counted in every
  phase of a session, a message without a tool ID still drew a tool, and a request with an unreadable tool ID counted as
  naming none. All five new tests failed (run `6d8c04ba-6821-4c34-af67-c1de75f4bfe5`). In the second, only the limit to
  a ready session was removed, and the two tests about that limit failed, one of them older than this plan (run
  `28b49c53-ea06-468e-a17f-3dd3b7503c3d`). Both are as expected.

Not a clean pass: `dprint check` lists six Markdown files. All six were listed before this change, which doesn't touch
them.

Reused: nothing.

Skipped: the app, helm, installer and end-to-end tests, because the change is inside the supervisor's handling of one
agent's messages and changes neither the format of what the supervisor sends the app nor any saved format. No test ran
against the real Antigravity, because it can't be made to send a damaged message on demand and each try costs paid
turns.

### Review gate

- The code review (a fresh Opus reviewer at high effort) found no bug and nothing wrong with the design. It raised three
  small points. I corrected a sentence in the draft release note, and I extended one of the new tests to show that a
  broken line still counts after Farhelm has stopped showing notices about unusable lines, which it does after three.
  The third is a TODO entry, about giving prompts IDs, that still refers to "the two direct agent entries above", which
  are both gone now. I left it because the plan for that entry (`direct-agent-prompt-ids`, finished but not landed)
  removes the whole entry.
- The spec-compliance review covered the whole change and found it clean at the delivered version. It noted that the
  rule now says outright that these messages don't count while a `/clear` is running, which your approved wording left
  to "in a ready session". Messages over 4 MiB already work that way.
- The user-facing text review (Gemini 4 Neon, high) covered the new warning and the two dim lines, and found nothing to
  change.

### Landing

#### What else landed

This plan landed alone. These changes reached main after the version it was built on:

- `direct-agent-prompt-ids` (#6026, #6028), which gives an ID to every prompt you send to an agent whose conversation
  Farhelm draws itself, such as Antigravity (Farhelm). It changes the same parts of the supervisor, but not permission
  requests. This plan's tests pass on top of it.
- `acp-raw-input-meta-spec-rationale` (#6033), which explains in the rule on permission requests why Farhelm leaves out
  an agent's private fields. This plan changes the summary of the same rule (R-2G0T3), so I kept both wordings.
- A fix for stopping marked sessions and suspending their host (#5994), planning documents (#6034), and new follow-up
  entries in `TODO.md` (#6036). None of them has anything to do with this plan.

#### The landing's review

One reviewer checked the rebased change against the specs, for bugs, and for how it works together with the changes
above, except #6036, which came later and only adds entries to `TODO.md`. It found nothing to fix.

The rebase had three text conflicts: the rule's summary, the history of the rules, where I kept both entries, and
`TODO.md`. This plan's entry was the last one under a short introduction to a list of improvements, so I removed the
introduction too. The landing changed no code and no text in the app, so no wording review was needed.

Two things in the executor's report are out of date. The report says the plan about prompt IDs has not landed, and that
its TODO entry still mentions two entries that are gone. That plan has landed since, and its TODO entry was removed. The
report's test runs were made before the rebase, and it skipped the end-to-end tests. The suites under Checks ran on the
rebased code, and include the end-to-end tests of this kind of agent. The executor's runs with the protection
deliberately broken were not repeated.

#### Leftover

The executor left four points open in its report, and all four still stand. Only the first asks for a decision.

- **The protection doesn't start while `/clear` is running.** If a damaged message about a tool arrives in that short
  time, a later request can show an older command, or only a short title, and still offer Allow. A message over 4 MiB
  and a tool Farhelm forgot because more than 256 were running have the same gap. I left it for the executor's reason:
  the wording you approved for this plan says "in a ready session", which the rule already takes to exclude a running
  `/clear`, and widening a rule about permissions is your decision. Covering it would cancel a few more requests right
  after a `/clear`. The executor recommends covering all three in one small plan, and so do I. You have since approved
  the reports about the other two (`acp-overlong-tool-call-guard` and `acp-max-open-tools-eviction-guard`) without
  asking for that. If that means you accept the gap, this needs nothing.
- **A damaged message while a session is starting doesn't count either.** You approved that for old messages replayed
  when a conversation is reopened. The executor recommends keeping it that way for the rest of the start too, because
  the agent would have to use a tool before you have asked it for anything. I agree.
- **An update about a tool that Farhelm never saw start is still ignored.** A later request about that tool then shows
  only what the request itself says. You approved this gap, and the rule now states it. It needs nothing further.
- **A tool update that carries a request number is still ignored without any cancelling.** A later request could then
  show old or missing details and still offer Allow. The executor left it because the plan excludes messages that can be
  read but aren't in a usable form. The executor knows of no agent that sends such updates. I agree that it needs no
  follow-up unless such an agent turns up.

#### Checks

Checks run now, on Linux, on commit 127a1c79, which is the rebased plan. Before landing I rebased it once more, onto new
follow-up entries in `TODO.md` and your approvals of earlier plans. That left this plan's own change as it was, and I
ran the checks that read `TODO.md` and the specs again.

- The supervisor's whole library suite, `cargo nextest run -p farhelm-supervisor --lib`; 2230 passed, and the 12 others
  are ignored by design (run 3ef7ba89-550f-4c57-909f-b1b74ba5abd6).
- The end-to-end tests of agents that Farhelm draws itself,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/)'`; 30 passed, one of which skipped itself
  because this machine has no zsh, so starting such an agent under a zsh login shell went unchecked (run
  91584bdd-5a52-4027-b76c-1a05ab2a571e).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`
  and `dprint check` (Markdown formatting) on the documents this plan changes passed.

Reused: none.

Skipped:

- The app and helm suites, the reference pictures and the smoke test. The change is inside the supervisor's handling of
  one agent's messages and changes neither the format of what the supervisor sends the app nor any saved format. The new
  wording reaches the app as ordinary notice text.
- A test with the real Antigravity. It can't be made to send a damaged message on demand.
- A Mac. The plan adds nothing that runs only there.
- On-demand CI. Landing does not require it.
