# Should Restart, Stop, and auto-suspend protect a Codex main agent working while a subagent waits for permission?

- Outcome: confident
- Reserved: yes, active main-agent work can be stopped or suspended without asking
- Asked by: triage of trailing-child-permission-waits-hide-active.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

In a built-in Codex chat session, a subagent can pause to ask for permission while no other subagents or background
commands are running. Because only the subagent is blocked, you can still send a new task (or steer the current one) in
the main chat and have the main agent actively work on it. Today, because the subagent is waiting on approval, Farhelm
shows the session as **Waiting** and treats it as having no active work. Clicking **Restart** or **Stop** (when no extra
terminal tabs are open) runs immediately without asking, **Restart with…** shows **Restart** with no working-agent
warning instead of **Stop and restart**, **Stop and suspend** and automatic idle suspend treat the session as idle, and
an agent-requested restart (`farhelm agent restart` without `--stop-if-running`) proceeds unasked. The main agent's
active work is killed or suspended mid-task without the confirmation Farhelm promises before interrupting working
agents.

The choices were:

- treat an active main turn during a subagent-only permission wait as active work, while still showing **Waiting** in
  the session list;
- accept this in Farhelm's written rules;
- drop the finding without code or rule changes.

## As the user

A Codex subagent asks for permission to run a command. I leave that request for later and give the main agent another
task to work on in the meantime. The session list says **Waiting**, while the main agent is actively editing files. I
click **Restart** or **Stop** (or step away long enough for my sandbox to auto-suspend), and the main agent's task is
killed or frozen without a warning.

## Decision

Keep showing **Waiting** in the session list so the pending subagent approval stays visible, while treating an active
main turn during a subagent-only permission wait as active work. **Restart**, **Restart with…** (**Stop and restart**),
**Stop**, **Stop and suspend**, automatic idle suspend, and agent-requested restarts all ask or hold off before
interrupting it.

Limit: when the main agent has an open turn only because it is waiting for the blocked subagent to finish rather than
doing work of its own, Farhelm may ask an extra confirmation or keep a sandbox awake until you answer if Codex does not
clearly distinguish that passive wait. This is partly necessary because only Codex knows whether the main agent is still
making progress, and it is small because erring toward protecting an open turn avoids silently interrupting real work.

Accepting the gap in Farhelm's written rules or dropping it was turned down because this situation happens in ordinary
use without unlucky timing and breaks Farhelm's rule that working agents are not stopped or suspended unasked.

## Why

**Waiting** tells the user that someone needs an answer, not that all work has stopped. Codex intentionally keeps the
main conversation interactive while only a subagent waits for permission, and auto-suspend can freeze that work even
when the user clicks nothing. The maintainer's December 26 ruling established that Stop, Stop and suspend, and Restart
must ask before interrupting working agents.

On the implementation side, the Codex supervisor already distinguishes requests that block the main agent from
child-only waits (`codex/children.rs`, covered by `a_child_wait_never_holds_the_root`). Carrying an active main-turn
flag through `DirectStatus`/`CoreStatus` so `reports_work()` sees it protects every GUI action, supervisor guard, CLI
restart, and helm auto-suspend through one shared path (~100–200 lines). Member A noted that if Codex reports a
dedicated waiting step when the main agent is only waiting on its blocked child, honoring that step avoids keeping paid
sandboxes awake overnight over one unanswered permission prompt.

## Where the members differed

All three members chose Option A with confidence in the first round, so there was no debate. Member A flagged an extra
exception — letting sandboxes still suspend when Codex explicitly reports that the main agent is only waiting on its
blocked child — while B noted that protecting any open main turn is the safer fallback when that cannot be established,
and C saw no limit. The best argument against is that nobody tested live Codex behavior to confirm how often a main turn
is merely waiting on its blocked subagent rather than doing independent work, which could trigger unnecessary
confirmations or keep idle sandboxes awake.

## Members' answers

### A, first answer

#### As the user

A subagent asks for permission. I leave that for later and give the main agent something else to do. The list says
**Waiting**, but the main agent is busy. I click Restart to pick up a setting, and its half-finished work stops without
a question. I'd be annoyed, because Farhelm asks in every other case where an agent is working.

