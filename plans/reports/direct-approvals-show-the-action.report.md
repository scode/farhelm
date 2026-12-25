# Approvals and settings in Antigravity (Farhelm) sessions

## What this was about

This concerns sessions where Farhelm talks to the agent through its protocol and draws the conversation itself, shown as
Antigravity (Farhelm). The review queue held twelve problems in how Farhelm reads what the agent says. They fall in four
groups:

- **Approvals that showed less than the agent asked.** After the agent repeated a running step without its details, a
  later question could show a short summary with Allow and no command. Long answers were cut, and only the first 64 were
  shown. A question that was waiting during an update could offer Allow on details an older version had misread.
- **Sessions that waited forever.** One bad character, half an emoji in a diff for example, made a whole message
  unreadable. If it was a question or a reply, the agent or Farhelm waited for an answer that never came.
- **Settings that silently weren't used.** After a launch, Restart or `/clear` that set the model, the effort you chose
  was sometimes never sent. A permission mode change that the agent accepted without naming the mode gave no warning.
- **Starts that should have failed, and steps that never ended.** A Restart could continue in another conversation than
  the one asked for, an agent speaking another protocol version was accepted, and steps could still say they were
  running after the agent had ended.

On 2026-12-24 you decided that every question shows the whole action or says what it can't show, that Farhelm withdraws
a question when it no longer knows what was reported, and that it refuses another protocol version and another
conversation, which reverses your decision of 2026-12-21. You also chose to take Allow away once from questions that
wait during the update, and to distrust what older versions saved about running steps.

The plan did that. Farhelm now cancels a question it can't show whole and says why. It sends the effort, warns about the
mode, fails the two wrong starts with an explanation, and ends the running steps when the agent ends. When a question or
reply arrives damaged, Farhelm warns that it ignored an unreadable message. It can't answer or repair it, so a turn that
waits for it stays stuck until you press Interrupt, which then ends it. A start that waited for the reply fails with an
explanation, and a waiting `/clear` ends.

## Things you should know

- **Honest questions lose Allow once.** A question that waits while Farhelm is updated to this version can only be
  refused, and a warning says why. A new question about a step that was running then is cancelled until the agent
  reports the whole step again. You accepted this cost. Later updates don't do it again.
- **A stray line can now fail a start.** If a wrapper around the agent prints a line that opens like a protocol message,
  such as `{"id": 1},` from a printed list, Farhelm can't tell it from a damaged message. Other lines that open with a
  brace still never fail a start, though, as before, they can make Farhelm cancel later questions about running steps.
  You approved this rule on 2026-12-24.
- **A damaged message is not repaired.** Your decision allowed repairing half an emoji as well. The plan left that out,
  because the approval would then show a character the agent did not write.
- **The state Farhelm saves about a running agent has a new format number, 9.** An older Farhelm can't read it and
  leaves the agent alone, as with every new format.
- **One small step beyond the plan's outline.** A step that the agent reports after its session has already failed is
  now shown as cancelled at once. The code review found that it would otherwise have said it was running.
- No agent has been seen to send most of these messages. The problems came from code review, and the tests use scripted
  agents. No real agent was run.
- **Two agents built this.** The first built and reviewed all seven PRs, then stopped because the review of on-screen
  wording needs a sign-in it didn't have. The landing agent ran that review. The second agent moved the PRs onto the
  current main, applied the wording changes and delivered.
- The plan asked for no highlight in the release notes. The PRs have the usual draft changelog entries. The last one
  extends an entry that is not released yet, about questions waiting during an update, instead of adding a second one.

## Open questions and possible follow-ups

None of these needs an answer now.

- **A session whose agent had ended before the update can keep an old step that says it is running**, until you Restart
  it. Left over because the plan covers what happens when an agent ends, not conversations saved earlier.
- **When the agent lists its settings without saying which effort is active, Farhelm takes the first choice as the
  current one.** If that is the effort you chose, it isn't sent, so the session can still run at another effort. Left
  over because it was so before, and the decisions don't cover it.
