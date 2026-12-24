## What this was about

In an Antigravity (Farhelm) session, a permission request often leaves out the command or diff it is about. Farhelm then
fills it in from what the agent said earlier about that tool call ("tool" below means one such call). If one of those
earlier messages was lost, you could be shown an outdated command and be offered Allow. So Farhelm cancels such a
request instead and shows a warning.

Three kinds of loss only led to that while the session was ready:

- a message Farhelm can't use, because it can't be read or doesn't say which tool it is about;
- a message over 4 MiB that asks for no answer, such as an update about a tool;
- a running tool that Farhelm forgot because more than 256 ran at once.

While `/clear` was running, or while a session was starting or resuming, they were ignored. The clearest way to be hurt
by that was a `/clear` that failed: the old conversation went on, and the next request could show an old command.

You agreed to the product council's decision to close this for all three, as long as the fix stayed small, and asked for
it to come back to you otherwise. It stayed small. One check of "is this a live conversation" replaces two checks of "is
the session ready", and nothing new is saved.

## Things you should know

- **All three now count from the moment a conversation is being opened or resumed until the agent's process ends**, also
  while the model and mode are being set and while `/clear` runs. When one happens, Farhelm cancels requests about tools
  whose details it may have missed. That lasts until the agent finishes a turn, or until `/clear` opens a new
  conversation. Requests about tools the agent starts after the loss work as usual. If the session fails to start,
  losses no longer count, because Farhelm cancels every request then anyway.
- **Old messages replayed on resume still don't count.** Farhelm first asks the agent to resume without its history. If
  the agent can't, it sends the whole history again, and one huge or broken message in it would otherwise cancel
  requests in the first turn after every restart. This can't bring the old problem back. When the replay is over,
  Farhelm forgets every tool in it, so nothing said there can fill in a later request.
- **Text printed before the agent answers for the first time doesn't count either**, such as a banner from the login
  shell. A line of it that starts with a `{` looks to Farhelm like a broken message from the agent.
- **If `/clear` succeeds, a loss from before the new conversation opened is forgotten.** A loss while the new
  conversation is being set up counts for that conversation, until its first turn is finished.
- **Sometimes a request will be cancelled that would have been fine.** A message Farhelm can't read may have had nothing
  to do with tools, but it can't tell. If that happens while a session starts, requests in the first turn can be
  cancelled for it. The same goes for a loss while Farhelm tries to resume without the history: it still counts when
  that fails and the history is replayed after all. Both are on the safe side.
- **The warning has the words you confirmed.** It now says: "the agent asked for permission about a tool call whose
  details may have been in a message that Farhelm had to ignore; the request was cancelled". It appears for the first
  two kinds of loss. When Farhelm forgot a tool because more than 256 ran at once, the warning says that instead, and
  its words are unchanged.
- **There is no new changelog entry.** The protection for a ready session came with earlier fixes that haven't been
  released yet, so I edited their changelog drafts instead.

## Open questions and possible follow-ups

- **The effort brief on slash commands and `/clear` still lists this problem as open**, and it points at the TODO entry
  that this work removes (`efforts/direct-agent-slash-and-clear.md`). Left over because briefs are only changed when a
  plan is reviewed with you. I recommend correcting it at that review. It costs a few lines and changes no direction.

There are no open questions.

## PRs