#### Decision

Keep showing **Waiting**, but treat the main agent as working whenever it is doing something of its own. Restart,
Restart with…, Stop, Stop and suspend and agent-requested restarts then ask first, and automatic suspend holds off. If
the main agent is only waiting for the blocked subagent, everything is waiting for me, so a sandbox may still suspend.

#### Why

You already decided that these actions ask before stopping a working agent. This is a hole in that rule, reachable
through ordinary use.

The host already knows both that the main turn is open and that only a subagent is blocked. It just doesn't pass that
on. All the affected actions share one check, so one correction covers them.

The exception matters. The usual way to get a blocked subagent is a main agent that delegated work and now waits for it.
Counting every open turn as work would keep a paid sandbox awake all night over one unanswered request. Codex reports
that kind of waiting as its own step, which Farhelm already recognizes.

#### What the user would still run into

If Codex doesn't report that the main agent is only waiting, I may get one extra question, or a sandbox may stay awake
until I answer. This is partly necessary, since only Codex knows, and it errs on the safe side.

#### Doubts

I read the code but didn't check how reliably a live Codex reports that waiting step. If it can't be relied on,
protecting the work matters more than the exception.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

One worker wants permission to run a command. I leave that question open and ask Codex to work on something else in the
meantime. It accepts the task and starts working.

I still want to see Waiting so I remember the question. I'd be surprised if Restart immediately killed the task I just
gave Codex, or if my sandbox went to sleep while it was working.

#### Decision

Keep Waiting visible and protect the main agent's work independently. Apply the usual confirmations to Restart, Restart
with, Stop and Stop and suspend, require permission for an agent-requested restart, and hold off automatic suspension.

#### Why

Waiting tells me someone needs an answer. It doesn't establish that everyone has stopped working.

The Codex integration already distinguishes requests that hold up the main agent from requests that affect only a child.
Its tests establish that the main agent can accept instructions while a child waits and the background work count is
zero.

Use that distinction when deciding whether work is underway. Carry the answer through the session listing and the host's
final checks, including when the listing continues to say Waiting throughout.

This follows the maintainer's December 26 decision to ask before interrupting working agents. It also preserves the
useful ability to give the main agent more work without first answering its child's question.

#### What the user would still run into

An open main turn could itself be waiting for the child to finish. Farhelm might ask unnecessarily or keep a sandbox
awake. Without reliable evidence that the main agent has stopped making progress, protecting the open turn is sensible.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I'm working in a Codex chat where a subagent paused to ask for permission. Because only the subagent is blocked, I send
the main agent a new instruction and watch it actively edit files and run tools. The sidebar shows **Waiting** so I
remember the subagent needs approval. If I click **Restart**, **Stop**, **Stop and suspend**, or open **Restart with…**,
I expect Farhelm to warn me—just like for any other working agent—before killing that active turn. Even more, if I step
away for a few minutes, I expect idle auto-suspend not to freeze my sandbox mid-task.

#### Decision

Treat an active main turn during a subagent-only permission wait as active work, while keeping **Waiting** in the
session list so the pending approval stays visible. **Restart**, **Restart with…**, **Stop**, **Stop and suspend**,
automatic idle suspend, and `farhelm agent restart` all ask or hold off before interrupting it.

#### Why

Losing active main-agent work without confirmation breaks Farhelm's reliability and consent promises and the
maintainer's prior ruling on stopping working agents. This is not a timing race: Codex deliberately keeps the main
conversation interactive while a subagent waits. Auto-suspend makes it worse because the session can be frozen without
the user clicking anything.

Fixing the root cause in one place—reporting an active main turn alongside `Waiting` in `DirectStatus`/`CoreStatus` when
only child permissions are pending—protects every GUI action, supervisor guard, CLI restart, and helm auto-suspend
through the existing `reports_work()` path for a modest change (~100–200 lines) with no new concepts.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

## Maintainer review

> It's just not worth it: so much back and forth on these unconfirmed versus confirmed. It's just not worth it. It's not
> that important.

The maintainer disagreed and chose "Accept this in the specification" in triage, leaving out the council's recommended
code change (including Member A's passive-wait exception).
