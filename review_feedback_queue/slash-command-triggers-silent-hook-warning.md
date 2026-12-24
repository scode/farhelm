# Typing only a slash command in a new session triggers a false warning about a missing report

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Open a new Codex session, type a command such as /model or /status, and wait a minute before writing the first prompt.
The session shows a warning that Codex should have reported its conversation by now and asks for feedback. Nothing is
wrong: Codex reports only when it gets a real prompt. If the command was one that quits, the ended session keeps the
warning. Muse and Antigravity behave the same way.

## Details

Bucket: `other`. The warning is wrong and asks for feedback, but nothing is lost and it usually resolves with the next
prompt.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-status-2/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: R-C7QWK and R-JWRWJ start the clock at the first Enter and list
exceptions, so the code follows their letter. Neither mentions commands nor accepts a false warning; R-C7QWK's only
accepted gap is an outdated dialog reading.

Location: `crates/farhelm-supervisor/src/service/capture.rs:262`.

submits_a_line (crates/farhelm-supervisor/src/service/capture.rs:262) counts every carriage return not preceded by ESC,
and note_first_input (:226) skips only an Enter on a screen read as a waiting dialog. The 65-second tripwire then checks
for a stored conversation and a startup error (:380-415); it does not check that a prompt was sent, or that the agent is
still running (only LastOutcome::Error is excluded, not Exited). hook_silent_text
(crates/farhelm-supervisor/src/service/notifications.rs:220) then says the agent 'normally reports its conversation to
Farhelm once you submit your first prompt, so it should have by now' (Codex and Muse; Antigravity's says 'after your
first prompt'), which is false here. The enum behind that wording says of Codex and Muse that 'a session never prompted
never reports' (crates/farhelm-proto/src/lib.rs, restart_readiness). note_first_input's own docs say the notice 'must be
true'.

That slash commands do not trigger the report: R-MV6RX and R-K9YVJ say these agents report at the first prompt.
docs/harness-drift-tests.md (conversation_rotation) records that Codex 0.172.0 reports a /clear only with the next
prompt, and R-XW9NN says Muse defers its report after /clear and /new until a prompt is submitted. Claude and Grok Build
2.x report at startup, so they are not affected.

The warning resolves once a later prompt is reported and Restart can resume; it stays unresolved if the agent has quit.
The tests cover the bytes of an Enter, pastes and dialogs, not a line that is a command
(only_a_real_enter_submits_a_line, a_dialog_enter_waits_for_the_next_prompt_enter).

Fix: start the clock on evidence of a turn rather than of an Enter, for example the first Working reading after an Enter
for agents with a dedicated reader, and skip launches that have exited before one. The rule needs the same change.

Suggested bucket: other. The warning is wrong and asks for feedback, but nothing is lost and it usually resolves.
Confidence: likely. The code path is confirmed from source, not executed. The unverified premise is that no slash
command other than /clear and /new starts the report in the current agents.

possible_cover: R-C7QWK and R-JWRWJ define the clock by the first Enter and list exceptions, so the code follows their
letter. Neither mentions commands or accepts a false warning, and R-C7QWK's subject is a launch whose hook 'should have
reported'.
