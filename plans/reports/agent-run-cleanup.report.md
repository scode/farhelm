### What this was about

Seven reviewed problems with how the supervisor finds, checks and stops a directly integrated agent (a session that runs
the agent over its protocol rather than in a terminal). Each could leave an agent running that Farhelm had lost track
of, stop one without the user's consent, or show the user a wrong picture of a session. All seven were confirmed in
triage and scheduled together, with the fix direction below as the triage decision; the plan had no later Decisions. The
PRs are numbered 01 to 07 throughout, matching the list further down.

- PR 01. Each direct agent runs inside a small Farhelm process, its agent host, that the supervisor talks to over a
  socket in the state directory's agent socket folder. That folder must be private to the user, or another local user
  could put their own socket there and pose as the agent. Reconnecting to an agent, and retrying its cleanup, connected
  without checking the folder. Now every connection to an agent host checks it first. A failed check leaves only the
  affected sessions unavailable, with the reason shown; they come back on their own once the folder is private again,
  and their pending cleanup is kept.
- PR 02. When creating a session, or a Restart, was interrupted before the supervisor recorded that the agent was up (a
  supervisor crash or a lost reply, say), the supervisor came back without the agent's transcript or pending questions,
  and the app retrying the create could report success for a session it never reattached. Every launch writes a small
  record on disk naming its socket; reload and the retried create now use that record to find the agent, check it is the
  same launch, and reattach it, without sending the first prompt again.
- PR 03. Delete only checked the run on display, so it could kill an agent left over from an earlier run of the same
  session, or refuse halfway through after tabs and processes were already gone. Delete now checks every recorded run
  before touching anything, and refuses up front, tabs untouched, when it cannot tell what an earlier run is doing or
  would stop a working agent without consent.
- PR 04. On macOS, or Linux without a usable systemd user manager, programs an agent started could survive Stop, Restart
  and Delete, because Farhelm finds them there by a session marker it gives them, and a wrapper or agent may not keep
  it. The supervisor now remembers the agent's own process (its process ID and start time, checked again before use) and
  stops everything under it. If it cannot read the process table to do that, Stop refuses and says nothing was stopped.
- PR 05. When the session's last launch was never confirmed and nothing in the supervisor was connected to it, Restart
  could leave that agent, or its half-finished start, running beside the new one. Restart now finishes or stops every
  earlier launch it is not connected to before starting the new agent, and refuses when it cannot account for one.
- PR 06. Restarting an idle agent could kill a turn that a new prompt, or a finishing /clear, started while Restart was
  dealing with earlier launches. Restart now does that work first and checks consent again at the moment the old agent
  stops taking input. If the agent started working, Restart refuses, the session stays attached and working, and the
  user is asked on their next attempt.
- PR 07. After a direct agent's Restart, the reply the app records over the session's row carried an empty tab list and
  assumed the agent was there, so a Delete right after could leave running shell tabs out of its warning, or skip the
  question and end them unasked. The reply now describes the session as the supervisor publishes it (tabs, status,
  whether the agent is there). If Restart succeeded but the session's checkout could not be read for the reply, the
  error now says the Restart succeeded.

### Things you should know

- Restart's last consent check refuses in one new case: when the old agent lost its connection while Restart was dealing
  with earlier launches, Restart refuses even with consent, because it cannot see whether a turn started. The user
  retries once the session is connected again.
- A direct agent session that is being closed now refuses new input. Before, a prompt arriving during a Restart's close
  could be queued on an agent about to stop and dropped without a word.
