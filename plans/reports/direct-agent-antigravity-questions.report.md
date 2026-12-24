## What this was about

When Antigravity wants you to choose between options, it has a structured way to ask: a form with a message and a list
of fields. Farhelm never told the agent it could show one, so in an Antigravity (Farhelm) session the agent wrote its
questions as ordinary chat, and you answered by typing something it had to interpret. You asked for the approved
question form instead: one that opens by itself only when you aren't typing, one question at a time, a review, and
compact answers in the history, with plain chat left as it is.

That is what this stack builds. A form takes the place of the prompt, under the conversation. You pick with the arrows,
Space, 1 to 9 or the mouse, and nothing goes out until you press Submit, Decline or Cancel question. A choice with an
optional text field is one screen. Anything longer goes one question at a time and ends in a review that lists exactly
what will be sent. Afterwards one line in the conversation keeps the question and the answer, and opens to show
everything that was asked and offered.

A session with a waiting form shows as Waiting, with the same sounds and phone notifications as an approval request.

## Things you should know

- **It opens by itself only over an empty prompt you have left alone for 0.4 seconds.** In every other case it waits on
  the line above the prompt with an Answer button. Anything you type as a form comes up is still your prompt, whole, and
  puts the form away. This is how you approved it. I mention it because it decides how the feature feels.
- **While a form waits, some things work differently.** Enter in the prompt doesn't send. It keeps your text as a draft
  and says to answer the question first. Queued prompts wait too, and the model and the mode can't be changed. Escape
  and Ctrl+C no longer stop the turn, since that would withdraw a question you only wanted to put aside. A Stop turn
  button does.
- **Only agents started after the update can ask this way.** One that was already running keeps asking in chat until you
  restart it.
- **Forms that seem to ask for a password or an API key are declined before you see them.** A line in the conversation
  says that this happened and why. The check goes by the name of the field, not by the message around it, so it can miss
  one, and it can decline a harmless field with such a name. A form with a text field therefore also says not to enter
  secrets.
- **A form Farhelm can't show as the agent means it is refused whole.** Examples are a kind of field it doesn't know, a
  rule for the answers it can't check, or too many fields. A line in the conversation says why, and the agent is told
  and goes on.
- **If Farhelm loses part of the agent's output, it cancels every waiting form and says so, and the run goes on.** That
  can happen when Farhelm's service on the host was down for so long that some of the saved output is gone, or when one
  message is larger than 4 MiB. The agent may have taken a form back in the part that was lost. The plan also described
  failing the whole run when Farhelm can't be sure which of the forms it holds are still open. With all of them
  cancelled that can't come up, so there is no such case in the code.
- **A form that never reaches Farhelm leaves the agent waiting until you stop the turn.** That is the case when a new
  form was in output that was lost, or when the message that carries it can't be read. No form appears then. A notice
  says that output was lost or couldn't be read, but not that a form was in it. I left this because Farhelm can only
  reply to a form by its number, and here it never got the number.
- **An answer could count for the wrong question if the agent reuses a number.** Each form has a number, and your answer
  carries it. If the agent gives a new form the number of an earlier one before it has read your answer to that one, the
  answer could count for the new form. That would be a fault in the agent. I left it because Farhelm can see that it
  sent the answer, not when the agent has read it. While a form or an approval request is still waiting, Farhelm does
  notice a reused number. It then ends the run with an error instead of risking an answer to the wrong one.
- **What is wrong with an answer is said just above the buttons.** The plan says "in place". Beside the field it could
  be scrolled out of view, and a refused Enter then looked like a dead key. The field itself is marked.
- **Differences from the mockup.** I compared rendered pictures of the real app with it, at two window sizes, in light
  and dark. On purpose: the free text is a field of its own under the options, not an option called "Something else",
  because the agent doesn't say that the two belong together. When both are filled in, both go out, and the form says
  so. No option is tagged as recommended, for the same reason. There is a Stop turn button, a warning about secrets, and
  "Cancel question" where the mockup says "Cancel". Check boxes are drawn as ■ and □, because the terminal font has no
  check mark boxes.
- **The form's options are an exception to a rule.** New lists of options are supposed to reuse one shared part of the
  app. That part is built for lists worked from a text field, so the form draws its own, and the rule now says so.
