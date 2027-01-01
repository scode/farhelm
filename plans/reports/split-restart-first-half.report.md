# Separating the two jobs Restart does before a new launch

## What this was about

Suppose an agent is running in a terminal and you want to replace it with a chat agent while keeping the session and its
shell tabs. The supervisor needs to stop the terminal agent even if its conversation can't be resumed. Until now,
finding and stopping it was mixed in with deciding what conversation to open next.

This is milestone 3 of replacing an agent in place. Restart now does those jobs separately. As agreed, terminal and chat
each keep their own sequence. Today’s Replace still starts another session. I found no change to what a user sees.

## Things you should know

The split worked in both cases. Neither stop needs to know what will run next. The order still matters.

- For a terminal, checking earlier launches can take long enough for the agent to start working. Restart checks consent
  again just before the stop. Once cleanup succeeds, a failure to save the old exit still only warns. Restart reads the
  session again, even for a named conversation, before collecting terminal history.
- For a chat, a mismatch with the live conversation can refuse Restart before it touches any earlier starts. Recovering
  a working chat can reconnect it and refuse Restart. At close, Claude can still veto the operation if the conversation
  changed or is unconfirmed, even with consent to stop. The caller supplies that extra check under the same lock. After
  close a failure can reopen the old runtime, but its viewer has already been detached.

## Open questions and possible follow-ups

The proposed in-place Replace could use the terminal's inspection, settling, stop and history collection, and the chat's
status check, settling, recovery, close and stop. These steps take the old agent and the user's consent. A future
Replace could omit the conversation check at close. Restart still requires it for Claude. The mechanics fit, but some
refusals still say Restart, the consent error names that operation and cleanup still uses `CleanupAction::Restart`.
Those need to describe Replace when it exists.

Two choices affect how much can be reused. Admission checks that the original checkout is still ready. Today's Replace
starts another session, so that check hasn't applied to it. Chat recovery refuses an unreadable transcript. Decide
whether that should prevent replacing an agent even when the new one doesn't need the conversation. Reusing both checks
is simpler but could close off a way out of a broken session. Leave those decisions for the Replace design. Requiring an
approved Claude chat launch and refusing an old Grok launch belong to Restart. In particular, Replace with needs to stay
available for old Grok sessions.

I'd let Restart see a few days of use first. Only the maintainer can say how it has held up since milestone 2. If it
holds up, plan just milestone 4, recording where each agent's history starts and testing recovery from crashes and
restored backups with older records. The split reduces how much stopping code milestone 5 needs to change. It doesn't
reduce the risk of assigning history or processes to the wrong agent after a crash. I'd keep the estimate of two or
three PRs for milestone 4 and revisit the switch between chat and terminal after that.

The known Restart bugs in the plan remain separate work because fixing them here would change behavior. The narrower
steps give cleanup and recovery fixes a place to go. Which conversation to keep and what to tell the user still involve
several steps. Examples from review include the following.

- After restoring an older backup, Restart can miss background work from a later terminal launch whose host has gone. A
  server can keep running on Linux. In a chat whose creation failed, a refused Restart with a conversation ID can lose
  the only reference to the child process. Delete can then remove the session and leave the agent running.
- After clearing a chat and using Restart with… to go back to an earlier conversation, the agent can be in the earlier
  one while the pane still shows the newer one.
- After a failed stop, two lost queued messages can get separate warnings without a combined count of messages and files
  when only one was saved.
- A late Codex goal change can leave the old agent stopped without a replacement, despite broader wording about
  refusals. A checkout that was cloned again can also leave the user with a refusal that gives no way forward.

## PRs

- [#7581](https://github.com/scode/farhelm/pull/7581/changes) separates the shared opening and terminal stop.
- [#7583](https://github.com/scode/farhelm/pull/7583/changes) separates chat recovery, close and stop.

## Checks run, reused and skipped

The runtime checks used the test recorder and
`cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e` on Linux x86-64 with systemd, SSH, tmux
and Podman. Four slots, no retries.

- For the terminal change, the Restart, relaunch, host handover and chat selection passed 1,777 tests at `f47e30f2` (run
  `ffd3ac50-d82f-46f4-b170-8ee70ccea4d9`). One of those returned early because zsh was missing. The login test passed
  with zsh at `7f3c3e18` (run `94f350b3-e904-4a2c-bae0-51d7a3473c42`). Only comments changed between the two.
- For both changes together, the full supervisor and end-to-end run at `aa8531ae` passed 4,166 tests (run
  `95c704a6-0ee2-4a15-8ca8-1ca2d11e850f`). This covered shared paths through Create and Delete. No runtime skips. The
  default profile excluded 128 cases, including opt-in real agents, environment tests, fixture writers, helpers and
  benchmarks.
- I reused that run because only comments, a test reference and one more assertion changed. The expanded Claude check
  passed at `e4780379` (run `00a0ef69-9e24-47d1-b609-00ea03ca355e`). It checks the close condition directly, including a
  changed, unconfirmed or missing conversation ID. It doesn't simulate the race. The child lookup errors after close and
  the second Codex goal check after a real stop still lack whole-Restart tests. The plan left those to inspection
  because they need separate failure or live-process fixtures.
- On each change, supervisor Clippy with all targets and warnings denied, Rust formatting, dprint, the spec and TODO
  checks and the test delay check passed. No wider workspace run or CI. This only changes supervisor code.

## Review

Fresh Opus and Astra reviewers at high effort compared each PR with its parent. Neither found a change in behavior or a
weaker assertion. I corrected the comments on lock order, consent and cleanup, linked the Claude test to its rule and
added the missing-ID case.

The whole stack was reviewed against the specs at `dc588678`, then corrected locally at `cc455d03`. Only comments
changed. They now explain which task owns the stop, why a late process ID is safe and when reopening the chat is
possible. There may be no old runtime, and shutdown prevents starting one. The test and Clippy results above still
apply. I skipped the wording review because no user-facing text changed.
