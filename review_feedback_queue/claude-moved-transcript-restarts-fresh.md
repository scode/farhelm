# Restart can start a new conversation after `/cd` moves a Claude session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Claude's `/cd` moves a running session to another folder, and its saved conversation moves too. Farhelm still looks at
the old place until the next report. A Restart in between can silently start a new conversation and drop the old one
from the session, although it is still on disk.

## Details

Bucket: `high`. Restart silently starts a new conversation and the session forgets the old one, which stays on disk. If
Claude reports the move at once, the window closes and this drops to `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-2/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (review_feedback_queue/FILTER.md, "Harm whose route
is not established in shipped code")

Location: `crates/farhelm-supervisor/src/agent_kind/claude.rs:73`.

claude::transcript (claude.rs:73) hands the reported path to unsaved_conversation_check (agent_kind/mod.rs:2784), and
conversation_saved answers false only when nothing exists there. Restart then runs the start command (R-KFY26;
service/core.rs:13713) and clears the capture (R-XV9Y4). Every accepted report, Stop included, rewrites the stored path
(service/core/vendor/positional.rs, StoredValue::ClaudeTranscript), so the exposure lasts only from a move until the
next report; an interrupted turn may produce none. Checks done: the report policy, the hook argv, the Restart tests, the
rules below, and a search of lore, spec-lore, CONTRACT and the drift-test doc for any observation of Claude moving a
transcript or changing project directory mid-session; none found. Missing premise: that some Claude version changes the
transcript path of a running conversation. What would settle it: a drift run that changes Claude's working directory or
worktree mid-session and compares transcript_path across hook events. Possible fix: do not take a missing file as 'never
saved' once the session is known to have completed a turn.

Suggested bucket: other, because no route is established; high if one were (the transcript would still be on disk, so
the conversation is not destroyed). Confidence: mechanism confirmed in source, premise unverified.

possible_cover: R-KFY26 (CONTRACT/sessions-restart.md:181) covers 'a file missing after real turns alike', giving as
reason that 'the conversation is gone either way', which would be false for a moved file. R-JVJKA
(crates/farhelm-supervisor/src/service/core/CONTRACT.md:307) records as a known gap that 'a home-remapping wrapper or
Claude's own retention cleanup makes Restart start fresh'; it does not name a relocated file. For OMP the equivalent is
stated outright (R-X27CD, CONTRACT/harness-omp.md:181).

The reviewer proposed dropping it unless the premise is shown. Basis R-KFY26: 'This covers Claude never having saved the
conversation it reported (as before its first prompt) and a file missing after real turns alike: Restart runs the start
command instead of failing to resume.'

Added when recorded: an independent check found that Claude Code's changelog documents such a move, which supersedes the
statements above that none is known. Version 2.1.169 added `/cd` "to move a session to a new working directory", and
2.1.251 "Fixed session transcripts being silently overwritten when a directory change relocated a session onto an
existing same-ID transcript". Farhelm hooks only SessionStart and Stop, so a Restart after `/cd` and before the next
completed turn can find nothing at the old path. Still open: whether Claude sends a SessionStart report on `/cd`, which
would close the window. It was not run.
