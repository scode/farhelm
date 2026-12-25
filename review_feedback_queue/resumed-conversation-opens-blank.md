# Continuing a conversation can open an empty chat with no explanation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The host reboots. The session's card says that restarting resumes the conversation. The user presses Restart and gets an
empty pane with a ready prompt: no earlier messages, no 'Restarted' line, no word that the text was not kept. The agent
does remember everything, but the user has every reason to think that the conversation is gone. They explain it all
again, or press Replace and really lose it.

The same happens when they start a session on an existing conversation ID, as the documentation describes. They can't
tell whether the ID was right.

## Details

Bucket: `high`. Reboots are ordinary, and the screen contradicts what was promised a moment before.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

With no previous run to read, `restart_carry` returns an empty transcript
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:875-877`), and the separator is added only when something
is carried (`:900-906`). The driver continues with `session/resume` whenever the agent advertises it
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:2063`), which replays no history, and `opened` (`acp.rs:2201`) adds
no notice. `session/load` would bring the history back; it is used only without `session/resume` or after it failed. The
app says 'Earlier transcript not shown' only for a transcript that was cut
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2011-2017`).

Verify with `restart_after_reboot_keeps_the_viewers_model_and_effort`
(`crates/farhelm/tests/e2e/direct_agents.rs:848-901`), which pins one `session/resume` and the earlier answer being
absent.

Fix: when a conversation is continued and there is no transcript to carry, prefer `session/load` if the agent offers it.
Otherwise open with a line such as 'Continuing conversation <id>. Its earlier messages are not shown here.' After a
reboot, say that queued prompts were lost too.

Confidence: confirmed from source and that test. `efforts/direct-agent-experience.md` ('Review of
antigravity-acp-mode-config') records Antigravity 1.6.1 restarting by `session/resume` and also answering
`session/load`. Possible cover: `R-VVYHG` (`CONTRACT/direct-agents.md`) and `R-8D35C` say that the transcript does not
survive a reboot, and `R-A6JEC` that resume is tried first. None accepts saying nothing.
