# After /clear nothing names the old conversation or offers a way back to it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user runs `/clear`, on purpose or because it is the first row of the slash menu. The pane goes blank. Nothing says
that a new conversation was started or which one was left. Later they want an answer or a plan from the old one. Restart
now resumes the new, empty conversation. Restart with… can open another one, but asks for a conversation ID that Farhelm
never showed. As far as the app tells them, the work is gone.

## Details

Bucket: `high`: an ordinary command with a lasting effect and no visible way back. The agent most likely still has the
conversation, so what is established is that Farhelm hides the way to it. It would be `highest` if the agent is shown to
drop the old conversation.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`new_conversation_opened` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3182-3262`) replaces the session's
conversation ID, clears the plan and the calls, and starts a fresh transcript. Its only notice is the count of discarded
prompts. The old ID is dropped without being reported. In the app a conversation ID appears only as an input of the
launcher; its help sends the user to an error message for the ID
(`crates/gui/farhelm-gui/src/launcher/view/more_options.rs:350-362`), and only a failed start writes one.

Verify by clearing a conversation in a driver test and reading the events of the new transcript.

Fix: open the new transcript with one line such as 'New conversation started. The previous one was <id>; Restart with…
can reopen it', with the ID easy to copy or a control that does it. After that Restart the pane must also show the right
history: see `resumed-conversation-opens-blank.md` and `restart-other-conversation-keeps-old-transcript.md`.

Confidence: confirmed from source that nothing names the old conversation. The unverified premise is that the agent
reopens it by ID. Possible cover: `R-BWGME` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) says 'A
successful fresh transcript carries no old conversation text'. That rules out the old text, not a line with the ID, and
gives no reason.
