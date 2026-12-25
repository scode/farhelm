# Editing an agent session as a command drops its agent type and Restart without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user clones a Claude session, or uses Replace with, and moves to the Command tab to add one flag by hand. The command
line of the original is already there, so it looks like the same session in editable form. It is not: the agent type is
unset, so the new session has no agent status, no conversation tracking and no Restart. The form does not mention the
change. The user finds out when they want to restart.

## Details

Bucket: `other`. The session runs, and the user went to a different tab on purpose, but what they lose is not visible.

`crates/gui/farhelm-gui/src/launcher/draft.rs:638-643` fills the command from the session's displayed command and leaves
the declared agent empty. `draft_tests.rs:779-783` pins the seeding. The displayed command has Farhelm's own
`{farhelm_args}` marker removed (`crates/farhelm-proto/src/session_launch.rs:540` and 938). A user who notices and sets
the agent type is therefore told that the command must contain `{farhelm_args}`, and has to work out where it goes.

One marker is not removed. An Antigravity session in a trusted folder has `--settings {antigravity:trusted-cwd}` in its
command (`crates/farhelm-helm/src/launches.rs:1107-1113`). In a command launch that marker stays literal text, as the
test at `crates/farhelm-proto/src/command_shell.rs:325` pins, so the copied command passes Antigravity a settings value
that means nothing. How Antigravity reacts was not checked.

Verify: build a Clone draft from an agent session, switch to the Command tab and read the command, the agent type and
the resume command.

Fix: seed the agent type, the `{farhelm_args}` marker and the resume command from the source session, which has them.
Otherwise say on the Command tab that the copy runs as a plain command without tracking or Restart. Do not seed markers
that commands do not fill in.

Possible cover: R-YXP5M and R-G0SAA describe command launches and what Restart needs. Neither says that a session copied
to the Command tab may lose these silently.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
