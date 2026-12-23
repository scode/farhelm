### What this was about

Sometimes the process that holds a session's terminal hangs. Farhelm notices, retries the connection after about a
second, and if that fails too it lists the session with an unknown state.

After that failed retry, Delete had two problems:

- For a session with no open shell tabs, every Delete and Replace from the desktop app refused for as long as the
  terminal hung. The app has no other kind of Delete to offer for such a session, so you could only remove it from the
  command line.
- Delete forgot which process Farhelm had been connected to, and looked at whatever answered at the terminal's address
  by then. If another process had taken that address over, Delete could refuse because of it, or end it and leave the
  original one running.

Triage settled the second problem as a plain bug. At planning you decided the first one: Delete and Replace go ahead,
end the process Farhelm originally connected to, and leave whatever else answers at that address alone.

### Things you should know

- The change is larger than the roughly 100 lines triage allowed without asking, so the plan stopped and asked. About
  300 added lines count towards that limit: 42 are code, about 230 are tests, and the rest are comments and rule text.
  The landing monitor answered for you: deliver it at this size, since the largest part is the test triage asked for.
- Delete and Replace of a hung session with no shell tabs now work after a failed reconnect. They also work when
  Farhelm's own record of starting the terminal is missing, as you chose.
- Delete of such a hung session still refuses when the app shows the session as ended, when it has a shell tab that
  can't be read (unless you confirmed ending the agent and its tabs, see below), and when a restarted Farhelm never
  managed to connect to the terminal's process.
- You accepted one gap, and the rules now state it: Farhelm doesn't check what answers at the hung terminal's address.
  If that happens to be one of the session's own shell tabs, that shell keeps running after the session is gone.
- Shell tabs got stricter in one respect. If the reconnect to a shell tab failed, Delete now refuses until that tab can
  be read again, if the app showed the agent as ended, or showed no tabs although this one exists. Before, Delete looked
  at the tab's address again and could go ahead if the tab answered by then. Farhelm retries within a minute, but for a
  few causes (a terminal from an incompatible version, say) it doesn't try again until it restarts, so the refusal lasts
  at least that long. This follows from the rules you approved. A Delete whose confirmation named both a running agent
  and its tabs still goes ahead, and ends the tab's original process.
- One case stays as it was. If the file at a shell tab's address has disappeared while its process still runs, Farhelm
  hides the tab, but a Delete that was told there are no tabs still refuses until Farhelm's own cleanup has ended that
  process. The plan expected this change to let such a Delete through and left it to me to record the choice. I kept the
  refusal, because letting it through would weaken what you agreed to when no tabs are shown. It normally lasts a few
  seconds. The landing monitor confirmed this choice for you in the same answer.
- Restart follows the same rule: it ends the original process of the terminal it replaces.
- The rule texts you approved are in word for word. Two related rules, the list of sessions that can't be deleted and
  the one about shell tabs, were brought in line with them. The file with the consent rules went slightly over its size
  limit with them, so I recorded an exception to the limit rather than shorten other consent rules.

### Open questions and possible follow-ups

- Stop goes by the shell tabs the app shows. When Farhelm has hidden a tab as described above, Stop doesn't refuse over
  it the way Delete does, and can end that tab's shell. That was so before this change, and the plan covers Delete,
  Replace and Restart only, so I left it. I'd leave it alone: Farhelm's own cleanup ends that shell anyway.

### The PRs

- [#5983](https://github.com/scode/farhelm/pull/5983/changes): Delete, Replace and Restart end the process Farhelm
  originally connected to after a failed reconnect.

### Checks

The work was moved onto a newer `main` after the question was answered. Nothing in it changed except where its triage
entry is filed, and nothing that had landed since touches how terminal processes are kept, deleted or restarted.

Run on the delivered version:

- 227 tests of the supervisor: terminals, shell tabs, Delete, Restart and Antigravity (ACP) sessions. All passed
  (recorder run `fb76c092-a6a1-4be8-a9c1-67c8d1becb3a`).
- 39 tests of the real program end to end: terminals, shell tabs and Restart. All passed (recorder run
  `b76dc59b-65d5-46d7-9acd-b5fa2f36d59e`).
- `cargo fmt --check` and `cargo clippy` with warnings denied for the two crates, the test-sleep check, the changelog
  format check and the spec tree check, all passing.

Reused, from before the move:

- 344 tests that also covered startup cleanup and the supervisor's periodic checks, all passing (recorder run
  `8e7e1087-2cda-4dbc-b290-6bc6257dceaf`). After that only one message and some rule text changed.
