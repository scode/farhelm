# Restart of an idle or ended agent kills its background programs without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asked their agent to start a dev server, a long build or a training run in the background. The agent has finished
its turn and waits for the next instruction, or it has exited. The user presses Restart, for example to pick up a new
version of the agent. The button says only that restarting resumes the conversation. It acts on one click, the
conversation comes back, and the server or the hours-old job is gone. Nothing warned about it before and nothing
mentions it afterwards. The marked-sessions button does the same to many sessions at once.

## Details

`crates/farhelm-supervisor/src/service/core.rs:13800-13870` stops a live agent with its whole process tree and scope,
and for an agent that has already exited it hunts the survivors of the old run. The successful reply says nothing about
either. The e2e test `a_restart_reaps_a_daemon_left_by_a_self_exited_agent`
(`crates/farhelm/tests/e2e/restart_with_resume.rs`, about 1014) pins it for an exited agent.

What the user is told, in `crates/gui/farhelm-gui/src/session_list/`:

- `restart.rs`: the question "Still running - restarting stops the agent and its whole process tree first:" (399-400)
  opens only when the agent reads as working (`asks`). The hover text is "Resume conversation - restarting resumes this
  conversation" (`offer_clause`, about 188).
- Restart with in the launcher warns only while the agent works.
- `bulk.rs`: the hover of the button for marked sessions says "Restart when possible, Replace when not".
- The website mentions "dev servers and other background jobs" under Stop. Its Restart section
  (`website/src/content/docs/docs/using/stop-restart-resume.mdx:46-61`) says only that Restart stops the agent if it is
  still running.

A Claude session whose turn is over reads as idle while its background shell runs. R-SGKRV says "A listed task or footer
hint alone stays idle", and only a line above the prompt that says it is waiting for background work counts as working.
For an exited agent no such premise is needed. Terminal tabs do survive a Restart, which makes users more likely to
expect the rest to.

A fix does not need a question on every live agent. It can say in the hover text, in Restart with and in the
documentation that Restart also ends programs the agent left running. Better, it asks only when such programs exist, or
at least shows a notice of what it ended.

Confidence: confirmed from source and the test for the kill, the missing question and the wording. For an idle live
agent the premise was checked in source for Claude only. Suggested bucket: highest, because programs that belong to the
user are lost by an ordinary, established route. High is defensible, because ending them is the documented design and
only the notice is missing. Both reviewers suggested high, and one of them left the question open.

What may cover part of it: R-ZHVGQ says that an idle agent is restarted unasked, because "a prompt shown on every live
agent gets clicked through unread". That accepts the missing question and does not mention background programs. R-6EZDQ
and R-KSHJ6 specify the reaping without saying why the user is not told. R-A4QZ1 requires consent for leftover jobs on
Stop, Delete and Replace and does not name Restart. This came from the whole-product user-experience review.
