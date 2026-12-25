# Can Farhelm ignore agent behavior that no agent has been seen to show?

- Outcome: tentative
- Reserved: no
- Asked by: triage of 18 findings about agent behavior nobody has seen, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

This is about 18 cases that need an agent to send megabytes in one message, answer with another conversation than the
one asked for, or break the rules of the protocol through which it talks to Farhelm. Farhelm would then show something
wrong or stop that one session. For example:

- An update of an agent switches to a newer version of the protocol. Farhelm doesn't check and might fail with a
  confusing error.
- You restart a chat session, and the agent opens a different conversation. Farhelm goes along with it without a word.
- An agent sends a message of more than 4 MB just after Farhelm has lost some of its output. The message disappears, and
  the notice that normally says so is missing.

No agent has been seen to do any of it.

The choices were to fix all 18 (A), to fix the first two examples (B), or to drop them all until a real agent does one
of these (C).

## As the user

I don't expect Farhelm to prepare for messages of several megabytes that no agent sends. But if an agent updates itself
and Farhelm can no longer talk to it, I want to be told that clearly. And if I restart a conversation, I never want to
continue in a different one without knowing.

## Decision

The recommendation is to fix two and drop the other 16. Farhelm refuses an agent that speaks an unsupported version of
the protocol, and says so. It also refuses a Restart if the agent names a different conversation than the one you asked
for. On December 21, three days before, the maintainer had decided not to add these checks, so this would reverse that.

What you would still run into, if an agent ever did it:

- Very large or badly timed messages can leave gaps in the history or a session that needs a Restart. This is avoidable
  and small, because no agent is known to do it.
- As today, after an extremely long final answer, Restart may be refused until the agent has answered another message.
  This is avoidable and small, because your next message repairs it.
- If an agent asks for permission without describing the command, the chat doesn't show how long that command took. This
  is avoidable and small.

## Why

Both checks only compare something Farhelm already receives with something it already knows, and take about 80 lines. If
an agent opened another conversation, Farhelm could replace the one it had stored. There is an optional test with real
agents, but it doesn't protect somebody whose agent updates before Farhelm does.

## Where the members differed

The first answers fixed none, five and two. In the end two members chose the two checks, one of them unsure. The third
would drop all 18, and that is the best argument against this: the maintainer had ruled out exactly these two checks,
and there is no new fact about a real agent.

## Members' answers

### A, first answer

#### As the user

I can't describe a realistic situation. Each of these needs an agent to do something no agent has been seen to do. If an
update did break an agent, I'd see an odd failure in that session, and I'd want a clear message. But that hasn't
happened.

#### Decision

Drop them all. If a real agent ever does one of these, treat it as a new bug and fix it then.

#### Why

The maintainer ruled on this three days ago: "Ignore hypothetical defensive checks", naming the same two examples that B
would now fix. I found no new evidence that would justify reopening it.

The two in B are the most tempting, because continuing in the wrong conversation would be serious. But as the finding
describes the protocol, an agent's answer to "continue this conversation" has no place to name a different one. An agent
would have to invent it. The one agent this applies to today was recorded as answering with the version Farhelm knows,
even when offered a newer one.

Farhelm also has optional tests against real agents, and one of them already checks for a changed conversation. That is
a better place to catch it than extra checks in the app.

#### What the user would still run into

- If an agent moves to a new protocol version, the first failures may be confusing. Avoidable, for about 40 lines. It
  would affect that agent's sessions until Farhelm is updated, which would be needed anyway.
- A giant message right after lost output could vanish without a notice. Avoidable, for about 80 lines. No agent is
  expected to send one.

#### Doubts

If an agent announces a new protocol version, the version check becomes worth its 40 lines.

Option: C Confidence: confident Limits: small

### A, final answer

#### As the user

I still can't describe a realistic case that would hurt me. The nearest is an agent that ends its turn with an enormous
answer, and the next shorter turn repairs that.

#### Decision

Drop all 18. If a real agent does one of these, treat it as a new bug.

#### Why

The maintainer named exactly the protocol check and the changed conversation as work not to do, three days ago. Neither
B nor C brings a new fact about a real agent. Both argue from how bad it would be, which was equally true then.