- The two new tests against the old code. Both failed the way the bug would (recorder run
  `a1c80e89-cfe4-4380-b9bc-cbc6a673d3f6`): one because a different process had taken over the address, the other because
  Delete refused the hung session. `main` still had that old code when this was delivered.

Skipped:

- Desktop app tests. The app already sends the right kind of Delete for such a session; only what the host does with it
  changed.
- Installer and provisioning tests. Nothing about installing or setting up a host changed.

### Review gate

All of these ran before the move onto the newer `main`. They were not repeated, because the change and the rules it
relies on stayed the same.

- Code review (Opus, high effort): no serious problem. It had five small findings and three nits, all fixed. One was a
  real slip in this change: Delete could lose track of a shell in a tab whose reconnect had failed.
- Spec-compliance review of the whole change: reviewed, checked again after the fixes, then corrected locally. The first
  pass found that this change would let Delete end a shell tab you hadn't been shown, so I put that refusal back. The
  second pass covered the fixes and found one rule that didn't mention the refusal. I added the text it proposed,
  without a third pass, since no behavior changed.
- User-facing text review (Gemini 4 Neon, high): one wording fix applied. The new refusal over a hidden shell tab no
  longer shows an internal tab ID. It now reads "Farhelm lost its connection to a terminal tab and cannot tell whether
  its shell is still running".

### Landing

#### What else landed

This plan was one of five that landed together, in this order: Escape after switching back to an agent session
(`parked-direct-agent-escape-disarm`, #5992), Delete of a session whose terminal hangs
(`readoption-placeholder-adopted-process`, #5983), recipe work during a configuration import
(`config-import-recipe-build-generation`, #5987), old credentials on recipe hosts
(`recipe-claude-legacy-credential-cleanup`, #5986), and questions and switches that wait until they are on screen
(`act-on-shown-frame`, #5988, #5991 and #5994).

Three changes for directly run agents, such as Antigravity (ACP), reached main after this plan was built. Two are about
how Farhelm judges whether such an agent has ended (#5973 and #5977). The third makes replacing several sessions at once
refuse an ended agent whose last conversation wasn't saved (#5967). This plan is about sessions in a terminal and their
shell tabs, and their rules and this plan's don't contradict each other. The rebase had conflicts only in the triage
records.

#### The landing's review

Three reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. Another
reviewer checked how the five plans and the recent changes on main work together. They found nothing wrong with the
change itself, but one sentence about it on main was wrong. The entry in TODO.md about this plan's size said that
Restart, too, ends the hung process after a failed reconnect. Only Delete and Replace do. Restart still refuses while
the terminal can't be read, and touches nothing. I corrected the entry in this PR. The executor's report says the same
about Restart in two places, under "Things you should know" and in the PR line. Read both the same way: a session whose
terminal still hangs can't be restarted, only deleted or replaced.

The rest of the executor's report still stands, except that its test runs were made before the rebase. The runs under
Checks replace them.

#### Leftover

**Stop doesn't refuse over a shell tab that Farhelm has hidden.** This is the open point in the executor's report, and
it was so before. I left it because the executor recommends leaving it alone, and I agree: Farhelm's own cleanup ends
that shell anyway.

#### Checks

Checks run now, on Linux, on the round's five plans together. The code that landed is the same as in commit 908f5e10.
The commits on main have other IDs. The builds and tests ran just before the landing's fixes, on commit c1be2194, whose
code is identical: the fixes changed only one rule's short form, one TODO entry and a line break in the triage archive.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4991 passed in all (runs e049850c-5628-4d93-8f7d-091821c12159 and 9e17bf44-257b-4904-a167-011401d67964).
  The 4 other tests in the suite are ignored by design.
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2567 passed (run b14a1732-2372-45c7-bf3d-48b36a943136). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2345 passed (run
  4099e507-ce37-44cc-9ae5-ad0607f2be39). The 2 others are ignored by design.
- The end-to-end tests of terminals and of a session's life,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(host_terminals|session_lifecycle)::/)'`, on a boat
  sandbox: 96 passed (run 329ed5be-02d5-46e3-a600-ecdda472fb9c).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py` for every scene of hosts, questions, confirmations, settings and direct
  sessions, which compares each with its reference picture: all match (run e3c9c34f-6c71-4b4a-8dd2-50fef361c2e6).
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed.

On the landed version: `python3 -B scripts/todo-picker.py check` and `python3 -B scripts/spec-for check` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's older records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The smoke test that drives the real app. The executor ran it for the questions and switches, and nothing that reached
  main since then changes how a question is answered.
- The rest of the end-to-end tests, and the installer and provisioning tests, because nothing they cover changed.
- Real recipe hosts, the Tensorlake service and a Mac. The landing has none of them.
- On-demand CI. Landing does not require it.
