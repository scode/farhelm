## What this was about

After you send a prompt to a directly integrated agent (Antigravity (ACP) today), the app has to learn what became of
it. It did that by looking for the prompt's words in what the host sent back, and a refusal named no prompt at all. So:

- a prompt lost with the connection could pass for an earlier one with the same words and vanish without a note;
- a prompt the host refused, for example because its queue was full, could stay on `sending…` until you sent another or
  the app reconnected, with its text out of reach and Escape often dead;
- an identical prompt from another window could settle yours.

You asked for an ID on each prompt, named in the host's answers and history. On 2026-12-22 you also approved what the
app says after a Restart about a prompt it can't account for.

What changed:

- **Each prompt sent from the app now carries an ID.** The host returns it with the queued prompt and in the transcript,
  keeps it across a supervisor restart, and never passes it to the agent. The app goes by the ID alone.
- **A refused prompt comes back at once.** It goes into the editor if that is empty. Otherwise a note names it and the
  prompt history has it. The host's reason is in the transcript. If several are refused while the agent is still
  running, the note accounts for all of them.
- **Refusing a later prompt never hands back an earlier one**, which may have run.
- **After a Restart the note says "The agent restarted before confirming this prompt"**, names the first one and counts
  the others. All of them are in the prompt history. A prompt already known not to have been sent keeps the old words,
  "The agent restarted, so this prompt wasn't sent".
- **An ordinary warning no longer ends the activity line's `Sending`.**

## Things you should know

- **Hosts have to be updated together with the app.** The protocol version goes up, since the app relies on getting the
  ID back. Until a host is updated, the app shows it as needing an update. Agents that are running keep running, with
  their queued prompts.
- **What stays uncertain, as you accepted:**
  - If the connection drops before a prompt is confirmed, and its row has been trimmed from a long transcript or wiped
    by `/clear` in another window by the time the app is back, the app hands it back as not received. Sending it again
    would run it twice. This was so before.
  - After a Restart, a prompt the old run did get can be reported as unconfirmed, because the new run's transcript may
    lack its ID. The app could sometimes recognise such a prompt by its words before, and no longer does. Sending it
    again could run it twice.
  - A prompt queued before the update has no ID. If the connection drops while you take it back with Escape, a note
    names it as unconfirmed, even if it is still queued.
- **A flood of refusals still has a gap.** The host keeps 16 refusals waiting for a window and drops the rest. A prompt
  whose refusal was dropped stays on `sending…` until the host takes a later prompt from the same window or the app
  reconnects. If it was meant for the queue, Escape does nothing meanwhile. Ctrl+C still interrupts. The plan kept the
  limit, since the next prompt the host takes clears it up.
- **Execution added one thing to the words you approved.** When the prompts the Restart note speaks of had files, it now
  says how many to attach again, for example "The agent restarted before confirming this prompt (re-attach its 1
  file):". The prompt history keeps only text, so Up would otherwise bring back the prompt without its files and not say
  so. The notes about refused, taken-back and cut-off prompts already say it. Without files the words are exactly yours.
- **The landing has one check to repeat.** The ID extends the newest saved format of a running agent (format 7) in
  place, because no release has that format yet. That was still so for all 195 tags, up to `v0.48.0-rc.11`, just before
  delivery. If a release made before the landing contains it, the ID needs a format number of its own. The first PR's
  description says how to check.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **A long prompt can hide the count.** The Restart note quotes the prompt's first line, then says how many more are in
  the prompt history, and is cut off after two lines. If the first line is long, the count isn't visible. The notes for
  prompts that couldn't go back into the editor because you were already typing had this before, and the Restart note
  now has it too. The code review found it by reading, and it wasn't tried on screen. Execution left it because the fix
  is a choice of layout. I recommend putting the count before the quoted prompt, in a small follow-up.
- **When the agent ends, only the first unsent prompt is named.** If several were on their way, the others are neither
  counted nor kept in the prompt history. This was so before, and the plan put it out of scope. I recommend a small
  follow-up that counts them, as the Restart note now does.
- **An existing race on reconnect remains.** A prompt still arriving on the old connection while the app reconnects can
  be accepted after the app was told it hadn't arrived. It then comes back to the editor although it runs, and sending
  it again would run it twice. The plan found this by reading and put it out of scope, since it needs a change to how
  the host attaches a window or to what the app remembers. I recommend leaving it until someone sees it happen.
