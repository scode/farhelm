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
