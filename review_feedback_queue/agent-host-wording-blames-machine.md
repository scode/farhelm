# Messages call a hidden process the agent's host, which users read as their machine

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user chats with an agent on their own laptop. Farhelm briefly loses contact with a helper process, and the chat
says: 'A prompt may not have been delivered. The connection to the agent's host was lost.' Or they press Stop just after
Farhelm's service restarted and read 'this session's agent host cannot be read right now'. Everywhere else a host is a
computer in the Hosts list, and that computer is connected. The user checks SSH and the network for a fault that is not
there. Some refusals add process numbers, file paths and sockets.

## Details

Bucket: `other`. The advice is mostly right; the harm is a wrong lead.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

In the chat: the lost-input warnings (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1640-1680`), 'Farhelm could
not send it to the agent's host' (`:1773`) and the refusals of a prompt (`:3301-3312`). They are drawn word for word
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1324-1328`).

For Stop, Restart and Delete: `stopped_direct_refusal` and `retrying_host_refusal_for`
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:682-742`, `:1158-1182`) and the refusals about an earlier
agent host (`:3488-3509`, `:3640`). One sentence uses the word both ways: 'this session's agent host holds state written
by a newer Farhelm … update Farhelm on this host to use it'.

Verify by reading those strings. Tests in `service/core/tests/direct_agents.rs` pin several of them.

Fix: name what the user knows, for example 'Farhelm lost contact with the agent for a moment' and 'Farhelm can't reach
this session's agent right now, so nothing was stopped; try again shortly'. Keep paths, process numbers and sockets for
the log. `terminal-host-start-error-unreadable.md` is the same kind of wording in a different message.

Confidence: confirmed from source for the words and where they are shown; how often the contact drops was not measured.
Possible cover: `R-S2AWK` (`CONTRACT/global.md`) defines a host as a machine. `R-650Q4` and `R-BQ832` require such
messages without a reason for the word.