- [#6068](https://github.com/scode/farhelm/pull/6068/changes): the three kinds of loss count in every live conversation,
  and the warning has its new words.

## Checks

Run on Linux, on the final version, and passed:

- The supervisor's tests for these sessions,
  `cargo nextest run -p farhelm-supervisor --lib --locked -E 'test(direct_agent)'`: 463 passed (run
  `201e8265-d959-45a3-b989-36c7554dfe29`). They include new tests for each of the three losses: during a `/clear` that
  fails and one that succeeds, while a session starts, resumes and is set up, before the agent has answered for the
  first time, and after a failed start. The older tests cover a ready session.
- `cargo clippy` with warnings as errors for the supervisor, `cargo fmt --check`, the test-sleep check,
  `scripts/spec-for check`, the changelog format check, `scripts/todo-picker.py check` and `scripts/check-agents-md.py`.

Failed on purpose, to show that the tests notice a mistake. Each time I changed the new check, ran the six tests about
it, and put it back. They ran while I was making the two fixes from the code review, which don't change what they show:

- With the old behavior, three tests failed (run `923698c6-bb4a-4aa0-aaf3-53509f784541`).
- With replayed history counting too, three failed (run `cf1b2dc5-a6f1-44bb-960a-fd3c1f365483`).
- With losses counting before a conversation is opened and after a failed start too, one failed (run
  `1c6f56cc-47ff-4de5-b9e8-3f62e74369dd`).

Failed otherwise:

- One of the 463 supervisor tests, in an earlier run (run `4345edc7-061d-4aa6-8a16-a9555aa028a2`).
  `a_flooding_agent_is_read_again_once_it_reads_its_input` has an agent send 6000 requests at once, and gave up after 30
  seconds while the replies were still going out. Other work was loading the machine heavily, which is the likely cause,
  but I haven't proven it. This change doesn't touch that part. The test passed in the final run and three more times on
  its own on the final version, in 9 to 15 seconds (runs `d59c08b9-d61a-4936-b0c6-9b08e50b7543`,
  `35cbf03c-1354-4930-832a-fa91fe3e4c9b` and `15371210-bec1-4b8b-b850-54e2543432d9`). I didn't record it as a flaky
  test, since the repository's rules ask for more than one failure under load.

Reused: none.

Skipped: the end-to-end tests, the app's tests and the real agent. The app's code and the messages between Farhelm's
parts didn't change, and the supervisor's tests cover the new check in each of the states listed above. A real
Antigravity turn costs vendor usage and can't be made to lose a message on demand.

## Review gate

- **Code review** (Opus, high effort): no defect. It had two small remarks, and I fixed both. A comment gave a wrong
  reason, and one test covered two of the three losses where it could cover all of them. The fixes touched only that
  comment and that test, and got no second code review.
- **Review against the written rules**: reviewed clean at the final version. It covered the one rule that changes, about
  what a permission request may show (R-2G0T3). The new text is the one approved in the plan.
- **Review of the on-screen wording** (Gemini Neon, high effort): it found the new phrase ("in a message that Farhelm
  had to ignore") plain and accurate, and would rewrite the whole warning: "Farhelm cancelled the agent's permission
  request because the tool call's details may have been in a message it had to ignore". I kept your confirmed words, as
  the plan says. All warnings about a cancelled request share the sentence around that phrase, so taking the suggestion
  would mean rewording all of them. I recommend leaving it.

### Landing

#### What else landed

This plan landed alone. The Antigravity question forms (#6059, #6060, #6061, #6065) reached main after the version it
was built on, and they changed the same part of Farhelm. The two don't affect each other: a lost message leads to
cancelled permission requests, as this plan says, and a waiting question form follows rules of its own. The landing's
reviewer checked this for a form that is waiting, taken back or refused, and for a stop or a `/clear` while one is open,
and found no problem.

The only conflict was in `TODO.md`, where each plan had removed its own finished entry. Both are gone now. The other
changes that reached main since then are six new plans (#6066) and a cleanup of `TODO.md` (#6062).

#### The landing's review

One reviewer checked the rebased plan against the specs, read its code and tests for bugs, and looked for clashes with
what had reached main. It found nothing to fix. It worked by reading and ran no tests. The landing changed no code and
no wording in the app.

#### Leftovers

Neither of these needs a decision before you approve.

- **One narrow case can still show too little.** While `/clear` waits for the agent to open the new conversation, the
  agent could already report a tool that belongs to it, in a message that Farhelm has to ignore. Farhelm then forgets
  that loss when the new conversation opens. If a later request about that tool gives only a title, you see just the
  title and are offered Allow. It was like this before the plan too. I left it because the rule you approved says that a
  loss from before the new conversation opens is forgotten, and because the reviewer knows of no agent that reports a
  tool that early.

The executor's open point still stands: the effort brief on slash commands and `/clear` still calls this problem open. I
left it for the executor's reason, that briefs only change when you review a plan.

#### Checks

Checks run now, on Linux, on commit 8f37da38, which is the rebased plan. This is what landed.

- The supervisor's whole library suite, `cargo nextest run -p farhelm-supervisor --lib`; 2267 passed, and the 12 others
  are ignored by design (run a032a3aa-39e5-4a2e-a6d4-00dcd292d1d6). It includes the plan's new tests, the tests for
  question forms, and the test with 6000 requests that failed once for the executor.
- The end-to-end tests of Farhelm's own sessions,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^(direct_agents|direct_viewer)::/)'`; 34 reported as passed (run
  6f8b0b83-d34a-4673-adc6-5effa4bee50c). One of them, about zsh as the login shell, did nothing, because this machine
  has no zsh.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`
  and `dprint check` (Markdown formatting) on the documents this plan changes passed.

Reused: the executor's three runs with a mistake put in on purpose, and its review of the wording. The rebase left the
plan's code and the warning's words unchanged. The question forms changed other parts of the same code since, but not
this protection.

Skipped:

- The tests of the desktop app and the helm. The plan changes neither, nor the messages between them.
- The real Antigravity. It can't be made to lose a message on demand, and a real turn costs vendor usage.
- On-demand CI. Landing does not require it.
