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