- **The connection between Farhelm's parts changed, and so did the saved state of these sessions.** As with every such
  change, a host has to be updated together with the helm before the two can talk. A session saved by an earlier version
  opens as before, and can show forms once its agent has been restarted.

## Open questions and possible follow-ups

- **The docs pages about Antigravity (Farhelm) and about the Waiting status name only approval requests.** Left over
  because plans like this one don't edit the docs. There is a note for the next docs refresh.
- **None of this was tried with the real Antigravity, or on a Mac.** The tests replay forms in the shapes recorded in
  the earlier trials, through the real host side of Farhelm and a scripted agent. So it is not shown yet that the real
  agent asks through the form now that Farhelm tells it that it can, or that Farhelm accepts every form it sends. Left
  over because a real turn costs vendor usage and is only done when you ask for it, and because I worked on a Linux
  machine. On a Mac the keyboard, the mouse and input methods could behave differently. The existing real agent tests
  wouldn't settle it, since none of them makes Antigravity ask a question. One option is a short try by hand: in an
  Antigravity (Farhelm) session on your Mac, ask it to ask you a multiple-choice question, then pick, type and submit.
  That costs one or two turns. The other is to add a real agent test for it, which repeats the check after every
  Antigravity upgrade but spends usage each time and doesn't cover the Mac. I recommend the try by hand, and the test
  only if the try shows that the agent's behavior is unsteady.
- **One safety delay exists twice in the code.** The buttons of a form do nothing until it has been in view for 0.4
  seconds, so that a stray key or click can't answer something that has only just appeared. Approval requests have the
  same delay, in code of their own. Both work today. Left over because sharing it means changing approval code that
  works, where a mistake could approve something by accident. The choice is to leave the two copies, which could drift
  apart in a later change, or to join them in a small change of its own. I'd join them, with no hurry.

What this means for the direct agent effort, the sessions where Farhelm draws the conversation itself instead of showing
the agent's terminal: nothing here argues against its direction. The form, the answer checks and the connection's
messages know nothing about Antigravity, so Codex and Claude sessions of this kind could use them by translating their
own question format. That is untested, because neither exists yet.

