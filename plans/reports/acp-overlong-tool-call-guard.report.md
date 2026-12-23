### What this was about

In an Antigravity (ACP) session, Farhelm asks you before the agent runs a command or edits a file. The agent's request
can leave out the command or the diff and give only a summary, because it assumes Farhelm already knows about that tool
call from earlier messages.

Farhelm doesn't read a message from the agent that is longer than 4 MiB. It drops the message and shows a warning. When
the dropped message was about a tool call, for example an edit that carries the whole of a large file, the next
permission request could show an older command or diff, or only a summary, and still offer Allow. You could approve
something other than what you saw.

At triage you chose to handle this the same way as other lost agent output: Farhelm refuses such requests until it can
tell again what the agent is asking. The protection for lost output landed earlier (#6002). This plan extends it to the
over-long message.

### Things you should know

- This is about over-long updates, the messages in which the agent reports what it is doing. An over-long answer or
  request from the agent was already treated as lost output, and still is: running tools show as cancelled, and a
  request waiting for you is withdrawn. Below, "a dropped message" means an update.
- After a dropped message, Farhelm refuses each request about a tool whose start it didn't see, until the agent finishes
  a turn or you run `/clear`. A warning says why. A tool the agent starts afterwards can be approved as usual.
- Tools that were already running keep running in the transcript. This differs from other lost output, where they are
  shown as cancelled, because here only one message is missing. A request about one of them is refused until the agent
  sends that tool's full details again.
- Farhelm can't tell what the dropped message was about, so any over-long update starts the refusals, including one that
  had nothing to do with a tool. I expect this to be rare, since few updates other than whole-file edits get that long,
  but I have no measurements.
- Some things stay as they were after a dropped message: a request already waiting for you can still be answered,
  pending mode and setting changes go on, and the turn keeps its elapsed time. An over-long message that Antigravity
  replays while a conversation is being reopened still causes only the warning.
- The plan called for no release note. I left a short one for the release to consider, because v0.47.0 shipped with the
  bug and the change is a fix users can see.

### Open questions and possible follow-ups

- The protection doesn't cover a message dropped while `/clear` is running. A later request about the tool call in that
  message can then show an older command, or only a summary, and still offer Allow. That can happen in the old
  conversation, if the agent refuses the clear, or in the new one, if the message arrives while Farhelm is still setting
  its mode, model and effort. Other lost output is covered in both cases. I expect it to be very rare: the message has
  to arrive in the short time a clear takes, and the agent has to be using a tool although no turn is running. I left it
  because the rule you approved for this plan says "a ready session", and widening a rule about permissions is your
  decision. You can accept the gap or have it covered. Covering it is a small change, and such requests would then be
  refused there too until the agent finishes a turn. I recommend covering it. Until then the rule states the exception
  (R-2G0T3).
- A message dropped while the session is starting also causes only the warning, so a later request about a tool call in
  it could show only a summary. For messages replayed from a reopened conversation, that is what you approved. Otherwise
  the agent would have to use a tool before you have asked it for anything in this run. I left it because it is outside
  "a ready session", and I recommend keeping it that way.
- Two other ways to lose track of a tool call aren't covered yet: more tools running at once than Farhelm keeps track
  of, and a damaged message that may have been about a tool. They are left over because each has its own plan in the
  queue (`acp-max-open-tools-eviction-guard` and `lost-tool-details`).

### The PRs

- [#6022](https://github.com/scode/farhelm/pull/6022/changes): refuse permission requests Farhelm can't vouch for after
  it dropped an over-long message.

### Checks

Except for the failed run in the second item, the test runs below used one earlier version of this change. Since then
only comments, the wording of rules, the draft release note and the triage record have changed, so they still cover the
delivered code.

- `cargo nextest run -p farhelm-supervisor --lib`: the whole supervisor library suite. 2197 passed, and the 12 others
  are ignored by design (run `c973c1d6-135c-4005-ada3-07fb925e76e8`).
- An earlier run of the direct agent tests had one failure among 326 (run `a2dbcb85-a5cc-405f-a2a7-8051b904889a`). The
  mistake was in my new test, which looked for the refusal in the wrong place. I fixed the test, and it passes in the
  full run above.
- The new tests and the existing ones for over-long messages, run with one part of the change broken at a time, to prove
  that they notice. Each run failed, as it should:
  - no protection at all: run `d35e8c12-eadc-447a-8161-e5269b4ea22c`;
  - the old command kept for running tools: run `54467704-eca7-4347-b8cb-ed363251417a`;
  - the mark for details that can't be shown kept for running tools: run `bd7c40fd-a4ce-4ab4-b722-757147f79003`;
  - requests about tools Farhelm didn't see start still allowed: run `699cf39f-12c4-4a66-b93f-70d0c894c937`;
  - running tools shown as cancelled: run `961f0084-eb5d-4d62-91f1-c5b6f9213663`;
  - the protection also started by messages replayed when a conversation is reopened: run
    `e3648381-bb0b-4d43-af92-6e357d3203a7`. A first try at this one passed, because it left out the test for that case
    (run `3139a689-17cc-4236-aadf-920aae8eeb90`).
- The runs with something broken came from two builds. In each build the same tests passed with nothing broken (runs
  `8caae96b-7c44-4f95-9fd4-b7b553c67cff` and `9c24eb6e-ce5e-4270-ad01-d5e6b92eac33`).
- `cargo clippy -p farhelm-supervisor --all-targets` with warnings denied, and the test-sleep check: both clean, on that
  same earlier version.

Run on the delivered version, apart from the PR link added to the triage record afterwards: `cargo fmt --check`, the
changelog format check and the spec tree check, all passing.

Not a clean pass: `dprint check` lists six Markdown files. Five of them this change doesn't touch. The sixth is the
archive of triage decisions, where older entries were already listed before this change.

Skipped:

- The end-to-end tests of the real program. The change is one decision inside the code that speaks the agent's protocol.
  One of the new tests sends an over-long message through the code that runs a session, and the others test the decision
  itself.
- A run with a real Antigravity. It costs paid turns, and it can't be made to send a message this long on demand.

### Review gate

- The code review (opus, high effort) found nothing wrong with what the plan asked for. It pointed out the two uncovered
  cases above, during `/clear` and during the start, and a few comments with bad line breaks, which I fixed.
- The spec-compliance review covered the whole change: reviewed, then corrected locally, without a second review because
  only wording changed. It found that the permission rule didn't say what happens to a message dropped while `/clear`
  runs or the session starts. The rule now says that such a message only causes the warning, which is what the code
  does. What you approved is unchanged.
- The user-facing text review was skipped, because this change adds no text. The warning for a refused request came with
  the earlier plan.

### Landing

#### What else landed

This plan landed alone. Five others reached main after the version this plan was built on. One of them,
`direct-agent-host-loss`, changes the same part of the supervisor, the part that runs Antigravity (ACP) sessions. It
fixed three things: model choices lost when an agent's background process died (#6001), sessions that may still be
running when several are replaced at once (#6004), and cleanup after a failed restart (#6010). Those fixes and this plan
work together: the protection survives when Farhelm reconnects to the agent's process, and a new process starts without
it. The rebase had one conflict, in the archive of triage decisions, where both sides had added entries.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how it works together with
what main gained. Neither found a problem in how Farhelm behaves. They pointed out three texts, which I corrected and
verified myself without another review:

- A comment in the code still said that a dropped message only causes a warning.
- So did an older release note draft that isn't released yet. The two drafts would have contradicted each other in the
  same release. What the older one says about over-long updates now covers only those that a Restart replays.
- One phrase in the rule about dropped messages was unclear. Its meaning is unchanged.

They also noticed a small thing that I left. If output is lost and an over-long message is then dropped as well, the
warning for a refused request names only the over-long message. The request is refused either way, and both things
happened, so nothing is misleading enough to change.

The executor's report still stands, except that its test runs were made before the rebase. The suites under Checks ran
on the rebased code. The executor's runs with parts of the change deliberately broken were not repeated.

#### Leftover

All are open points in the executor's report.

- **A message dropped while `/clear` is running still doesn't start the protection.** A later request about the tool in
  that message could then show an older command or only a summary, and still offer Allow. I left it for the executor's
  reason: the rule you approved covers only a session that has finished starting and isn't running a `/clear`, and
  widening a rule about permissions is your decision. I also recommend covering it.
- **A message dropped while the session is starting only causes the warning.** For messages replayed when a conversation
  is reopened, that is what you approved. For any other message, a later request about the tool in it could show only a
  summary and still offer Allow. I left that because it is outside what you approved, and I agree with the executor that
  it can stay that way: it could only happen if the agent used a tool before you had asked it for anything in that run.
- **Two other cases can still lead to a request that shows old or missing details and offers Allow: more tools running
  at once than Farhelm tracks, and a damaged message about a tool.** I left them because each has its own plan in the
  queue (`acp-max-open-tools-eviction-guard` and `lost-tool-details`).

#### Checks

Checks run now, on Linux, on commit d5cc26f1, which is the rebased plan. After it, the landing changed only a comment,
one phrase in a rule and an older release note draft, so these runs cover the code that landed.

- The supervisor library suite, `cargo nextest run -p farhelm-supervisor --lib`: 2214 passed, and the 12 others are
  ignored by design (run a3f157a8-e65a-4ac1-b00e-ae203b38a55d).
- End-to-end tests with real helm and supervisor processes,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^(MODULES)::/)'` with the modules `direct_agents`,
  `restart_with_resume` and `session_lifecycle`: 132 passed (run a71c5986-84cd-412f-b2ec-6995454e8cd3). One of them
  printed `SKIPPED`: this machine has no zsh, so the connection to a remote host whose login shell is zsh was not
  checked.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On the version that landed: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `python3 scripts/check-agents-md.py` passed.

Not a clean pass: `dprint check`, the formatting check, on the changed Markdown files reports only entries that earlier
plans wrote in the archive of triage decisions. Existing records there are not edited, so I left them alone.

Reused, from the landing of `config-bundle-snapshot-cap-invariants` just before this one (commit a884b833): the helm and
protocol library suites (run c5e661fd-b4c9-4609-afe1-5bc848750acf, which also held other suites), the desktop app
library suite (run 9915f72c-ec28-41bb-85ed-088f0ee135c0) and the comparison of the app's scenes with their reference
pictures (run 0b7e6c5b-4094-4858-b0cd-828a540de576). This plan changes none of that code, and nothing else did in
between.

Skipped:

- The other end-to-end tests, the smoke test that drives the real app, and the installer and provisioning tests. This
  plan changes one decision in how the supervisor reads the agent's messages.
- A run with a real Antigravity, which costs paid turns and can't be made to send a message this long on demand.
- On-demand CI. Landing does not require it.
