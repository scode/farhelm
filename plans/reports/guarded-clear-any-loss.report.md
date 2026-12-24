## What this was about

In a Guarded Antigravity (Farhelm) session in the chat view, `/clear` opens a new conversation, switches it to guarded
mode, sets the model and effort, and then sends the prompts that waited meanwhile. If some of the agent's output is lost
during that setup, the lost part could have said that the agent left guarded mode. So the session is meant to stop with
an error and drop the waiting prompts.

One case still went on: output lost in the moment before Farhelm had handed the next setup step to the agent. A waiting
prompt could then run on a report of guarded mode from before the loss. No real agent is known to have hit this.

You selected the TODO entry that asked to close this case. At planning you confirmed that the session stops there too,
and you approved the new wording of the two rules, one on `/clear` (R-BWGME) and one on guarded mode (R-3CZP5).

It now works that way. Once the new conversation has opened, any lost output before the setup is finished stops the
session. The session shows the same error as in the other cases ("Some of the agent's output was lost while the new
conversation was being set up, so Farhelm could not confirm that it is in guarded mode. No prompts will be sent."), each
waiting prompt is dropped with a warning, and the user restarts the session.

"Lost output" means more output than Farhelm keeps, or one line over 4 MiB that doesn't show that it is only an update.

## Things you should know

- **Unchanged:** if the output is lost before Farhelm has sent the request for the new conversation, `/clear` carries
  on, Guarded or not. If it is lost after that but before the agent has opened the new conversation, the old
  conversation goes on with a warning and gets the waiting prompts. A `/clear` in a session that isn't Guarded still
  waits for a setup step that the agent hadn't received.
- **The switch to guarded mode follows the same rule**, as you agreed. Its answer would have confirmed the mode after
  the loss, so going on would have been safe there. One rule for the whole setup is simpler.
- **A setup step already on its way is not taken back.** The agent may still receive it after the session has stopped.
  Its answer changes nothing, and no prompt follows it.
- **One rare case departs from the plan's criteria.** The plan says that a session whose agent has closed its input
  doesn't fail. If Farhelm's supervisor restarts in the middle of the setup, it can find three things at once: a setup
  step it had saved but not yet sent, an agent that has closed its input, and lost output. The session now stops with
  the lost-output error. Before, it stayed open with a warning that the agent had stopped reading its input. No prompt
  can reach the agent in either case. The code reviewer found this by reading the code, and no test covers it. Execution
  kept it, because the rule text you approved says that a Guarded session fails even when the step hadn't been handed to
  the agent, and preserving the old result would have meant changing how a restarted supervisor treats every kind of
  unsent message. The spec-compliance reviewers weren't told about this case and didn't mention it. I recommend keeping
  it. If you want the old result, ask for a follow-up.
- **[#6068](https://github.com/scode/farhelm/pull/6068/changes) landed just after this work started and isn't in its
  base.** It makes Farhelm cancel permission requests in more cases where a tool call's details may have been lost,
  during `/clear` included. It touches the same source, test and rule files. The two change different behavior and merge
  without a text conflict, but the tests here ran without it.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **A change of mode can still be missed in two situations.** The plan put both out of scope, and execution left them
  alone. I recommend leaving both until an agent is seen to change its mode by itself.
  - While a Guarded session is being set up, by `/clear`, a launch or a restart, one message that Farhelm can't read, or
    one update over 4 MiB, doesn't stop it. The user gets a warning. If that message was the report that the agent left
    guarded mode, the waiting prompts can still be sent. The brief on slash commands and `/clear`
    (`efforts/direct-agent-slash-and-clear.md`) already asks whether an oversized update should stop the session.
  - In a Guarded session that is simply open, lost output, an unreadable message or an oversized update can hide the
    same report, and the session goes on. No TODO entry records this one. The queued review finding that this PR removes
    mentioned the lost-output case in passing.
- **That brief still lists the case fixed here as open and undecided, and says its TODO entry exists.** This PR removes
  the entry. Execution left the brief alone because code plans don't edit briefs. This plan isn't linked to that effort,
  so reviewing it won't update the brief by itself. I recommend leaving it to the effort's next reassessment.

## The PRs

- [#6072](https://github.com/scode/farhelm/pull/6072/changes): the whole change, with its tests, the two rules, a
  history entry and the changelog edit. It also removes the TODO entry and the queued review finding about the same
  case.

The earlier fix that this one completes hasn't been released, so its changelog entry was extended instead of adding a
second one. As you decided, there is no separate release note.

## Checks

Run now:

- The supervisor's tests for chat-view agents,
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent::)'`: all 380 passed (run
  `5b037db3-a808-4f9c-9200-213ccbb462ae`), and all 381 after one more test was added (run
  `df70f74e-3331-4790-8faa-47458feb8d2e`). The PR differs from the second run only in the line breaks of one test's
  comment.
- Six deliberately broken versions of the changed code: the new condition, the check it relies on, and one other place
  that uses the new helper function. The tests caught five, including the one without this fix. The sixth gave up a
  Guarded `/clear` when output was lost before its request for the new conversation had been sent, and no test noticed.
  The added test catches it. These ran outside the test recorder, so they have no run ids.
- `cargo clippy` with warnings as errors, `cargo fmt --check`, the test sleep check, the changelog format check, the
  TODO list check and `python3 -B scripts/spec-for check`: no errors, all on the version in the PR.

Reused: nothing.

Skipped: the end-to-end, helm, app and installer tests. The change is one decision inside the supervisor's handling of
Antigravity, and the tests above exercise it directly. The case of a supervisor that restarts in the middle of a
`/clear` is simulated: no real supervisor was restarted. No test used a real agent, because the plan ruled that out and
lost output can't be produced on demand with one.

## Review gate

- Code review (a fresh Opus reviewer at high effort): nothing serious, two small findings. One was the rare case
  described above, kept as it is. The other was an overlong comment line in a test, fixed. That fix wasn't sent back to
  the reviewer.
- Spec-compliance review (two fresh reviewers, each with half of the rules, on the version in the PR): clean, and
  nothing needed your decision. They didn't consider the rare case described above. Both confirmed that the rule texts
  match the ones you approved word for word. The lead reviewer, who also checked the change as a whole, noted that the
  changelog entry's "at any point" is slightly broad, since a single oversized update during the setup only gives a
  warning. The entry's second paragraph gives the limits, and the plan prescribed the words, so they stayed.
- User-facing text review: skipped, because no wording in the app changed.