- The case PR 05 handles is the session's own latest launch, never confirmed, with nothing in the supervisor connected
  to it (an interrupted create or Restart that PR 02's recovery could not resolve). Restart now stops that agent without
  asking. Farhelm cannot see what it is doing: it could be working on its first prompt. The session shows an unknown
  status in that state, Restart already treated unknown as not running before this plan, and terminal sessions do the
  same. Reviewers checked this against the rules that Restart asks only about a working agent (R-ZHVGQ) and that
  stopping a working agent needs consent (R-9BG71), and it complies, because the working rule is judged from what the
  supervisor can see.
- Restart now refuses when an earlier launch's socket folder fails its check, or when it cannot account for an earlier
  agent. The message says why and that nothing was restarted.
- Delete now refuses whenever an agent from an earlier run of the session is still running. The refusal usually suggests
  a Restart, which settles the earlier agent. When a Restart is not possible either (a sealed environment, a missing
  directory), the session cannot be deleted from the app until that earlier agent exits, and an idle agent may never
  exit. This is the first open question below.
- If the new agent has already exited when a direct Restart replies, the reply now says it exited and is gone, as the
  session list does. Before, the reply always said the agent was there.
- While rebasing onto main I found that main's new code for reading an agent's output again, after it had stopped
  reading its input for a while, opened a new connection without PR 01's folder check. I added the folder check to PR
  01, with a test that fails without it, and a check that the session is not being closed, which has no test of its own
  (see the follow-ups).
- PR 06 also fixed the review item about checking the agent's connection again at Restart
  (`trailing-restart-link-recheck.md`), which this plan did not list. It falls out of the last consent check, and the
  review-feedback rules require the change that addresses an item to remove it, so PR 06 removed it and archived its
  triage outcome. The pending plan direct-agent-supervisor-lifecycle still schedules that item as its PR 10.
- The release note is the existing fragment for the direct agent work; each PR added a paragraph to it for the curator.
  It says that a prompt waiting behind an unfinished /clear is still dropped when a Restart closes the session.

### Open questions and possible follow-ups

Needs an action from you:

- Drop PR 10 of plan direct-agent-supervisor-lifecycle (the connection recheck at Restart) with a planning PR before an
  executor picks that plan up. PR 06 here already did that work.

Questions, each with my recommendation:

- A session that cannot be deleted while an earlier run's agent lives. When Delete finds an earlier agent still running
  and no Restart is allowed (a sealed environment, a missing directory), the app has no way to delete the session until
  that agent exits; today the only workaround is ending the agent process by hand. Options: leave it, since it is rare
  and only happens after an earlier launch went wrong; have Delete name the earlier agent in its confirmation and stop
  it with that consent; or add a separate "stop the leftover agent" action. I recommend naming it in Delete's
  confirmation: it reuses the consent the user already gives, and it matches the rule that consent covers what the
  prompt said. Related gaps: an environment session's refusal does not mention deleting the whole environment from the
  Hosts page, a bulk Replace does not run this check before creating the replacement (so it can end up with two
  sessions), the docs do not describe the refusal, and the rule for it lives only in the cleanup module's rules
  (R-1P2ZG), not in any product rule for Delete. Delete's refusal can also suggest a Restart that then refuses for its
  own reason.
- Consent wording for a late Restart refusal. The product rule says a consent refusal stops nothing (R-SBZ3E). But
  Restart deals with earlier launches before its last consent check, and that can stop a half-finished earlier launch
  (the launcher process that was starting an agent) before the refusal comes; the module rule says so (R-BB0YW).
  Terminal sessions already behaved this way. Options: add that exception to R-SBZ3E, or make Restart do nothing to
  earlier launches until consent is final, which means stopping them while the user's old agent is already stopping. I
  recommend the wording change: the stray launcher is never the user's work, and stopping it earlier is what keeps two
  agents from running.
- The exception list for consent. The rule that consent covers only what the prompt said (R-MSEN9) names leftover
  background jobs after the main program exited (R-A4QZ1) as its one exception. A second rule (R-M5PQW) is in effect
  another one: a session whose leftover process ignored the hangup signal reads as ended, so a later Stop or Delete is
  asked about an ended session and ends that process too (the reviewers' reading). PR 04 now applies R-M5PQW to direct
  agents as well. I recommend having R-MSEN9 name both exceptions.
- Stopping an unconfirmed launch's agent without asking (PR 05, under "Things you should know"). Such an agent could be
  working on its first prompt, and Restart cannot see it. Options: keep it as built, matching terminal sessions and the
  rules as written; or ask before stopping whenever the agent's state is unknown, which adds a question to a case that
  is usually a stuck launch. I recommend keeping it: the session already shows unknown and offers nothing else to do
  with that agent, and a question would rarely change the answer.
- A prompt dropped silently at Restart. A prompt the supervisor is holding until an unfinished /clear completes is
  dropped without a warning when Restart replaces the agent. The app's rule for prompts (R-A70GF) says a replacement
  drops waiting prompts with a warning, but does not cover this case. This predates the plan. Options: have the
  supervisor warn as it does for the other dropped prompts, or name the silent case in the rule. I recommend the
  warning; it is small and keeps the rule's promise.
- Spec checker warnings for the direct agent end-to-end test file. The checker counts that file as the command-line
  program's, and warns that it cites rules of five product areas that program does not cover (one added by this stack,
  which cites the Delete rule R-PAD9D). The tree has about 150 warnings of this kind, and none affects users. Options:
  teach the checker that a test may cite rules it does not implement, or move ownership of such tests to the modules
  they test. I recommend leaving it unless the warnings get in the way; it is checker noise.

Gaps left, with what a user would see:

- If a Restart starts the new agent and then cannot read its process (to remember it for later cleanup), the Restart
  reports a failure while the new agent keeps running as the session's agent. Farhelm still tracks it, but its child
  programs fall back to the marker-based cleanup.
- Restart can refuse after it has already stopped the old agent and the programs it started (a build it was running,
  say), when it then cannot confirm that an earlier launch's agent ended. That stop is one the user had already agreed
  to (or the agent was idle), so the loss is the one Restart always causes, but the new agent is not started: the
  session is left on its old, now stopped agent, and the earlier launch's record is kept, so the next Restart or Delete
  tries again.
- After a failure that follows Restart's handling of earlier launches, the session can show an unknown status. The user
  can still Restart it (unknown counts as not running, so it does not ask) or Delete it. I did not trace what else
  clears it.
- Restart while the supervisor is shutting down, with nothing connected to the agent, does not get the specific "the
  supervisor is stopping" refusal terminal sessions get. A refusal for a launch from another Farhelm or a newer build
  says "try again", which will not help.
- When recovery of an interrupted launch ends without an answer, the app does not show it: the session stays as it was
  and the reason is only in the supervisor's log. A retried create skips recovery when another operation holds the
  session at that moment; the next retry or supervisor start looks again.
- Remembering the agent's process does not cover an agent the supervisor never reattached, or one that stops answering
  between the check that it is the same launch and reading its process. Both fall back to the marker-based cleanup. The
  process tests are Linux-only; macOS is covered by review. The docs do not describe Stop's refusal when the process
  table cannot be read.
- Restart's reply for a terminal session still carries an empty notification list. I expect the row can briefly lose its
  notifications until the next refresh, but did not check it.
- The check that stops a session being closed from reconnecting to read held-back agent output has no test of its own,
  and it does not catch a close that lands while that connection is being made. The ordinary reconnect has the same
  window; the outcome is a failure that is retried, not a wrong stop.
- Covered by review rather than a dedicated test: some outcomes of launch recovery (an agent that ended, one still
  starting), a socket owned by another user, Delete's refusal for a launch from a newer build or with a stopped session,
  the order of the process re-checks, the Restart reply's status in the end-to-end test, and losing the connection at
  Restart's close other than while it is retrying.
- Already the case before this plan, left alone: an error message that says "terminal hosts" for agents too, the app
  denying pending approval requests before a Delete that is then refused, and Restart racing Delete. None changes what
  this plan fixed.

### The PRs

- PR 01 (#5355): check the agent socket folder before every connection to an agent.
- PR 02 (#5362): find and reattach a direct agent through its launch record after an interrupted launch.
- PR 03 (#5374): check every recorded run before Delete removes anything.
- PR 04 (#5388): stop the agent's own process tree, found from its remembered process.
- PR 05 (#5391): finish or stop earlier launches Restart is not connected to before starting a new agent.
- PR 06 (#5401): check consent again as Restart stops the old agent's input; keep the session attached on refusal.
- PR 07 (#5407): build a direct agent's Restart reply from the published session.

### Checks

Run on the rebased stack. The test runs are reused for the final stack: the review fixes after them changed only
comments and spec wording.

- `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`: clean.
- `scripts/spec-for check`: 0 errors, 239 warnings (main has 238; the added one is the end-to-end test warning in the
  questions above).
- `releasing/check-changelog.py format`: ok.
- `cargo nextest run -p farhelm-supervisor --lib` over the direct agent, hosts, host restart, host terminals, sweep,
  session hosts and direct stream tests: recorder runs cd3601c6 (208 passed) and 0cfadc4c (482 passed).
- `cargo nextest run -p farhelm --test e2e` over the direct agent and host relaunch tests: run 82eee87b, 47 passed. One
  test skipped itself at runtime because zsh is not installed (`the_protocol_survives_a_login_zsh`).
- The new test for reconnecting to read held-back output, with the existing test for an agent that floods its output:
  run 0cdbc3fd, 2 passed. With the folder check disabled, the new test failed as intended: run 4f5b5d79, kept.

Run per PR before the rebase: each PR's own tests, end-to-end where the PR touched it, and for each new test a run with
the fix reverted that failed as intended (all kept; listed in the plan's record, `plan/agent-run-cleanup`). For example
0a0730b6 (454 passed) for PR 05; 409055eb (186 passed) and dc6cedd1 (9 passed, end-to-end) for PR 06; efd5c4ee (459
passed) and 9c21301c (end-to-end) for PR 07. The rebase changed their base, so the runs above are the evidence for what
lands.

Skipped: the full workspace test battery, the desktop, installer and provisioning suites (the stack touches none of
their code), and CI (on demand only, not requested).

### Review gate

Every PR had a code review, and a spec-compliance review where it edited a spec file, with the findings fixed before it
was pushed. After the rebase, a separate review checked how the stack interacts with what main gained, and found the gap
in reading held-back agent output described above. The whole stack then had the spec-compliance review in three parts.
Two were clean. The lead part asked for one fix: a test comment that paraphrased the Delete rule instead of citing
R-PAD9D (a single Delete of a session with an open tab always asks, even with confirmations skipped). Two comments were
also corrected: one overstated what the closed-session check guarantees, and one linked a function that had been
renamed. A re-review of those fixes was clean, and judged the one extra checker warning acceptable.

The reviewers judged every rule change the stack makes to be either listed in the plan or covered by the triage
decisions behind it; none needs your approval. On the standing compatibility questions: the supervisor's protocol with
the app and the command line is unchanged. PRs 01 to 05 talk to agent hosts more, but only with requests that hosts from
older builds already answer. PR 02 records an agent as running on recovery, using the state change that already existed.
Sessions running under an older build are reattached as before. PR 01 extends the existing private-folder trust check to
agent hosts reached by name, which is what triage decided.

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was based, main gained fixes to the agent records tool (the
maintainer tooling that keeps executor and landing logs), instruction changes (executors no longer rebase onto main, and
spec-compliance reviews are no longer repeated for wording-only fixes), a "Plan decisions to revisit" entry in TODO.md,
and plan bookkeeping. None of it touches the supervisor, the agent host or the command line, so nothing interacted; the
spec review's lead part, which also read what main gained, agreed. The rebase conflicted only in the triage outcomes
archive, where both sides had appended entries; it kept both, and changed nothing else in any PR.

#### Fixes made at landing

All three went into the top PR, #5407, so that the PRs below it did not have to be rewritten. None was re-reviewed: the
spec sentence is the reviewer's own wording, the rewrap changes only line breaks, and the test fix changes only what the
test waits for, which ten repeated runs confirmed.

- A test this plan added was racy. `the_restart_an_earlier_runs_refusal_names_lets_the_delete_through` (added by #5374)
  checks that Delete goes through once a Restart has ended an earlier run's leftover agent. It failed in the monitor's
  run on the test worker and in four of five repeated runs there, though it passed in the executor's runs. In the test,
  the new agent cannot start, so the failed Restart reopens the previous run. The test then waited only until the
  reopened run reported anything, and the reopened run reports its agent as running until it has replayed that agent's
  exit. The session row read in that window showed Running, so Delete's guard carried consent to stop the agent and the
  test's premise failed. The test now waits until the reopened run shows its agent ended. It passed in ten of ten
  repeated runs after the fix. Nothing in the product changed; the test checks the same things it did before. The app
  may show the same brief window: right after a Restart that could not start the new agent, the reopened run can report
  its ended agent as running until it has replayed the exit. A Delete in that window asks consent to stop an agent that
  has in fact ended, so nothing is stopped without consent. I did not check whether the app shows it or since when, and
  filed no follow-up.
- A spec sentence was left stale. The stack removed, from the rule on which processes a cleanup sweep starts from
  (R-4TBST), the condition that the agent host still report its child alive. The sweep module's rule R-E9QT5 still said
  it "deliberately departs from" that quoted condition. It now says neither sweep root needs the host to report the
  child alive, citing R-4TBST. This is the wording the first of the three spec-review parts asked for.
- The triage outcome entries this plan moved to the archive had Execution lines past dprint's width. The landing
  rewrapped only the appended entries; this changes line breaks and nothing else.

#### Review

The spec-compliance review ran in three parts on the rebased stack. Two found the stack compliant with nothing to fix,
and the third asked only for the R-E9QT5 sentence above. The reviewers judged every rule the stack edits to be either
listed in the plan or covered by the triage decision behind its PR; none needs your approval. Among the edits that
matter: the new check of the agent socket folder before any contact with an agent host (R-9K9QQ) is what triage decided
for #5355, and Restart stopping an agent whose state it cannot see, without asking, stays within the existing exception
for an agent of unknown state (R-9BG71). Each PR's triage bookkeeping moved exactly its own outcome (#5401 also moved
that of the connection-recheck item it fixed), and each PR added its paragraph to the existing direct agent release note
rather than a new one.

#### Things the report should now say differently

The report gives the executor's test runs as the evidence for what lands. Those runs passed, but they missed that one of
the plan's new tests is racy; the landing's runs, listed below, are the evidence for the stack as merged. Everything
else in the report still holds, including its gaps and open questions.

#### Possible follow-ups

- The report's action item stands, and the review confirmed it: the pending plan direct-agent-supervisor-lifecycle still
  schedules, as its PR 10, the connection recheck at Restart that #5401 already did. A planning PR should drop it before
  an executor picks that plan up.
- The docs page on stopping and restarting says Stop and Restart can refuse "changing nothing". A Restart can now refuse
  after it has already stopped the old agent, when an earlier launch's agent does not confirm its end. The reviewers
  judged the general sentence still true, since the rule states this rare exception, but a short note on the page would
  help.

#### Checks

The runtime checks ran on the SSH test worker, an arm64 Linux machine, first at the rebased tip before the landing fixes
(`dc9b8f6f`, a pre-merge commit), then at the tip with them (`5e18c78b`, also pre-merge). The merged commits differ from
that second tip only in `plans/`.

- Supervisor library tests (`cargo nextest run -p farhelm-supervisor --lib`, through the recorder): run `c11fffd6` at
  the first tip, 1915 passed and the racy test failed; run `6e828ef3` at the second tip, all 1916 passed.
- The racy test alone, repeated through the recorder: before the fix, runs `2a262066` (passed) and `c449700a`,
  `d27274e1`, `3b7bb68d`, `5c0e5312` (failed; kept on the worker); after the fix, runs `1b9e5142`, `1a3fa32d`,
  `9e64508b`, `093c67ff`, `1a36041b`, `7ac370a3`, `ca378d68`, `6b3c036f`, `535c8979` and `7f7916a9`, all passed.
- End-to-end tests for direct agents and for the session lifecycle paths the stack touched (the `direct_agents`,
  `host_relaunches`, `host_restarts`, `host_processes`, `host_terminals`, `session_lifecycle`,
  `restart_under_concurrency` and `supervisor_stop` modules of `cargo nextest run -p farhelm --test e2e`, through the
  recorder): run `660894fb` at the first tip, 166 passed. One test skipped itself at runtime because the worker has no
  zsh (`the_protocol_survives_a_login_zsh`), the same gap as in the executor's run. The landing fixes do not touch
  end-to-end code, so this run stands for the second tip.
- Clippy: `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings` and
  `cargo clippy -p farhelm --bins -- -D warnings` at the first tip stopped in the helm, before reaching this stack's
  crates, on a dead-code warning that main already has: an ntfy settings helper that only tests have called since #5120.
  This plan does not touch the helm. Run again without `-D warnings` at the second tip, both report that one warning and
  nothing in the supervisor or the command line.
- `cargo fmt --all -- --check`: clean at both tips.
- `python3 -B scripts/spec-for check`: 0 errors and 239 warnings at both tips. The one warning more than main is the
  end-to-end test citation warning the report describes. The spec routing for the second tip is identical to the
  first's.
- `dprint check` on the changed Markdown: clean, except that the triage outcomes archive still fails on older entries
  that were already unformatted on main. The entries this plan appended pass after the landing fix.
- `python3 scripts/check-agents-md.py`: 0 errors, with only the 6 warnings main already has.
- `python3 -B scripts/check-test-sleeps.py` and `python3 releasing/check-changelog.py format`: clean at the first tip;
  the landing fixes change neither Rust test delays nor the changelog fragment.

Skipped: the full workspace test battery, the GPUI app, desktop, installer and provisioning suites, since the stack
touches none of their code. Hosted CI runs only on demand and was not run.
