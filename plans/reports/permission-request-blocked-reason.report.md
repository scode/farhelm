## What this was about

In an Antigravity (Farhelm) session, a permission request from the agent waits in a bar above the prompt editor: the
action, one button per answer, and a line naming the keys that answer. Two things about it were misleading.

- While one of Farhelm's own approval dialogs is open, the request takes no answer. The buttons were dimmed and the line
  of keys was blank, but nothing said why, the buttons' hover text still said "Send this answer to the agent", and `y`
  was typed into the prompt.
- Every request ignores answers for its first 0.4 seconds, and for another 0.4 seconds each time it can be answered
  again, so that a key or click meant for something else can't approve anything. During that pause the buttons looked
  ready but did nothing.

You asked for the bar to give the reason in the first case and to look unanswerable in both, for keys to keep typing
meanwhile, and for a look at whether new requests now feel sluggish. You also chose that a request stays dimmed while
you are in another window, or while a menu or dialog has the focus, until 0.4 seconds after you are back.

## Things you should know

- **Under an approval dialog, the line of keys now reads "Answer the approval above first".** Each answer button's hover
  text says the same, and a screen reader reads it out after the answer's own name. Keys such as `y` still type into the
  prompt, as you asked. The line now says why they don't answer.
- **During the 0.4-second pause the buttons are dimmed and the line of keys is blank.** Both come back by themselves
  when the pause ends, without a key press or mouse movement.
- **It is the same while you are in another window, or while a menu or another dialog has the focus**, until 0.4 seconds
  after you are back. Tests check this for another window and for a dialog. A menu that takes the focus goes through the
  same check as a dialog, but has no test of its own.
- **What counts as an answer has not changed**: not the length of the pause, when it starts or starts over, or what a
  key or click is checked against. The bar as a whole now decides how it looks with the same check that decides whether
  the request takes an answer, so those two can't drift apart. A single button can still look ready and do nothing in
  two cases: when it is scrolled partly out of view, and when the agent gave two answers the same internal name. The
  plan leaves both as they were, because the request's other answers still work.
- **How it looks.** I looked at pictures of the bar drawn by the app, in the normal and the compact layout, light and
  dark:
  - Just after a request appears, its buttons are dimmed and the line of keys is an empty line.
  - After the pause, the bar is the same as before this change.
  - Under an approval dialog, the buttons are dimmed and the text stands where the keys were, on one line, also in a
    pane 320 pixels wide.
  - The bar, its buttons and the prompt editor don't move or change size between the three.

  The app's saved reference pictures don't include the dimmed looks. Tests check those instead.
- **I haven't tried how the pause feels in a running app**, only looked at pictures. The pause is as long as it was, and
  its end is a single change of look with nothing moving, so I don't expect new requests to feel slower. See the
  follow-ups below.
- **The key on a dimmed button is now dimmed too.** The buttons name their own key, such as "Alt+1". On a dimmed button
  the key was brighter than the answer's name beside it, which I noticed in the pictures and fixed.
- **Four of the app's reference pictures are now taken 0.4 seconds later.** They show a prompt queued during dictation
  and also a waiting request, so they would have caught it dimmed. The plan planned this for the pictures of a
  permission request, but hadn't foreseen these four. No reference picture changed.
- **One rule sentence differs from the words you confirmed. The behavior is the one you confirmed.** The short version
  of the rule about permission requests was to say that the bar "names no keys while it takes no answer". That isn't
  quite true, because the dimmed buttons still show their own key. It now says "its line of answer keys is blank while
  it takes no answer, except that the line says why while an approval card holds it back" (an approval card is an
  approval dialog). This matches the longer text you confirmed, which is unchanged (R-N40W8).
- **There is no new changelog entry.** Neither the pause for a request you come back to nor the blocking of answers
  under an approval dialog has been released yet, so I edited their changelog draft instead. It now also says that the
  answers stay dimmed until they work.

## Open questions and possible follow-ups