- **If more than 256 steps run at once, the oldest ones can still say they are running after the agent ends.** Farhelm
  keeps track of 256. The rule now says so. Left over because the limit is older than this plan, and no agent is known
  to come near it.
- **A step that an older version missed without noticing can't be found after the update.** A question about it is then
  shown like one about a new step, with only what the question itself says. Left over because the saved state holds no
  sign of it.
- **An answer without a name is offered with an empty label.** Left over because no rule says what should happen, and no
  agent is known to send one.
- **A repeated step can look plainer in the chat.** If the repeat doesn't say what kind of step it is, the new row has
  the generic icon. If it holds a field Farhelm can't read, the row shows the older value. Questions about the step are
  not affected: an unreadable field makes Farhelm cancel them. Left over because keeping the icon would need another
  saved field, and the older value affects only the chat, not what you approve.
- **A few older warnings in these conversations still read like fragments**, such as "ignored a message from the agent
  longer than ... MiB", next to the new one that is a full sentence. Left over because the wording review covered only
  the text this plan added, and changing more would have needed another one.
- **The notes on the Farhelm interface (`efforts/direct-agent-experience.md`) still describe two of the gaps fixed
  here**: that Farhelm doesn't check the agent's protocol version, and that it accepts another conversation than the one
  it asked for. Left over because plans leave those notes to their review.

## The PRs