An agent that follows the protocol has no field for naming a different conversation when it reopens one. An optional
test against the real agent already looks for it.

The end-of-turn report is the strongest of the others. But 64 KiB is roughly ten thousand words in one answer, the harm
that was traced is only in Codex right after a cleared conversation, and nobody knows whether Codex's report carries the
message.

The remaining two cost you only a missing duration or a missing mark for a mode you chose yourself.

#### What the user would still run into

- Confusing failures if an agent moves to a new protocol version. Avoidable, for about 40 lines. Farhelm would need an
  update anyway.
- Restart may be refused for a turn after an enormous Codex answer. Avoidable, for about 20 lines. It repairs itself.
- Some commands show no duration. Avoidable, for about 40 lines.

#### Doubts

If Codex's report does carry the last message, that 20-line fix becomes reasonable. If the maintainer has reconsidered
since December 21, B is a sound choice.

#### What changed

My decision didn't change. B was right that a long final answer needs no broken agent, so I was wrong to say that every
one of these does. The harm is still too small and too uncertain.

Option: C Confidence: confident Limits: small

### B, first answer

#### As the user

I can’t recall a realistic occasion when an agent would send thousands of requests while disconnected. I can imagine
updating an agent, restarting a conversation and continuing work on the assumption that it remembers everything we just
discussed. I’d want Farhelm to stop me if the agent explicitly said it had opened a different conversation.

#### Decision

Take B, and also preserve the unrestricted-mode warning when the agent confirms a choice it has just removed from its
menu. Fix the lost end-of-turn report for long replies and the missing timer when permission precedes a command’s start.

#### Why

I’d revisit the December decision narrowly. Explicit disagreement about the protocol or conversation is evidence Farhelm
can act on immediately. Ignoring the latter can replace the saved conversation identity and direct subsequent prompts
elsewhere. An answer that omits an optional identity should continue working.

The permission warning can use the choice Farhelm already remembers. The timer problem needs an allowed ordering of
messages.

The sizes in the brief are misleading for one finding. The end-of-turn reader rejects messages over **64 KiB**, and a
recorded Claude callback includes the final reply. A long answer is plausible without a broken agent.

#### What the user would still run into

Enormous messages, extreme backlogs and interrupted recovery can still produce missing history, incorrect status,
blocked input or a session needing Restart. Unusual command names can alter recalled text. A failed configuration query
may wait 30 seconds. Removing these limits would require additional recovery, bookkeeping and input handling. I found
little evidence of ordinary exposure, although lost messages would matter if these conditions occur.

#### Doubts

I couldn’t establish that a shipped agent changes conversation identities on resume, or that Codex includes its final
reply in the callback. A legitimate identity change would warrant different handling.

Option: other Confidence: unsure Limits: avoidable

### B, final answer

#### As the user

If an agent updates and Farhelm can no longer communicate with it, I want a clear explanation. If I restart a
conversation and the agent explicitly names a different one, I want Farhelm to stop before I send it more work under the
wrong assumptions.

#### Decision

Refuse an explicitly unsupported protocol version and a Restart that explicitly identifies a different conversation.
Drop the other 16 findings.

#### Why

Both checks compare information Farhelm already receives against information it already knows. Neither needs additional
recovery state. An omitted conversation identity remains acceptable.

A different identity is particularly consequential because Farhelm can replace the saved identity and continue showing
the old conversation’s transcript. The optional real-agent check is useful, but it cannot protect someone using an agent
version released between checks.

The remaining scenarios mostly require unusual message sizes, backlogs or combinations of events. The missing duration
and permission-mode indicator involve information the user can otherwise recover, with no evidence of an actual
permission change they did not request.

#### What the user would still run into

Exceptionally large or badly timed messages can leave incomplete history, misleading status or a session needing
Restart. A very long final reply can exceed the end-of-turn reporting limit. A configuration error can cause a 30-second
wait. Other unusual cases can alter recalled text or omit a timer or warning mark.

All are avoidable with additional handling. The evidence for real exposure is weak, particularly for the combinations
that could lose input.

