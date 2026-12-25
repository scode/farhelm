# A conversation the agent replays comes back without approvals, times and attached files

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user attached files to prompts, allowed some commands and refused others, and then restarts the session. If the
agent continues by sending its own history, that history replaces what was on screen. The lines that recorded each
answer are gone, and so are answers to forms, all times and the names of attached files. A prompt that was only an
attachment can read 'unhandled user_message_chunk content'. Nothing says that records were dropped, so the user can no
longer check what they allowed.

## Details

Bucket: `other`. The conversation continues; what is lost is Farhelm's record beside it. The agent version that was
checked continues in another way that keeps the transcript.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

The driver uses `session/load` only when the agent does not advertise `session/resume` or when the resume fails
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:2045-2090`, `:3687-3704`). The replay sets the carried transcript
aside, and a finished one keeps only the current run's warnings from it (`direct_agent/runtime.rs:1865-1901`). A
replayed `user_message_chunk` becomes a prompt with an empty attachment list, and one whose content has no text becomes
the 'unhandled' notice (`acp.rs:4442-4483`), although Farhelm itself sends attachments as resource links
(`acp.rs:3416-3420`).

Verify by feeding the driver a load whose replay holds a prompt with a resource link.

Fix: read resource links in a replayed prompt as its attachments. After a replay, say that earlier approvals and times
are not part of the reloaded history, or keep the earlier transcript reachable.

Confidence: confirmed from source for an agent that replays. Unverified: how often a real Antigravity session reaches
the replay, and what its replay contains. The recorded live check in `efforts/direct-agent-experience.md` ('Review of
antigravity-acp-mode-config') had version 1.6.1 restart by `session/resume`. Possible cover: `R-TK73X`
(`CONTRACT/sessions-restart.md`) says the replay replaces the carried transcript 'so nothing shows twice'; it does not
mention these records. `restart-during-load-drops-set-aside-history.md` is a different loss, during an unfinished
replay.
