# How should Delete handle a sandbox that may still be used elsewhere or has reconnected?

- Outcome: confident
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `delete-question-hides-other-computers-sandbox.md`, `bulk-delete-keeps-stale-sandbox-delete.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-26

## The question

How should Delete handle a sandbox that may still be used elsewhere or has reconnected? On Dec 24 you chose “Always show
it or say so”. The Dec 25 review left reconnection for triage.

## As the user

Another computer’s sandbox can look abandoned. A reconnect can make it possible to delete just one session after a much
broader question opens.

## Decision

Say when a sandbox came from another computer and give its last known state. Withdraw obsolete whole-environment
questions after reconnect and require a fresh choice. Deleting the last session can still remove the sandbox.

## Why

Origin is known but current use elsewhere is not. A fresh confirmation keeps the decision tied to the available
alternatives. A reconnect after confirmation may be too late.

## Where the members differed

All three agreed from the start. They differed on whether to reopen automatically or require another Delete press.

## Members' answers

### A, first answer

#### As the user

I use Farhelm on a desktop and a laptop with one Tensorlake account. On the laptop I tidy up "Sandboxes not on this
helm", which looks like a list of leftovers. One of them is running my desktop's agents. I'd want the question itself to
tell me so.

Separately, I wake my laptop and delete one finished session. Farhelm says it can't reach the sandbox, so everything in
it will go. Seconds later it has reconnected, but the question still says that. If I confirm, I lose other sessions and
unpushed work for no reason.

#### Decision

- The leftover question says when another Farhelm created the sandbox and may still be using it, and gives its last
  known state.
- When a sandbox reconnects while a Delete question is open, Farhelm stops offering to destroy all of it. A question
  about one session closes and says that the sandbox is reachable again. A question about several updates that row to
  delete only the session, and needs a fresh answer.

#### Why

Both losses are large and can't be undone, and Farhelm already has the facts. The list row shows the origin and state,
but the question drops them. Reconnecting after waking a laptop is ordinary. The question for several sessions already
rewords itself when other things change, so this extends a known pattern. It only ever narrows what is destroyed.
Deleting the whole sandbox on purpose remains possible from Hosts.

#### What the user would still run into

- Farhelm can't say for certain whether the other computer still uses the sandbox. That is necessary, because this
  Farhelm can't see the other one.
- After a single question closes, I press Delete again. That is avoidable by rewording it in place, but it costs one
  press and loses nothing.
- If the sandbox reconnects just as I confirm, all of it can still go. That is what the question said at that moment,
  and the window is very short.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I’m cleaning up cloud sandboxes on my laptop. A list of sandboxes missing from this computer looks like a list of
leftovers. If one might still be running my desktop’s work, I want that warning where I decide whether to delete it.

After waking my laptop, I might also try to delete one finished session while its sandbox reconnects. I’d reconsider
immediately if I learned I could now keep everything else.

#### Decision

Choose A. Show the sandbox’s origin and last known state in the question, and warn when another helm may still be using
it. When a connection returns, withdraw the whole-sandbox question and ask afresh about deleting the selected sessions.

#### Why

The November decision to keep the original question had a fair rationale. Farhelm would destroy exactly what the user
confirmed. But the reason it gives for accepting that much destruction can become false while the user reads it.

The December decision about showing what an answer means carries more weight for me. Someone who really wants the entire
sandbox gone can still delete it through Hosts.

Apply the same rule to individual and marked sessions, including containers. Check again before committing to
destruction. Never silently broaden a narrower answer if the connection drops again.

#### What the user would still run into

Deleting the last session still removes the sandbox. The fresh question must say so.

Another helm’s creation tag cannot establish whether anyone still needs the sandbox. Even an accurate running or
suspended state cannot answer that question. Farhelm should describe the uncertainty plainly.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

> I agree, but only with a complexity gate. This is not worth it if implementation turns out to be more than just
> reasonably straightforward. If it isn't, it's not worth it because of the rarity and the edge-case nature of it, and
> the fact that it's not fundamentally fixing anything, it's just making a certain time window of exposure to a
> suboptimal experience a little shorter.

The maintainer chose to show the origin and last known state and require a fresh decision after reconnect, only if
reasonably straightforward. Leave out any part that requires substantial complexity.

### C, first answer

#### As the user

I use Farhelm on both a desktop and a laptop with the same Tensorlake key. In Settings on my laptop, "Sandboxes not on
this helm" looks like a cleanup list; clicking Delete shows the exact same prompt as a dead leftover, hiding that my
desktop created it and it is still running. Separately, when my laptop wakes up, I delete one finished session in a
sandbox that is still reconnecting. The prompt says Farhelm can't reach the sandbox so the entire sandbox will be
destroyed. Seconds later it reconnects behind the dialog, yet the prompt still claims it is unreachable and destroys the
whole sandbox if I confirm.

#### Decision

In Settings' sandbox Delete prompt, repeat the sandbox's last known state and warn plainly when another computer's
Farhelm created it and may still be using it (and note shared-key sandboxes in the section help). Whenever a sandbox
reconnects while a whole-sandbox Delete prompt is open, withdraw that obsolete prompt and ask afresh for the narrower
session deletion.

#### Why

Both fixes follow the principle that a confirmation must tell the truth about what you are agreeing to. In
`tensorlake_sandboxes.rs`, `ask` already receives `from_another_helm` and `state` and simply omits them, making the fix
tiny. For reconnection, the whole-sandbox prompt's premise ("can't reach the sandbox") becomes false on screen, risking
every other session and unpushed file inside. Freezing the lane (`a_reword_keeps_the_lane_the_question_was_asked_in`)
only needs to prevent silent widening from session-Delete to whole-sandbox-Delete; withdrawing an obsolete whole-sandbox
prompt and asking afresh for the narrower deletion preserves informed consent in both single and bulk flows without
escalating anything.

#### What the user would still run into

- On another computer's sandbox, Farhelm can only show Tensorlake's last-fetched state and cannot tell whether an agent
  is actively running there (necessary: the two machines share only an API key).
- If a sandbox reconnects in the split second after you click Confirm, the whole-sandbox deletion can still run, and a
  connected sandbox whose Farhelm fails to answer still falls back to whole-sandbox deletion (necessary: asynchronous
  network state).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary
