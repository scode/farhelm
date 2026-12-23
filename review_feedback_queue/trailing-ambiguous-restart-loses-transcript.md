# A failed Restart whose cleanup is unconfirmed loses the session's transcript and unsent prompts

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

A Restart fails to start the new agent, and Farhelm also cannot confirm it cleaned up. The session then shows no
history, although the history still exists on the machine. The error says what could not be cleaned up, not that the
history is at stake. The user's next successful Restart deletes that history for good, along with any prompts that were
still waiting to be sent, and does not mention either.

## Details

Bucket: `highest`. A transcript and unsent prompts are lost for good from Farhelm by an established route. If a
displayed transcript whose conversation the agent still has is not user data, and an unsent prompt counts as something
the user can recreate in a moment, this is `high`. Older than the reviewed range. An independent check disagreed that it
is outside `highest`: a transcript cannot be recreated in a moment, and `R-XJFA6` does not list its loss among what two
coinciding faults may cost. The sentence in `R-BQ832` that settling "takes nothing it would keep" is untrue for the
previous run's host here.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `direct-restart/f5`

After a failed Restart that is not confirmed cleaned up, the session can lose access to its transcript and unsent
prompts, and the next Restart destroys them without a word

Location: `crates/farhelm-supervisor/src/service/core/direct_agents.rs:4056` (findings log line 20).

Second route (from source): the new agent host starts but does not answer, so the start returns SpawnError::MayRemain
and end_agent_host_rooted cannot reach it. The failed-start match then publishes the session on that new host
(remaining = Some), whatever the sweep says, with KnownRun holding at most the new child: no queued prompts
(publish_ambiguous_direct_restart, direct_agents.rs:4070). If that host later answers, its runtime adopts it and shows
the carried transcript, so nothing is lost. If it ends without ever answering, the runtime goes Gone, agent_running is
Some(false), and the next Restart proceeds. carried_run (runtime.rs:3453) then gives an empty transcript and an empty
queue, and settling the recorded launches ends the previous host, which held both. That a new host hangs and later ends
is not shown to happen in practice, but each step is handled by shipped code. While it hangs, Restart is refused and
nothing is lost.

Commit: e527fe255 (#5247, 2026-12-10). This predates the review range. b58fa9fd1 (#6010) edited the same function and
its doc comment, but neither introduced nor worsened this. Still present at the range's end.

Details (from source; not reproduced):

- By this point the old runtime is closed and the claim has cleared terminal_address and set Launching (store.rs
  begin_relaunch_named). In direct_agents.rs the failed-start match restores the previous run only for (None, Ok). For
  (None, Err) it calls publish_ambiguous_direct_restart with socket None, so the entry has no runtime.

- Nothing reads the previous host again: reloaded_launch_host (direct_agents.rs:526) follows only the record of the
  row's current generation, so a supervisor restart does not help.

- The next Restart has old = None, so restart_carry gets no run and carries neither transcript nor prompt warnings.
  settle_earlier_agent_hosts (2315) exempts no host, finds the previous one by its record, and end_earlier_agent_hosts
  (2586) shuts it down and removes the record. A Delete ends it too.

- Where the data is: until then, the previous host still holds the stored checkpoint with the transcript and queued
  prompts, but the user has no way to see it. The failed launch's initial checkpoint also carried them, but that host is
  gone. Afterwards Farhelm has no copy. The agent's own conversation is untouched: Restart resumes it, and an agent that
  can only load (not resume) replays it. Queued prompts were never sent, so the agent has no copy of them.

- Rules: R-TK73X (the previous run's transcript stays) and R-ACCKR (Restart names each prompt the run still held). A
  normal Restart also does not send those prompts, but it names each by an excerpt.

- Test: a_failed_restart_whose_sweep_fails_keeps_the_replacement_and_says_why (core/tests/direct_agents.rs:3772) covers
  this state, with a real failed start and an injected sweep failure.

- Verify: follow (None, Err) through publish_ambiguous_direct_restart into a second restart_direct_session. A test could
  extend that one with a second Restart and check the carried transcript and warnings.

- Fix: keep the previous host's socket and KnownRun with the ambiguous entry, or have the next Restart read the previous
  host's checkpoint before ending it; at least warn.

Suggested bucket: highest. The transcript and unsent prompts are user data, lost permanently from Farhelm through
shipped controls and handled error paths. Uncertainty for the maintainer: if a displayed transcript whose conversation
the agent still has does not count as user data, and an unsent prompt is something the user can retype, this is high.
The trigger is rare: a failed start and a failed sweep in one Restart, or a new host that hangs and then ends; prompts
only if some were queued. The queue rules say an established but rare data loss stays highest.

Confidence: confirmed by source for the state and the loss; how often a real start and sweep fail together is not known.

possible_cover: direct_agent/INTERNALS.md R-BQ832 ('with no runtime when only the sweep could not be confirmed'; 'Such a
Restart has no run to carry a transcript from, so settling that host takes nothing it would keep') describes the state
but does not accept the loss, and the second statement is untrue here, since the previous host has a transcript. R-KZ016
speaks of terminals. R-XJFA6 accepts listed outcomes of two independent rare faults; a lost transcript is not listed.
R-KTME5 covers a host that is gone or never adopted; in both routes the previous host is alive and was adopted. In the
second route the new host was indeed never adopted, but the transcript lost is the previous host's.

proposed_drop: none.
