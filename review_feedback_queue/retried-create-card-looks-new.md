# An agent's safe retry shows the user a second card for a session that already exists

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start a session, and its own tool ends the waiting command after a short limit. The user comes back and
presses Allow, and the session starts. The agent follows its instructions and repeats the command with the same retry
key. A second card appears, the same as the first. The user has just allowed exactly that and cannot tell whether this
would make a second session. If they allow it, nothing new starts. If they deny it, the agent is told that nothing was
done and reports that no session was started, while one is running.

## Details

Bucket: `other`. A confusing second question. No duplicate session is created.

`create_for_agent` asks for approval of every ordinary create (`crates/farhelm-helm/src/agent_requests.rs:2312`) before
the target host is asked whether the key already has a session. Nothing on the card says that a key was used before. The
manual given to agents recommends the retry and says "Nothing was done after any approval refusal"
(`crates/farhelm/src/agent_instructions.rs:280-288`), which is false in this case. A repeated checkout create is matched
before its card, so there is a pattern to follow (`R-ND66R`).

A fix asks the target for the key's session first and returns it without a card, or marks the card as a retry of a
request already allowed. The manual's sentence needs a correction either way.

Confidence: confirmed from source for the second card and the manual. How often agents are cut off while a card waits is
a judgment.

Coverage: `R-MPB3Y` and `R-EQS6E` specify that such a retry asks again, and `R-WS66A` is related. None gives a reason or
says that the card may look like a new request.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
