# Restart starts a blank Claude conversation when the supervisor cannot see a transcript that exists

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user runs Claude behind a wrapper that gives it a different home folder, such as a sandbox, and presses Restart on a
session with real work in it. Instead of continuing, Farhelm starts an empty conversation, says nothing, and forgets
which conversation the session had. Each later Restart does the same once the new run has reported its own conversation.

## Details

Bucket: `high`. An ordinary Restart silently drops the user's conversation and forgets which one it was. The transcript
itself survives and can be resumed by hand, which keeps it out of highest unless losing the link counts as losing the
conversation.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-1/f2`, `sup-agent-kind-1/f1`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-JVJKA (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`) describes the wrapper
case. Its summary says "known gap", but its detail gives neither an acceptance nor a reason. R-KFY26
(`CONTRACT/sessions-restart.md`) covers a transcript that was never saved or was removed, because "the conversation is
gone either way", which is untrue here. R-3XDE5 calls a Restart that silently loses the conversation a bug and does not
list this case.

An unnamed Restart picks the transcript to check at `crates/farhelm-supervisor/src/service/core.rs:13533-13561`. After
the stop, core.rs:13713-13725 runs the start command when conversation_saved (`agent_kind/mod.rs:2811-2813`) returns
false. That happens whenever opening the file gives NotFound (`agent_kind/records.rs:50-61`), which also results when a
parent folder is missing from the supervisor's view. The path is the one Claude reported from inside its own view. It is
stored with no check that the supervisor can see it (service/core/vendor/positional.rs around 228,
agent_kind/claude.rs:44). A fresh start then always clears the captured conversation (`core.rs:13757-13783`, R-XV9Y4).
The comment above that line assumes the transcript does not exist. The only trace is an info log line (13717-13720).

Route: create a Claude launch with a wrapper prefix, or a command launch, that puts another directory over Claude's home
or config folder while keeping the process tree visible and letting Claude's hook reach Farhelm. Submit a prompt, then
press Restart. A transcript location that is not mounted at Restart takes the same branch. Established from source only;
no wrapper was run.

Attribution is by process position (`procs/positional.rs`), so the report of a wrapper that keeps process ancestry
visible is accepted.

Why it is wrong: R-3XDE5 (CONTRACT/sessions-restart.md) says a Restart that silently loses the conversation is a bug,
not a fallback, apart from the accepted cases it lists. R-JVJKA is not in that list. R-KFY26 rests on the conversation
being gone either way, which is false here: the resume command would run inside the same wrapper, where the file exists.

Verify: read the lines above. A unit test can store a capture whose transcript folder does not exist and observe that
the start command runs. The tests in core/tests/claude_restart.rs create that folder for every case (line 128), so none
covers a location the supervisor cannot see.

Fix: start fresh only when there is evidence that the supervisor sees the same files Claude does, and resume otherwise.
One option is to record, when a report is admitted or later, that the supervisor has seen the reported transcript or the
config folder it belongs to. The transcript's folder merely existing is weak evidence, because the user may also run
Claude outside the wrapper. The spec should also say whether the R-JVJKA case is accepted.

At least, tell the user that a fresh conversation was started.

Confidence: the branch and its effect are confirmed from source. The unverified premise is that a wrapper of this kind
lets Claude's hook reach the Farhelm program and state directory, so that the report is admitted at all. How common such
setups are is unknown.

Possible cover: R-JVJKA describes the case: "A wrapper that gives Claude a different view of its home while keeping its
process ancestry visible would make every Restart of a saved conversation start fresh." The text neither accepts this
nor gives a reason. A search of the contracts, the supervisor specs and `spec-lore/HISTORY.md` found no acceptance
elsewhere. See also R-KFY26 and R-XV9Y4 (`service/core/INTERNALS.md`).
