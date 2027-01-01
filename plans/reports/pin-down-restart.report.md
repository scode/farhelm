# What a Restart can leave behind

## What this was about

Replace currently closes the whole session, including its other terminals. You want to keep the session and switch only
the agent. Before building that on Restart, you asked to compare how Restart works for a terminal and for a chat, then
decide whether sharing the implementation still makes sense.

## Things you should know

I compared both paths through failure and recovery in the “Findings” section of the Replace effort brief. Four new tests
and one extended test cover retry history, saved settings after a failed undo, an error after the new agent starts, and
how chat viewers and old hosts survive failures. No product code changed.

The old agent can be gone while its host still holds the only copy of the history. A terminal retry after an uncertain
start can open with empty scrollback. A chat retry may still recover a transcript and unsent messages. And if Farhelm
can't describe the checkout in the reply, Restart can report an error even though the new agent is running. Retrying can
stop it. Chat recovery has an accepted limit too. If the new host disappears after catching up and the supervisor
restarts, an older transcript can resurface without the latest messages.

## Open questions and possible follow-ups

I recommend sharing the second half of Restart. I found no difference that needs fixing first if the refactor preserves
today's outcomes. Plan only milestone 2 next, in one or two PRs. Share how the new launch is recorded and how a failed
start is judged, then how a confirmed launch is published and described. Both paths already use the same database
transaction. Keep the evidence of which processes ended and which history survived with each kind of host. If the shared
code obscures whether it is safe to undo a start, stop there. The second half still looks medium to high risk. The first
half looks riskier because a chat closes input before the stop and a terminal can still learn which conversation to
resume as it stops. Treat the two PRs estimated for milestone 3 as provisional. In particular, tests of checking a Codex
goal in isolation wouldn't catch losing the second check across a real stop. Exercising that needs a controllable server
and live conversation beyond this plan's fixtures.

Before moving old-host cleanup, reconcile one existing disagreement. Chat Restart opens a new connection and checks the
session tag to shut down the old host even when it knows the original process. The written rule allows that only if the
platform couldn't identify the process or a separate host supplied history. A different session's tag prevents shutdown.
A matching tag alone can't distinguish two launches of the same session. If another such host answered at that address,
shutdown could interrupt the wrong agent. I didn't establish that this happens in ordinary use. Keep this step separate.
I recommend checking whether the original host can be targeted reliably before changing shutdown, and keeping the
written protection in the meantime. This investigation rules out product and rule changes.

One difference looks accidental. If the new agent fails to start, a terminal can show “stopped by user” for the old
agent. A chat can lose that distinction on reload and look like an ordinary exit. I recommend deciding separately
whether both should show who stopped the agent. The failed Restart report in the feedback queue already raises the stop
issue. Before changing which conversation a chat resumes, decide separately whether to fix the existing reports of an
older conversation resurfacing after a failed named restart. This investigation didn't establish how often that occurs.
I left those reports for triage because this plan rules out product changes. A database undo that silently changes
nothing can also leave the terminal showing a different outcome from disk under an artificially ignored write. I found
no ordinary route to that case and would leave it out of the shared contract.

## PRs