- **Two review queue items about closed sessions stay open, narrowed to what is left.** Both are about notes shown after
  the agent has exited, when there is no editor any more. I recommend leaving both to normal triage.
  - You press Escape to take back a queued prompt, the connection drops, and the agent has exited by the time the app is
    back. The note can then tell you to attach files again although there is no editor, or not mention the prompt at all
    if another one was on its way. It now needs a trimmed transcript or a prompt queued before the update. The plan
    asked only to narrow this item (`trailing-closed-run-cutoff-retraction-maybe-sent`).
  - A note naming a refused or taken-back prompt can still say to press Up. The plan didn't cover this. Execution made
    the count in that note drop the hint, but left the note's own words, because what they should say on a closed
    session, about files too, is a wording choice (`trailing-closed-direct-agent-named-unsent-up-hint`).
- The plan also left four related review queue items alone, because IDs don't fix them. They stay queued.

## The PRs

- [#6026](https://github.com/scode/farhelm/pull/6026/changes): puts the ID on each prompt and in the host's answers,
  queue and saved state. The app doesn't use it yet.
- [#6028](https://github.com/scode/farhelm/pull/6028/changes): the app settles prompts by their ID, with the new Restart
  note. It also removes the TODO entry and four review queue items this fixes.

## Checks

Run now:

- First PR: the protocol, helm client, supervisor direct agent and helm needs-attention tests passed (run
  `0b8b73e4-0670-4aec-8541-bab069575044`). The review fixes after that touched only comments and test helpers of those
  parts, so the results still apply. The supervisor's direct agent tests ran again anyway (441 passed, run
  `63457fbc-299c-4b72-bd06-983a1d14e057`). The end-to-end direct agent tests passed on the PR as pushed (30, run
  `59d207f9-26c5-457c-9a51-4a238748498a`). One of the 30, which starts the agent from a zsh login shell, skipped its
  check because the test machine has no zsh.
- Second PR, on the code as delivered: the app's tests for direct agents and for sessions kept open in the background
  passed (838, run `a0c6273a-ac73-4497-8a36-6c504cd1ed24`), and its direct agent golden images are unchanged (run
  `f1c55885-323b-4bf4-b68d-3269352f6ae0`, after which only tests changed).
- Deliberately broken versions of the code: 13 of the first PR's host and protocol code, all caught by its tests, and 33
  of the app's. The app's tests missed three of those at first: two ways to lose a prompt from a note's count, and
  leaving the ID out when checking whether a prompt fits the host's queue. The tests now catch all 33. The code itself
  was right each time.
- On the delivered stack, `cargo clippy` with warnings as errors over all targets, `cargo fmt --check`, the test sleep
  check, the changelog format check and `python3 -B scripts/spec-for check`: no errors.

Runs that failed on the way: one supervisor run (8 tests, run `e720334b-0344-49a6-afd6-ea93a9201c51`) and three app runs
(11 tests, run `e971cdfb-2eea-45b2-9840-23be96dad6da`; one, run `9845729e-ca93-488c-9a5c-139296b4ad6e`; one, run
`ba35db2d-690d-4989-9d15-aec719d0b716`). All 21 were mistakes in the tests: 19 left out the ID that the sent prompt
carried, one expected Escape to take back a prompt while the editor had text, and one expected a note's old spacing. The
product code did not change for them.

Reused: nothing from outside this plan.

Skipped: the live agent tests, which the plan ruled out (they compile), and the provisioning, installer and terminal
host tests, whose code didn't change.

## Review gate

- Code review: a fresh Opus reviewer at high effort for each PR. In the first PR it found no product bug, but a broken
  end-to-end test, a missing app test and stale comments. In the second it found that the Restart note didn't mention
  lost files (above), gaps in the tests, and inaccurate comments and changelog wording. All of that is fixed. The hidden
  count above is the one finding left.
- Spec-compliance review: fresh reviewers read each PR and then the whole stack. Nothing needed your decision. They
  asked for three small wording fixes. Comments still said that a refusal names no prompt. Two rules said that Escape
  does nothing after any dropped refusal, when that holds only for a prompt meant for the queue. A test comment
  described the old Restart note. The review of the whole stack asked only for the last one. All were corrected locally
  and checked, without another review.
- User-facing text review (Gemini 4 Neon at high effort): one finding, fixed. A note that quotes a prompt ran the quoted
  words straight into the count, as in "check step 1 2 more are in the prompt history". A dot now separates them.

### Landing

#### What else landed

This plan landed alone. Several other plans reached main after the version it was built on. Three of them change the
code for the same kind of agent (a fourth, #6033, only recorded a decision about it):

- Two make Farhelm refuse an agent's permission request when it lost track of what the request is about
  (`acp-overlong-tool-call-guard`, #6022, and `acp-max-open-tools-eviction-guard`, #6030). They share code and the saved
  format with this plan, but not behavior. One test that came with the first sends a prompt without an ID, which this
  plan no longer allows, so the supervisor's tests didn't compile after the rebase. I gave that prompt an ID.
- The third renamed the agent (`rename-antigravity-farhelm`, #6029). What the report calls Antigravity (ACP) is now
  Antigravity (Farhelm). I changed the name in this plan's release notes draft to match.

The rebase had one conflict, in the history of the product rules, where both sides had added an entry. I kept both.

The check the report asks the landing to repeat still holds: none of the 195 tags, the newest release being
`v0.48.0-rc.11`, contains the saved format that the ID was added to, so the ID needs no format number of its own.

#### The landing's review

Three reviewers checked the rebased change against the specs and for bugs, and one of them also checked how it works
together with what reached main. They found no bug and nothing that breaks a rule. None of them ran the tests, so it was
the lint run that found the test above.

One reviewer noticed three code comments that still called a refusal a warning, and I corrected them. That fix and the
added ID were checked locally, without another review. The landing changed no text in the app, so no wording review was
needed.

The executor's report still stands, except for the agent's name and that its test runs were made before the rebase. The
suites under Checks ran on the rebased code. The executor's runs with deliberately broken code were not repeated.

#### Leftover

The landing adds no leftovers. The executor's open points all still stand, and I left them for the reasons it gives. I
agree with its two recommended follow-ups, and they are small enough for one plan:

- In the notes that quote one prompt and count the others (after a Restart, or when you were already typing), put the
  count first, so that a long prompt can't push it out of sight. The executor left it because it is a choice of layout,
  so it is yours.
- When the agent ends with several prompts on their way, count them all. Today the note names only the first, and the
  others are lost without a word. This was so before, and the plan ruled it out of scope.

#### Checks

Checks run now, on Linux, on commit 4597faff, which is the rebased plan before the three comments were corrected. Those
comments are the only difference from what landed.

- `python3 scripts/check-gui-goldens.py`, which draws every scene of the app and compares it with the published
  pictures; all match (run 51d2e26a-9581-40be-9d60-a168a00946ad).
- The whole desktop app library suite, `cargo nextest run -p farhelm-gui --lib`; 5027 passed, and the 4 others are
  ignored by design (run 419b6706-832b-42ec-a904-5088959fc96f).
- The unit tests of the helm, the shared protocol code, the client, the supervisor and the command line,
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-supervisor -p farhelm --lib --bins`;
  5241 passed, and the 15 others are ignored by design (run 64fa1f46-521b-43ec-813b-15cca265b712).
- The end-to-end tests of launches and of directly integrated agents (those whose conversation Farhelm draws itself,
  such as Antigravity (Farhelm)),
  `cargo nextest run -p farhelm --test e2e -E 'test(/^(structured_launches|direct_agents|direct_viewer)::/)'`; 55
  passed, one of which skipped itself because this machine has no zsh, so starting a drawn agent under a zsh login shell
  went unchecked (run e13c0e2e-dfcd-4d23-8ad2-e4f65a866571).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. The first run of the former failed on the test
  without an ID.
- `cargo fmt --all --check`, `python3 -B scripts/spec-for check` and `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter passed, on the version that landed.
- `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`
  and `dprint check` (Markdown formatting) on the documents this plan changes passed. They ran before the ID was added
  to that one test and before the three comments were corrected, and none of them reads those files.

A first run of the pictures was stopped while it was still compiling, to add that ID. It had tested nothing.

Reused: none.

Skipped:

- The other end-to-end tests, and the smoke test that drives the real app. They don't send prompts to an agent that
  Farhelm draws itself.
- Tests with a real Antigravity. They cost paid turns, and the ID is never sent to the agent.
- Tests on a Mac, which this machine cannot run. The plan adds nothing that runs only there.
- On-demand CI. Landing does not require it.
