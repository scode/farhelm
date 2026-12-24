# Restart silently starts a new Claude conversation when a wrapper gives Claude another view of its home

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Some users run Claude through a wrapper that shows it a different home folder than the rest of the host sees. Farhelm
then can't find the saved conversation and takes it for missing. Every Restart starts a new conversation without saying
so, and Farhelm forgets which one the session had. Claude's own saved copy is not touched.

## Details

Bucket: `high`. Every Restart of such a session silently starts over and drops the link to the saved conversation. The
transcript survives, and Restart with can name the conversation by hand, so this is not put in highest. FILTER.md does
count losing a valid Resume offer as loss of user-owned work, and on that reading it would be highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-9/c8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-JVJKA describes this exact case, and its summary calls it a 'known gap; see R-KFY26'.
Its detail gives no acceptance and no reason. R-KFY26's reason, 'the conversation is gone either way', is not true here.
The other form of this problem, an agent in a container apart from its supervisor, is left out: that launch form is
retired and supports Delete only (`crates/farhelm-proto/src/launch.rs:1067-1069`).
(crates/farhelm-supervisor/src/service/core/CONTRACT.md R-JVJKA)

Location: `crates/farhelm-supervisor/src/service/core/vendor/positional.rs:45`, with the decision in
`crates/farhelm-supervisor/src/service/core.rs` (about 13705-13725)

When Claude reports its conversation, Farhelm stores the transcript path as Claude gave it
(`StoredValue::ClaudeTranscript` in the `CLAUDE` report policy). Restart later checks that path from the supervisor with
`agent_kind::conversation_saved` (`crates/farhelm-supervisor/src/agent_kind/mod.rs:2811`), which says no only when the
file does not exist. If it says no, Restart runs the start command instead of the resume command and clears the stored
conversation. The only trace is an info line in the supervisor log.

A wrapper that maps another folder over Claude's home makes the reported path valid for Claude and missing for the
supervisor. The conversation is saved and Claude could resume it, but Farhelm starts a new one. The new run reports its
own conversation, whose path is just as invisible, so the next Restart does the same. A wrapper that only changes the
`HOME` variable is not affected, because the reported path then exists for both.

The rules:

- R-JVJKA (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`) says 'the check (R-0ZB62) assumes the supervisor
  sees Claude's filesystem. A wrapper that gives Claude a different view of its home while keeping its process ancestry
  visible would make every Restart of a saved conversation start fresh.' Its summary adds 'known gap; see R-KFY26'. The
  detail doesn't say that this is accepted or why.
- R-KFY26 (`CONTRACT/sessions-restart.md`) gives the reason for starting fresh on a missing file: 'Farhelm cannot tell
  "never saved" from "removed later", and the conversation is gone either way.' Here it is not gone.
- R-XV9Y4 (`crates/farhelm-supervisor/src/service/core/INTERNALS.md`) clears the capture because it 'names a transcript
  that does not exist', which is also untrue here.

Way back: a Restart with that names the conversation skips the check (R-KFY26's exceptions, R-D91AD). The user has to
know the conversation's ID, and nothing tells them that it is needed.

How to verify: run Claude through a wrapper with its own mount over the home folder, let it save a conversation, and
press Restart.

Fix: at the least, tell the user when a Restart starts fresh because no saved conversation was found, and name the
conversation it dropped. Alternatively, state in R-JVJKA's detail that this is accepted and why.

Confidence: confirmed from source; not executed. No particular wrapper was tried.
