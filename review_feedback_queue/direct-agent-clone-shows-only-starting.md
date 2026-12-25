# An agent without a terminal shows only "Starting" while a large repository downloads

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches Antigravity (Farhelm) in a new managed checkout of a large repository. While Git downloads it, which can
take many minutes, the pane shows "Starting" and nothing that moves or counts. In a terminal session the same launch
shows Git's percentage. The user cannot tell a slow download from a stuck one and may stop it, which leaves a partial
checkout. The docs promise progress notices here.

## Details

The fetch and the clone (`crates/farhelm-supervisor/src/launch.rs:3254-3297`) do not ask Git for progress, and Git by
default shows it only on a terminal. For this kind of agent its output goes to a pipe. The activity line is the fixed
text at `crates/gui/farhelm-gui/src/direct_agent/view.rs:539-542`, with no time beside it. The promise is in
`website/src/content/docs/docs/using/start-a-session.mdx:150`.

Passing `--progress` alone is not enough. The reader splits output on newlines only
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs:440-492`), while Git redraws its progress with carriage returns,
and only the first 40 lines are shown (`:204`).

A fix names the step ("Downloading the repository"), shows the elapsed time, and passes on Git's progress at a limited
rate.

Confidence: likely. Farhelm's part is confirmed from source. The unverified premise is Git's documented silence on a
pipe, which was not run.

Suggested bucket: `other`. It affects one kind of agent and only long downloads. It could be `high` for large
repositories.

Possible cover: `R-20EX4` gives visible progress as the reason for these notices, which this does not reach. `R-0STE1`
fixes the word "Starting".

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.

Nothing limits how long this may take. Git's progress phases, if passed on as they are, would arrive as one long line at
the end, so they need to be split at carriage returns. The elapsed time belongs to
`hung-agent-start-shows-only-starting.md`, and the limit on the number of lines shown to
`startup-output-stops-at-forty-lines.md`.