- **Notice whether a new request feels sluggish the next time one comes up.** Left over because pictures can't show it,
  and because a real request needs a real Antigravity turn, which costs vendor usage and which I may only spend when
  asked. If it does feel sluggish, dimming the buttons less strongly during the pause would be a small follow-up. I
  recommend no change until then.

There are no open questions.

## PRs

- [#6073](https://github.com/scode/farhelm/pull/6073/changes): the bar says why it can't be answered under an approval
  dialog, and is dimmed whenever the request takes no answer.

## Checks

Run on Linux and passed. They ran on the final code. The only later edit is the rule sentence described above, which no
test or picture reads.

- The app's tests for these sessions, the terminal and session panes, dictation and the picture tool,
  `cargo nextest run -p farhelm-gui --locked` limited to `direct_agent`, `terminal::set`, `session_pane`, `voice` and
  `goldens`: 1262 passed (run `0da36cec-d430-4f03-ac4a-a54fbaad6670`). They include new tests that the bar looks ready
  only once the pause is over, that a pause which is cut short doesn't end the next one's dimmed look, that nothing
  moves, and that special characters in an answer's name stay harmless when the reason is added to it.
- All 176 reference pictures of Antigravity (Farhelm) sessions,
  `python3 scripts/check-gui-goldens.py --scene 'direct-agent-*'`: no differences (run
  `3b9ec9d1-ac51-4545-a38d-55eef4f3f50b`).
- `cargo clippy` with warnings as errors for the app, `cargo fmt --check` and the test-sleep check.

Run again after the rule sentence was edited, and passed: `scripts/spec-for check` and `scripts/check-agents-md.py`. The
changelog format check and `scripts/todo-picker.py check` passed before it, and their files didn't change.

Failed on purpose, to show that the tests notice a mistake. Each time I broke the bar, ran the 70 tests about it, and
put it back. These ran before the small fixes from the code review, which don't change what they show:

- With the bar's look decided the old way, 12 failed (run `9eeded9f-8a9d-46a9-831d-8b201b803e8b`).
- With three mistakes at once, 15 failed (run `d2bfdf0a-a46e-461e-98ce-71b50230baaf`). The mistakes were: nothing
  redraws the bar when the pause ends, special characters in the answer's name aren't made safe in what a screen reader
  reads out, and two answers with the same internal name block the whole request.
- With the text replacing the line of keys instead of standing in its room, so that the bar can change height, two
  failed (run `1c53deb9-96da-4545-9980-7ff7dcb16795`).

The pictures of the dimmed bar that I looked at come from two runs that are expected to fail, because they compare the
dimmed looks with reference pictures of the ready one: just after a request appears (run
`53605c0e-f744-4ba0-a676-fa61b034eade`) and under an approval dialog (run `be61687e-c6c3-48ab-bc11-925f066e74c5`). Both
show the final code. Two earlier runs like them (runs `d4610acb-5a39-4cd9-8b53-d92a7a025412` and
`4069815d-9fd5-4e9b-bd98-674e3234d4d9`) showed the key that was too bright.

Failed otherwise, all from my own unfinished work, and fixed:

- A build error in a new test, so no test ran (run `d318bdcf-2645-4020-b101-a4088a3a605c`).
- One of 808 tests, in a narrower selection than the final one, because I had written "Allow" where the test's answer is
  called "Allow once" (run `08139585-9243-4174-af2c-1bba21893b21`).
- The four pictures with a queued prompt described above, before I changed when they are taken (run
  `992c38fe-f1b5-48c9-ab68-be5fe4f71717`).

Reused: none.

Skipped: the end-to-end tests, the supervisor's tests and the real agent, because only the app's drawing of this bar
changed.

## Review gate

- **Code review** (Opus, high effort): no defect in the app. It had three small findings, a test that checked less than
  its comment said, a comment with a wrong reason, and an unclear comment. I fixed all three, and a second pass over the
  fixes found nothing.
- **Review against the written rules**: reviewed, then corrected locally (I corrected one rule sentence afterwards, and
  that edit needed no second review, because it only brings the short text in line with the longer one you confirmed).
  It covered the two rules that change, about how the bar behaves (R-N40W8) and how the app draws it (R-K1HWE), and
  confirmed that what counts as an answer is unchanged. Its one finding was that rule sentence, described under "Things
  you should know".
- **Review of the on-screen wording** (Gemini Neon, high effort): it would write "Answer the approval dialog above
  first", since "approval dialog" is the usual term in the app. I kept your confirmed words. I recommend leaving them:
  the dialog is in view just above, and the shorter text leaves more room in a narrow pane. There is nothing for you to
  do unless you prefer the longer text.

### Landing

#### What else landed

This plan landed in the same round as the one that corrects the advice after a refused link click (#6071) and the one
that stops a Guarded `/clear` when output is lost (#6072). The first changes other parts of the same conversation view,
and the second only the supervisor. Neither affects this plan. The only conflict was in `TODO.md`, where each plan
removed its own finished entry.

After the version this plan was built on, main gained the fix for permission requests that could show an outdated
command (#6068), the new wording for agent names (#6069) and the refusals of work overtaken by a configuration import
(#6070). None of them changes how the bar looks or when it takes an answer.

#### The landing's review

One reviewer checked the rebased plan against the specs, read its code and tests for bugs, and looked for clashes with
what else had landed. It found nothing to fix. It followed every way the pause can start, end or be cut short, and found
none where the pause leaves the buttons dimmed for good or makes them look ready too early. One older problem can still
leave them dimmed: if the host refuses your answer, the request can't be answered until you, for example, switch to
another session and back. With this plan the line of keys is blank then as well. That problem is already in the review
feedback queue, and I left it there because it is outside this plan. It worked by reading and ran no tests. The landing
changed no code and no wording.

#### Leftovers

The reviewer noticed two things that I left:

- **A question form still looks ready when it isn't.** During its own first 0.4 seconds, and while an approval dialog is
  open, the Submit button of an open form looks usable but does nothing. This is the same confusion that this plan
  removes for permission requests. The forms had it before. I left it because the plan covers permission requests only,
  and what a form should say is a wording choice. No TODO entry records it. I recommend a small follow-up.
- **The text can name only one of two reasons.** If the connection is lost, or your answer is already on its way, while
  an approval dialog is open, the line still says "Answer the approval above first", although answering it isn't enough
  then. You asked for the text whenever a dialog is open, so I left it.

The executor's follow-up still stands: notice whether a new request feels sluggish the next time one comes up. The
executor left it because pictures can't show it and a real request costs vendor usage. None of these needs a decision
before you approve.

#### Checks

Checks run now, on Linux, on commit 52cd1431, which holds all three of this round's plans, rebased. The code that landed
is the same, though its commits on main have other ids.

- The supervisor's whole library suite, `cargo nextest run -p farhelm-supervisor --lib`; 2269 passed, and the 12 others
  are ignored by design (run 8c015574-b1a7-408e-b534-59fa6f502321).
- The end-to-end tests of Farhelm's own sessions,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^(direct_agents|direct_viewer)::/)'`; 34 reported as passed (run
  7a62a117-d05f-4140-a9a4-4e473b9cc541). One of them, about zsh as the login shell, did nothing, because this machine
  has no zsh.
- The desktop app's whole library suite, `cargo nextest run -p farhelm-gui --lib`; 5170 passed, and the 4 others are
  ignored by design (run 64153694-cf42-4a3c-a501-1abd8f2cb95d).
- The reference pictures, `python3 scripts/check-gui-goldens.py`; all matched (run
  707ca675-62c7-4547-b25d-d2142afeeda2).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plans change.

Reused: the executors' runs with the code broken on purpose, and the reviews of the on-screen wording for the permission
request and link preview plans. The `/clear` plan changes no wording in the app, so it had none. The rebase left the
code and the words of all three plans unchanged. The `/clear` plan's broken-code runs were made without #6068.

Skipped:

- The helm's tests. No plan in this round changes the helm or the messages it exchanges.
- The real Antigravity. A real turn costs vendor usage, and it can't be made to lose output on demand.
- A Mac. The remote `localhost` links that only a Mac previews were tested with the app told it is on one.
- On-demand CI. Landing does not require it.
