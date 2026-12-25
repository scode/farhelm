# A chat session whose agent process is lost says its terminal is gone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user reads a conversation with Antigravity (Farhelm). The machine runs out of memory and the helper process behind
the agent is killed. The conversation vanishes and a card says 'This session's terminal is no longer running' and that
'it may have exited outside Farhelm, never started, or been lost on the host'. This kind of session is offered as one
that is not a terminal. The user isn't told that the text can't come back, or that the agent itself probably still
remembers the conversation.

## Details

Bucket: `other`. The loss of the text is specified and Restart is offered; the explanation is what is wrong, and the
case is uncommon.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`reason` and `text` (`crates/gui/farhelm-gui/src/session_pane/card.rs:101-110`, `:266-312`) have one lead for every
session whose terminal is reported missing. They vary for a shell, a retired agent and an old Grok, not for a directly
integrated agent. The report comes from `host_missing` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2713`)
after the runtime has dropped the transcript (`:3689-3699`). After a host reboot the card has other words, which are
right.

Verify by passing `text` a row with such a launch, status Exited and the terminal missing.

Fix: for a directly integrated agent, say that Farhelm lost the agent and the conversation shown here, and that Restart
continues the conversation with the agent. `resumed-conversation-opens-blank.md` is what the user meets next.

Confidence: confirmed from source for the text; not observed. Possible cover: `R-VVYHG` (`CONTRACT/direct-agents.md`)
and `R-KTME5` say that the transcript does not outlive that process. They do not say what the user is told.