#### Doubts

The December decision named both proposed checks. A sensible alternative is to wait until an agent actually produces
either disagreement.

#### What changed

The chair established that the demonstrated long-message format belongs to Claude, while the traced Restart consequence
belongs to Codex. That breaks the strongest argument for including that repair. I also withdraw the timer and
permission-mark fixes. C’s narrower proposal captures the two explicit contradictions that still seem worth handling.

Option: B Confidence: unsure Limits: small

### C, first answer

#### As the user

I don't expect Farhelm to defend against broken agents sending multi-megabyte single messages or impossible sequences
that no real agent produces. But two cases are different: when an agent updates to a new protocol version someday, I
want Farhelm to tell me clearly instead of muddling along with cryptic failures; and if I press Restart to continue my
conversation, I never want Farhelm to silently drop me into a different conversation and forget the original one.

#### Decision

Fix those two checks—refuse an agent that answers with an unsupported protocol version, and refuse a Restart or resume
that returns a different conversation ID—and drop the other 16 findings.

#### Why

Both checks directly uphold "don't fail silently" and "be reliable" at negligible cost (~80 lines total with tests). In
`acp.rs`, Farhelm already parses `InitializeResult` and `result.session_id` (and `/clear` already compares IDs), so
rejecting a mismatched `protocolVersion` or unexpected conversation ID adds only a few lines of straight-line validation
with zero new state or complexity. The other 16 findings require multi-megabyte messages, flooded journals coinciding
with rare timings, or contrived protocol edge cases never observed in any agent; spending ~850 lines of defensive code
on them isn't justified until a real agent triggers one.

#### What the user would still run into

The 16 dropped edge cases remain—for instance, a very long (>64 KiB) final message delaying Codex's Restart readiness
until a shorter turn finishes, or an incompatible Codex home probe waiting out a 30-second timeout instead of failing
immediately. Nothing fundamental requires leaving them unfixed, so they are avoidable, but no shipped agent is known to
trigger them.

#### Doubts

This reverses the maintainer's December 21 decision not to spend work on these two hypothetical checks. Because no
shipped agent triggers either one today, Option C is also defensible if the maintainer prefers zero preemptive checks.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I don't expect Farhelm to guard against megabyte-sized messages or broken sequences no real agent sends. I do want
Farhelm to tell me clearly when an agent updates to an unsupported protocol version, and never silently continue a
Restart in a different conversation while overwriting the one I asked for.

#### Decision

Fix those two checks—refuse an agent speaking an unsupported protocol version, and refuse a Restart or resume that names
a different conversation—and drop the other 16 findings.

#### Why

Both checks are ~5 lines of straight-line validation (~80 lines total with tests) on fields `acp.rs` already parses,
adding zero state or complexity. In `opened()`, Farhelm already reads and commits `result.session_id` if present, so
rejecting a mismatched ID closes a real hole in existing parsing rather than inventing speculative machinery. The
optional real-agent drift test only runs for developers, not on a user's machine when an agent CLI updates ahead of
Farhelm. B's three extra picks don't warrant expanding scope: `long-final-message-drops-stop-hook-report` is unverified
on Codex and self-heals on the next shorter turn; `trailing-acp-contentless-permission-omits-tool-start-time` only omits
a duration label; and `trailing-acp-confirmed-withdrawn-bypass-skips-yolo` only omits a badge for a mode the user
explicitly chose.

#### What the user would still run into

The 16 dropped edge cases remain—for instance, a >64 KiB Stop payload delaying Restart confirmation until the next
shorter turn, or an incompatible Codex home probe waiting 30 seconds before failing. Avoidable in code, but no shipped
agent triggers them.

#### Doubts

This reverses the maintainer's December 21 decision against these two checks; because no current agent triggers either
one, Option C remains reasonable if the maintainer wants zero preemptive checks.

#### What changed

Held Option B. Answered A's best points (drift tests don't run on user CLI upgrades, and `opened()` already reads
`sessionId`) and declined B's extra three because their user impact is minor, unverified, or self-healing.

Option: B Confidence: confident Limits: small