- [#7573](https://github.com/scode/farhelm/pull/7573/changes) Pin down Restart behavior and record the comparison.

## Checks run, reused and skipped

All five changed cases passed on Linux with fake agents and real hosts. All five passed again among 392 Restart and
relaunch tests, with no runtime skips. I then changed how one chat test waits for adoption and it passed twice more on
the final tree (edfaffc9). I reused the other results from e5a08b02 because neither the other tests nor any product code
changed. Those runs exercise the affected paths, including the timing of viewer attachment. I skipped unrelated suites,
other platforms and real agents because the changes are confined to tests and documentation and the plan excludes real
agents.

Rustfmt, dprint and the whitespace check passed. The sleep checker found explanations for all 335 delays. The effort
index and instruction and spec checks passed with two existing instruction warnings and 378 spec warnings. These check
the edited brief, test selection and rule references.

Recorded Linux runs via `python3 scripts/record-test-run.py`. The first run checked the initial two cases. The last two
ran on the empty working commit with the same tree as edfaffc9.

- 0e89c8d7 `138b63cd-9e8a-44a6-95ad-a4c9a34e4d9b`
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(a_chat_restart_leaves_an_unconfirmed_old_host) | test(a_restart_fences_an_earlier_restarts_held_start_first)'`
- e5a08b02 `44a4b854-b631-42be-b4aa-cf5b66dda2fb`
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(a_chat_restart_leaves_an_unconfirmed_old_host) | test(a_restart_fences_an_earlier_restarts_held_start_first) | test(a_chat_restart_reopens_the_old_host) | test(a_restart_with_whose_undo_fails) | test(a_restart_with_keeps_the_published_terminal)'`
- e5a08b02 `22df2c1b-ba70-42b0-8227-596528954805`
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/restart|relaunch|host_handover::tests::|_seed_of_an?_|a_seed_whose_runtime/)'`
- 06c3f1d0 `d70217cc-4f86-445a-b206-383cacbc5de8`
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(a_chat_restart_reopens_the_old_host)'`
- 06c3f1d0 `f701a675-334d-4090-a561-346668684cca`
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(a_chat_restart_reopens_the_old_host)'`

Other checks included `rustfmt --check`, `dprint check`, `git diff --check`, `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check`.

## Review gate

Fresh Opus and GPT 6.3 Astra reviewers at high effort found a race in the chat test and gaps in the comparison. I made
the test wait for the chat host, checked detachment and expanded the failure and recovery evidence. Both parts of the
spec review identified corrections at 921848bb. I corrected the account of when chat drops a connection and recorded the
shutdown discrepancy above. I also made the recovery test report the host's connection status on timeout. I verified
those corrections locally. I skipped the wording review because no in-app text changed.

### Landing

This was the only plan in this landing. While it was being built, main gained one other change,
[#7572](https://github.com/scode/farhelm/pull/7572/changes), which records two of your answers in the same effort brief.
Undelivered messages are dropped when a chat becomes a terminal agent, and Replace asks only what Restart would when
session confirmations are skipped. I read the combined brief from start to end. The two sets of edits don't contradict
each other.

One of those answers does depend on something this plan found. The brief now says to keep the draft and undelivered
messages until the new agent is known to have started. Restart can report an error even though the new agent is running,
so Replace can't go by that reply alone when it decides what to drop. That doesn't affect milestone 2. It matters in
milestone 5, which builds the new Replace, and in milestone 6, when the app starts using it. There's nothing to fix
until then, and the brief already records both facts.

Because main had changed the same brief, I had two fresh reviewers look at the plan again before landing. One checked it
against the specs and looked for bugs. The other looked for conflicts with what main gained. They found no bug and no
conflict, and one gap in the comparison, which I filled in the brief. Only a chat checks which conversation it was last
in. If that isn't the conversation Restart would resume, or Farhelm couldn't confirm it, Restart and Restart with both
refuse unless the user names a conversation. Part of the check has to wait until old hosts have been dealt with, because
one of them can supply its own conversation. Anyone moving that code in milestone 3 needs to know that. I checked the
new paragraph against the code, the specs and the tests it names. It changes no tests or product code.

The landing adds no follow-ups to the ones in the report, but one of those is easy to lose. When a chat restarts,
Farhelm opens a new connection to shut down its old host even when it already knows the original process. The written
rule allows that only in narrower cases. I left it alone because settling it means changing either the product or the
rule, and this plan rules out both. Nothing outside the report and the brief tracks it yet. The brief moves that cleanup
into shared code in milestone 2, which the report recommends planning next. Settle this first, or leave the cleanup out
of that plan.

Checks for the landing:

- The report doesn't mention Clippy, so I ran it with warnings as errors on the two crates whose tests changed, on Linux
  x86-64. It passes.
- Formatting, whitespace, changelog, TODO, test delay, instruction and spec checks pass, with the same two instruction
  warnings and 378 spec warnings as in the report.
- I reused the test runs in the report. Since then only documentation has changed, in this plan and on main, so they
  still cover what landed.
- I skipped the full workspace suite and the screenshot comparison, because no product code or app screen changed.