The effort's brief keeps Codex sessions of this kind out of the queue until you have seen the redesigned conversation as
a whole. Question forms are its last piece, and the others are on main, so once this lands you can. If you like what you
see, I recommend using the next sitting to check the Codex design against the real Codex and then plan its first two
steps as separate plans: which Codex setup is supported, and one complete conversation. I'd leave the richer activity
(Codex's tools, plans, usage, timing and child agents in the conversation) for a later sitting, since its shape depends
on what those two find. Showing an agent's subagents in the conversation should keep waiting, because Antigravity still
doesn't report them. Claude sessions of this kind also need your decision on a risk before anything ships: Farhelm would
drive the user's own signed-in Claude Code, and Anthropic could object to that and suspend the account. The brief
proposes a dialog in which each user accepts the risk. No answer is needed now.

## PRs

- [#6059](https://github.com/scode/farhelm/pull/6059/changes): the messages for forms and answers, the shared checks on
  an answer, and the new saved-state format.
- [#6060](https://github.com/scode/farhelm/pull/6060/changes): the host side: refuses a form it can't show correctly and
  says so, holds the others, sends one answer, and withdraws a form when the turn stops.
- [#6061](https://github.com/scode/farhelm/pull/6061/changes): a waiting form shows as Waiting, holds queued prompts,
  and blocks model and mode changes.
- [#6065](https://github.com/scode/farhelm/pull/6065/changes): the form in the app, and telling the agent that it may
  ask.

## Checks

Run on Linux, and passed. The tests, the pictures and `cargo clippy` ran on the last version before some final edits to
comments. The other checks ran on the final version.

- The desktop app's tests for these sessions, for switching between sessions and tabs, and for kept drafts,
  `cargo nextest run -p farhelm-gui --lib --locked -E 'test(direct_agent) | test(terminal::set) | test(session_pane) | test(drafts) | test(goldens::)'`:
  1274 passed (run `1aab7e25-5e7f-4d33-b38f-f87ac621414b`).
- A render of every reference picture of the desktop app, `python3 scripts/check-gui-goldens.py --update` (run
  `69b171f2-e28e-49e3-b004-a7825262379f`). The 36 pictures of forms are new. No picture that existed before this work
  changed.
- `cargo clippy` with warnings as errors for the app and the messages, `cargo fmt --check`, the test-sleep check,
  `scripts/spec-for check`, the changelog format check and `scripts/todo-picker.py check`.

Reused from earlier versions of this stack:

- The host's tests for these sessions,
  `cargo nextest run -p farhelm-supervisor --lib --locked -E 'test(direct_agent) | test(direct_stream)'`: 497 passed
  (run `a780180e-4179-46ba-9bec-4e25676a8583`). The same tests on the second PR alone: 493 passed (run
  `6857696e-c994-4a81-b634-e4925a1ba373`). After these runs only a rule's text and one test's comment changed there.
  `cargo clippy` for the host ran on the version of the first of these two runs.
- The messages between Farhelm's parts, `cargo nextest run -p farhelm-proto --lib --locked -E 'test(direct_agent)'`: 52
  passed (run `be4344a1-7b5e-4ed9-9767-ffbb2d4c9eaf`). Only comments changed there since.
- The end-to-end tests with a scripted agent (submit, decline, cancel, stop, reconnect, and a restart of the host's
  service while a form waits), `cargo nextest run -p farhelm --test e2e --locked -E 'test(/^direct_agents::/)'`: 34
  reported as passed (run `827bee18-fed0-4420-a2e0-44aa0083c1b3`). One of them, `the_protocol_survives_a_login_zsh`, did
  nothing, because this machine has no zsh. It isn't about forms. This is an older version than the one the host's own
  tests above ran on. After it, only on-screen text, comments, a rule's text and the host's own tests changed on the
  host, and the end-to-end tests check none of that.
- The scripted agent's own tests, `cargo nextest run -p farhelm-fixtures --test fake_acp --locked`: 11 passed (run
  `9fa00126-84ac-48b1-a749-7e43230bd4fc`). It hasn't changed since.
- All tests of the messages between Farhelm's parts, `cargo nextest run -p farhelm-proto --lib --locked`: 410 passed
  (run `8949c43f-0254-4836-b125-c1811ad5502c`). The helm's tests for these sessions,
  `cargo nextest run -p farhelm-helm --lib --locked -E 'test(attention) | test(direct_agent)'`: 15 passed (run
  `6c380fbc-4b6d-47e3-94f0-258c76df33bd`). The tests of the app's connection to the helm,
  `cargo nextest run -p farhelm-helm-client --lib --locked -E 'test(direct_agent)'`: 9 passed (run
  `6d3d456b-0ebe-4468-95eb-b6da8a0bcc51`). After these only comments, rule text and two on-screen texts changed there.

Failed while I was writing it, all fixed. The totals differ because I ran different selections as the work grew:

- Mistakes in tests, most of them new ones, such as a wrong expectation or a wrong setup. In the host's tests: 2 of 466
  (`7f612c5a-c4ad-49c7-a6c4-b6116f22f286`), 1 of 489 (`e0e3ceb1-90df-4f74-891e-78b46f064009`), 8 of 492
  (`73a7c400-ab86-49a0-b4f2-5c86d952e846`), 1 of 492 (`76dab997-46cc-469c-a519-aaebe85a94fc`). In the end-to-end tests:
  2 of 34 (`4a4e2433-9bf2-46f2-a4dc-6791809dfe1d`). In the app's tests: 3 of 47 (`4935743b-7ea0-4029-a8a6-c97c8ef25676`)
  and 1 of 507 (`2ec07ab8-07cc-493a-8b24-474d65f7aae4`).
- Real mistakes in the new form, in the app's tests. Escape left the text field while an input method was still
  composing. Text that an input method had just confirmed was not sent. The first mouse click on a form that had opened
  by itself did nothing. These showed in four runs: 8 of 36 (`d4ef9392-6b1a-4350-a473-8100e6a629ad`, where six of the
  eight were mistakes in the tests), 2 of 38 (`27a8fa86-e05e-4d6f-b1a1-452b81707eec`), 2 of 2
  (`ca7152f5-1174-419d-8580-a5a23fd9d130`) and 1 of 38 (`7bda5699-2b26-4e4e-a449-5bd886d943be`). In a fifth, the text
  above the prompt had 16 pixels less room than before, 5 of 1257 (`10d18196-b645-4b9b-aa21-4c62f167cc93`).

Failed on purpose: to see that the tests notice mistakes, I put bugs into the code, ran the tests and took the bugs out
again. Tests that failed that way: 11, 6, 4 and 1 on the host (runs `627bdaa6-37fa-45ce-8b3d-39a802d53177`,
`57449fca-a8a2-40c9-9d26-6a098dcf6fac`, `67bb01a2-443a-4fce-b1b4-35b3a546b9d3` and
`798871dc-07a9-4145-bae9-03c0f1fea717`), and in the app 8, 2, the tests for the ten bugs of the code review, 4, 2 and 2
(runs `b8c4400d-70f5-4cdf-a327-0479a46e6c3e`, `d7aa7d40-fbe4-41a8-a2f7-7e6a3ea85101`,
`be004d45-f800-40b9-8b73-5d8bc09fd65c` with `221b30a6-449e-4cdd-b652-d2aa1f95069e`,
`9e5e4202-11a3-4c1d-8fd2-48db68112ff6`, `7ca64622-ae20-4e2d-91ed-6df5a782928f` with
`e4730656-a2de-42d3-bb77-7e050aa9204c`, and `cb17abe8-8e4c-4e65-917d-69145a9824e2` with
`76538d8d-e8b1-445f-aea7-26a39390c0b9` and `6eb91598-e222-4dc2-b162-23435bcf6183`). The tests missed two of these
planted bugs at first: one that left the line under the prompt saying that Enter sends while a form waits, and one of
the last two, where a new test was too weak. Both now have a test that fails with the bug.

Not a clean pass: `dprint check` reports six Markdown files as not formatted. It reported the same six before this
change, which doesn't touch them.

Skipped: installer, provisioning and docs site tests, because nothing there changed. A try on a Mac and with the real
Antigravity, for the reasons under the open questions.

## Review gate

Each PR had an independent code review (by an Opus agent) before it was checked against Farhelm's written rules:

- First PR: six findings, all fixed.
- Second PR: two medium and seven lower ones. Seven are fixed. The other two are among the limits described above, the
  unreadable message (part of a medium finding, the rest of which is fixed) and the reused number (a lower one). The
  written rules name both.
- Third PR: six low ones, all fixed.
- Fourth PR: ten, one of them serious. When a second form opened after the first, the keyboard was still on Decline, so
  the next press of Space declined it unread. All ten are fixed. Each has a test, and I checked that the test fails when
  the bug is put back. There was no second code review of these fixes.

**Spec compliance.** Every PR was checked against Farhelm's written rules, and then the whole stack was, in four parts
by four independent reviewers. Nothing was left out, and nothing they found needed your decision. Most of it was rule
text that was unclear or out of date. The one real gap was in coming back to a session whose form waits: Farhelm did not
always decide again whether the form may open, so it could stay closed over an empty prompt. That is fixed.

A second check, of my fixes, found that the new code for this had a bad bug. If you had clicked into a form, went to
another session and came back while Farhelm was about to give an earlier prompt back to you for editing, neither the
form nor the prompt was on screen, and the Answer button did nothing. That is fixed, with a test for each way into it.
Two more reviewers checked the version with those fixes and found only comments to correct, which I did without another
review.

All 28 rule changes that the plan lists are in. Nine rules outside that list needed small follow-on edits, most of them
to name forms next to approval requests. One of them exempts the form's options from a rule that new lists of options
reuse one shared part of the app, because that part is built for lists worked from a text field. The reviews judged all
nine routine.

**Wording.** Gemini 4 Neon reviewed every new text in the app once and made 15 suggestions. I took all of them, some in
my own words. For example, the notices about a form that Farhelm refused are full sentences now.

**Scope.** The plan also asks for a check, before a second round of fixes on the same part, that the work isn't bigger
than it needs to be. I had missed it and ran it late, on the finished stack. It found nothing that shouldn't be there,
and three places where the form's code did the same thing twice. I simplified those before the last two reviewers of the
written rules read the stack, and the app's tests under Checks ran on the result. There was no separate code review of
the simplification. It also suggested sharing one piece with the approval code, which is under the follow-ups above.
