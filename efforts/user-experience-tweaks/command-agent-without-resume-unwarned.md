# Declaring an agent for a command does not say Restart also needs the Resume option

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On the Command tab, a user picks Claude Code as the agent type because its help says "so Farhelm can track and resume
it". They launch. Later the agent stops, and Restart is not available: "This command has no resume command, so it can't
be restarted." They also needed to tick Resume and write a second command. The form showed that checkbox but never said
that leaving it off means the session cannot be restarted.

## Details

Bucket: `other`. The conversation still exists on the host, and Replace with or Clone lets the user write a command that
resumes it by hand. The restart they were led to expect is not available.

`crates/gui/farhelm-gui/src/launcher/view.rs:2504-2506` gives the Agent type field the help "The agent this command
runs, if any, so Farhelm can track and resume it". The Resume checkbox appears below it (2582-2594) with the help
"Resume: give the command a way to pick its conversation back up after a restart". With an agent declared and Resume
off, the only line drawn is about where to put `{farhelm_args}`. The refusal appears afterwards, from
`launcher/entry.rs:434-437`.

The Agent tab does warn when a choice makes restarting impossible (`launcher/view/more_options.rs:129-130`), so the form
already has a pattern for this.

Verify: on the Command tab choose an agent type, leave Resume off, and read every line and help text of the form.

Fix: while an agent is declared and Resume is off, show a line such as "Without a resume command, this session can't be
restarted." Change the Agent type help so that it does not promise resuming by itself.

Possible cover: R-G0SAA states that Restart needs a declared agent, a resume command and a captured conversation. It
does not say that the user need not be told. The docs page on custom commands explains all three conditions.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
