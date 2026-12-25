# The folded work row doesn't warn that command results are unknown

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent runs the tests and they fail with an error, but the agent reports the step as completed. The line you see is
`Worked for 48s`. Other turns say `1 failed command` on that line, so you have learned that no such note means nothing
failed. Only when you open the work does the command's row say `exit unknown`.

## Details

The heading counts only calls the agent reported as failed (`Summary::count`,
`crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:165-190`). The host passes on `completed` and `failed` as
they come and no exit status (`tool_outcome`, `crates/farhelm-supervisor/src/direct_agent/acp.rs:6064-6070`). The
command's own row adds `exit unknown` because, in the code's words, the quiet row "would read as success"
(`transcript.rs:2517`). The heading that hides that row makes no such note.

Fix: say it in the heading's hover help and accessible name, or on the heading itself when it holds a command whose exit
is unknown.

Suggested bucket: `other`. Confidence: confirmed for what is shown. The unverified premise is how often Antigravity
reports a command that exited with an error as completed; the website says it can happen.

Possible cover: R-F20D9 requires the words on the row of a completed command and says nothing of the heading. A fix
should be weighed together with `exit-unknown-label-unexplained` from the same review, which finds the words too
frequent where they do appear.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
