### What this was about

In an Antigravity (ACP) session, Farhelm asks you before the agent runs a command or edits a file. The agent's request
can leave out the command and give only a summary, because it assumes Farhelm already knows about that tool call.

That broke when Farhelm lost some of the agent's output. This happens when an agent writes more than Farhelm keeps while
nothing reads it, for example while the supervisor restarts. The lost part could have changed the command, or started a
new one. Farhelm then showed the older command, or only the summary, and still offered Allow. You could approve
something other than what you saw.

You chose to refuse such requests until Farhelm can tell again what the agent is asking. At planning you also decided
that this must survive a supervisor restart, and that only the agent finishing a turn, or `/clear`, ends it.

### Things you should know

- After lost output, Farhelm shows the tools that were running as cancelled, because it can no longer say how they
  ended. They may still be running. If the agent reports one finished later, its entry shows that.
- Until the agent finishes a turn or you run `/clear`, Farhelm refuses each request about a tool it didn't see start
  after the loss, and a warning says why. A tool the agent starts afterwards can be approved as usual.
- Some harmless requests are refused too, mainly for tools that started before or during the loss. I expect few: in the
  three requests measured from a real Antigravity during planning, the agent reported the tool before asking, and such a
  tool can be approved if it starts after the loss. That is a small sample.
- If you cancel the turn after a loss, the refusals go on into the next turn and stop when the agent finishes that one.
- An update to this version can meet a session whose open turn had already lost output. A request waiting there loses
  its details and can only be refused, and a warning says so. You approved this at planning.
- The same protection applies when output is lost while `/clear` is running and Farhelm then abandons the clear. The
  plan didn't mention this case. I included it because the old conversation then goes on, and the same wrong approval
  was possible.
- The plan called for no release note. I left a short one for the release to consider, because the change is a fix users
  can see.

### Open questions and possible follow-ups

- Two other ways to lose track of a tool call aren't covered yet: an over-long message about a tool, and more tools
  running at once than Farhelm keeps track of. Until they are, a request after either one can still show an older
  command or only a summary, and offer Allow. They are left over because each has its own plan in the queue
  (`acp-overlong-tool-call-guard` and `acp-max-open-tools-eviction-guard`).
- After lost output, a tool's updates can show up under an older tool's entry, so that entry describes the wrong tool.
  It takes an agent that uses one ID for two tools in a row, with the end of the first and the start of the second both
  in the lost output. This was so before this change. No wrong approval can come from it, because Farhelm didn't see the
  second tool start and so refuses requests about it. I left it because Farhelm can't tell this case from the first tool
  still running. I recommend accepting it and recording it as an accepted gap. The alternative is to stop updating any
  entry from before a loss, and then tools that really did finish later would stay shown as cancelled.

### The PRs

- [#6002](https://github.com/scode/farhelm/pull/6002/changes): refuse permission requests Farhelm can't vouch for after
  lost output.

### Checks

Run on the delivered version:

- `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::(acp|checkpoint|runtime)::tests::/)'`: the 300
  tests of the code that speaks the agent's protocol, saves its state and runs its sessions. All passed (run
  `37831ca9-78c5-4f38-916a-ac7dcb2232c7`).
- `cargo fmt --check` and `cargo clippy` with warnings denied for the supervisor, the test-sleep check, the changelog
  format check and the spec tree check, all passing.

Reused, from an earlier version of this change:

- Two runs of the same tests with part of the protection taken out, to prove the tests notice. Each failed one test, as
  it should. Since then only comments, one warning's wording and tests have changed.
  - With the refusals wrongly ending when you cancel a turn: run `802b1c98-f59e-43aa-9c42-1564ccafc0df`.
  - With a loss during `/clear` ignored: run `65f14711-dd94-400a-81ec-879bdbb0cc55`.

Skipped:

- The end-to-end tests of the real program. The change is inside the code that speaks the agent's protocol and saves its
  state. The tests above run that code with Farhelm's real agent-hosting process and a scripted agent, and load every
  saved format.
- A run with a real Antigravity. It can't be made to lose output at a chosen point.

### Review gate

- The code review (opus, high effort) found nothing serious. It raised four small points, all fixed: comments that no
  longer matched the code, and two gaps in the tests.
- The spec-compliance review covered the whole change: reviewed, then corrected locally. It found one summary sentence
  in the permission rule (R-2G0T3) that was looser than the detail you approved about when the refusals end. I brought
  it in line with that detail, and what you approved is unchanged.
- The user-facing text review found one clumsy warning, the one shown after an update for a request that was already
  waiting. I reworded it. It now says Farhelm can no longer show reliable details for that request.