- [#6247](https://github.com/scode/farhelm/pull/6247/changes): running steps end when the agent ends or its session
  fails.
- [#6249](https://github.com/scode/farhelm/pull/6249/changes): a start fails when the agent opens another conversation
  or speaks another protocol version.
- [#6250](https://github.com/scode/farhelm/pull/6250/changes): the effort is sent after a model change, and an
  unconfirmed mode change gives a warning.
- [#6251](https://github.com/scode/farhelm/pull/6251/changes): a question whose answers can't be shown whole is
  cancelled.
- [#6270](https://github.com/scode/farhelm/pull/6270/changes): a step that is reported again keeps its details.
- [#6272](https://github.com/scode/farhelm/pull/6272/changes): Farhelm recovers from a damaged question or reply.
- [#6276](https://github.com/scode/farhelm/pull/6276/changes): questions saved by an older version can only be refused.

## Checks run, reused and skipped

Run on the stack after it was moved onto the current main and the wording changes were in. Only one sentence in a draft
changelog entry changed afterwards.

- The supervisor's tests for these sessions (`cargo nextest run -p farhelm-supervisor -E 'test(direct_agent)'`): 552
  passed, run `f4332f17-ac30-40dd-afd5-2f726b22d9aa`. They include the reload and Restart tests that main gained
  meanwhile.
- The end-to-end tests for these sessions (`cargo nextest run -p farhelm --test e2e`, the `direct_agents` and
  `direct_viewer` tests): 34 passed, run `80638950-f012-4717-9ca7-cc3688ae338f`. One of them, about a login shell
  running zsh, skipped itself because zsh wasn't installed, so that case is untested.
- Clippy on the supervisor, the formatter, the test sleep check and the changelog format check: clean.
- The spec tree check reports five errors. All five come from main: two other plans' files, about dictated speech and
  about finding the conversation at Restart, cite rules that aren't in the spec tree. Left alone because code PRs don't
  edit plan files.

Before the move onto the current main, each fix was also switched off once, to see its new tests fail.

Reused: none.

Skipped:

- Trying it with a real agent. It costs vendor usage, and no shipped agent is known to send most of these messages.
- The desktop app's tests. The app's code didn't change: it shows the new warnings the way it shows the old ones.
- Everything else outside the supervisor's code for these sessions, which didn't change.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found one medium problem, in the first PR: a step
  reported after the session failed said that it was running. All other findings were low: two on the second PR, four on
  the third, one on the fourth, three on the fifth, and five each on the sixth and seventh. All are fixed. The fixes
  were tested, but not sent through another code review.
- The spec-compliance review of each PR found no broken rule. The first, second, third and seventh PR were clean. On the
  fourth, fifth and sixth it found comments and history notes that were wrong or out of date, corrected without
  repeating the review.
- A first spec-compliance review of the whole stack found two texts to correct, and they were corrected. After the move
  onto the current main and the wording changes it was repeated in full and was clean. The changelog sentence changed
  after that and was not reviewed again.
- The review of on-screen wording (Gemini Neon at high effort) was run by the landing agent over the whole stack. It had
  eight findings, all about these new messages, and all eight were taken. One was adjusted: the warning about a waiting
  request that offers no way to refuse now says "This request has no option to refuse" where the reviewer wrote "It
  has", because "it" could be read as Farhelm. Only wording changed: what a request shows, which answers it offers and
  what they do are the same.

### Landing

#### What else landed

Five plans landed together in this round, and this one landed first. After it came `containers-leave-nothing-behind`
(#6234 to #6243, and #6307), `files-arrive-whole` (#6281 to #6290), `template-editor-refuses-bad-values` (#6302 to
#6305) and `direct-transcript-reads-right` (#6246, #6248, #6252, #6269, #6271, #6275, #6278 and #6279). The last one
also changes the Farhelm interface: how replies and edits are drawn. It shortens a long edit in the conversation, but
not in an approval, which still shows the whole action. The other three don't touch what this plan changes.

Main had also gained work since this plan was built, and I read it against this plan:

- **Conversation history after a Restart** (#6258, #6259, #6268, #6273, #6274 and #6277). #6259 keeps the history when a
  Restart interrupts the loading of a conversation. This plan ends the steps that still say they are running. Both
  change the same code, so I merged them by hand in #6247 and #6249. A reviewer went through the possible orders of
  events, and the two fit together in each.
- **Restart and conversations** (#6185, #6188, #6202, #6204, #6220, #6221 and #6231), **closing tabs** (#6257),
  **dictation** (#6180, #6187, #6217 and #6244), **sandbox setup** (#6190, #6194, #6207, #6218, #6233 and #6245), and
  **export and import** (#6260 to #6267). They don't conflict with this plan.

The rest was bookkeeping of plans.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule and nothing that needs a decision from you. One looked for a way
to make you allow something other than what the question shows, and found none.

On their advice I corrected three open review findings that this plan had made partly out of date. One is in #6249, two
are in #6270. The findings stay open.

No on-screen text changed at landing, so the wording review was not repeated for this plan.

#### What changed in the report

- The spec check no longer reports errors. The rules it missed have landed.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's eight follow-ups still stand, with the reasons given in the report. The first is about sessions whose
agent had ended before the update. Both reviewers found it too, and noted that a session whose start had failed before
the update has the same problem: an old step can go on saying it is running until you Restart. I left it because it
touches only conversations saved earlier, and no agent is known to have left such a step.

From the landing's reviewers. I left all of these alone:

- **A question can still go unanswered if it is damaged in an unusual way.** If a damaged message begins like a notice
  from the agent and holds a question further on, Farhelm takes it for a notice. The new warning about an unreadable
  message doesn't appear. You get the older one, "ignored a line of the agent's output that is not a protocol message",
  and only for the first three such lines. The agent waits until you press Interrupt. I left it because the report
  already names this outcome for damaged questions, and no agent is known to send such a message.
- **Many damaged lines give many warnings.** The warning has no limit, as in the text you approved. A program around the
  agent that prints a long list in this form would fill the conversation with warnings. I left it because the approved
  rule says so.
- **A repeated step can lose details in the conversation.** If Farhelm has not kept the step's action, and the agent
  then repeats the step without its details, the step in the conversation loses them. Questions about it are cancelled,
  not shown short. I left it because the code describes it as intended.
- **An agent that gives its protocol version as "1.0" instead of "1" would be refused.** I left it because no agent is
  known to do that.
- **Questions other than approvals that were waiting during the update are still trusted.** You decided about approvals
  only, so I left it.
- **One changelog entry says a little too much.** It says that Farhelm keeps the conversation it had recorded, so you
  can Restart. When a new session was started on a conversation you named, and the agent opened another one, nothing was
  recorded yet and there is no Restart. I left it for the release, where the entries are edited anyway.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit c269710b. Merging gives
the commits new ids. The first full set of checks ran on commit d1b61f48, all five plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: an empty box over the terminal while
a recording uploads, and two refusals with a doubled full stop in the middle. So I ran the lints and the unit tests that
these fixes touch again, on commit f6110a3f. After that only words changed: two refusals about container hosts with the
tests that quote them, a comment, and two open review findings. One test also got a check for doubled full stops. So I
ran the helm's unit tests once more, on c269710b. The end-to-end tests and the reference pictures from before the fixes
still count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On f6110a3f, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On f6110a3f: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5623 passed, and the 19
  others are ignored by design (run c4cf9adc-0e7f-4bc8-9e2c-fe12e1a2237e).
- On commit 3e0188cf, which has all the fixes but not the last change of words: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 14c650ad-258d-470d-a5a3-c6f02d89a315). The second, which starts, updates and ends the
  app, passed (run afe72f47-6705-47b6-88c1-05a91eca3f37).
- On c269710b: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2496 passed, and the 2 others
  are ignored by design (run fce200f4-87f4-4ada-bc57-5f532db02903).
  `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed too.
- On d1b61f48, before the fixes: the same lints passed, and so did
  `cargo clippy --locked -p farhelm --bins -- -D warnings`. The unit tests of the helm, the supervisor (the part of
  Farhelm on each host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5864 passed, and the 15 others are ignored by design (run 884a6a4d-c941-454d-bc5e-1e44f609e5d9).
- On d1b61f48: of the desktop app's unit tests, 5620 passed and 2 failed (run 93128958-bc5a-4785-a4b4-2758c75f952a).
  Both failed because of the empty box, which is described in the notes of `files-arrive-whole`. It is fixed, and both
  pass now.

On a rented cloud machine (Linux on x86_64):

- On d1b61f48: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run c51aedd7-e5c6-4f95-8223-04b40e2a9f52). Two of the 657
  checked nothing. One needs zsh, and the machine had none. The other is about a warning when Podman fails to stop a
  container, and it skipped itself again on f6110a3f (run 2e1ff54c-1903-4c0d-9e6e-90a0293195bb). See the next point.
- **Why that test skipped itself.** Before Farhelm uses systemd, it starts a small throwaway unit, kills it and waits
  until it is gone. If the kill comes before systemd has put the process into the unit, nothing is killed. Farhelm then
  waits 15 seconds and decides that systemd didn't answer in time. I confirmed this on the test worker with a script
  that does the same steps: the unit survived 82 of 100 kills sent as soon as systemd listed it, and none of 100 sent
  once systemd called it active. For a user, a first session could be refused after 15 seconds, and work on the next
  try; I conclude that from the code and haven't seen it happen. It is in main already, and no plan of this round
  touches it. I left it out of these plans for that reason, and will record it in `FLAKES.md` and `TODO.md` after this
  round. On c269710b, on the test worker, the test did run: 5 of 5 times alone (the first is run
  43a40099-45f1-4309-b2b8-ac263a2440d2), and in 2 of 5 runs together with the three others of its group (runs
  ce85036b-99d0-4b85-bed4-2e7931e28250 and b4c0f39b-b2e6-40a2-9e8f-6c7ed12dffd6). It passed each time.
- On f6110a3f: the helm's unit tests; 2496 passed, and the 2 others are ignored by design (run
  a7ce361d-5bc5-41cf-964f-29707587408d).
- On c269710b: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  a2060bae-c517-4b9b-a0db-c35398bea784). So did the helm's 12 tests about forgetting a host (run
  c3839803-85a1-4911-bcbf-46aae207fd73).
- Before the first full set, `cargo check --locked --workspace --all-targets` failed once, because a new test did not
  fit main's version of the code it calls. It passed once that was right.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on d1b61f48; nothing differs (run
  42a51bf5-e676-4218-b700-95d1df1e45a6).
- These passed on c269710b: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the files that the landing changed. In the whole repository, it names
  only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `files-arrive-whole`, whose download mark has
  never been tried on one.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The new cases of `containers-leave-nothing-behind` on a real container host, such as a full disk or a removed host.
  The real Podman test covers the ordinary life of a container, not those.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
