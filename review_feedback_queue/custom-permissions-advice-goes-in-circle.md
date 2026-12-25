# The refusal of `--permissions custom` sends someone who is writing a template to templates

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent to start sessions with their own permission flags. The agent is told that custom flags are
available through launch templates. It creates a template with the same option and gets the identical sentence. No
command can set such flags. Only the user can, in the app, and the message never says so.

## Details

`parse_permissions` (`crates/farhelm/src/main.rs:1044-1050`) parses `--permissions` for create, spawn, template create
and template edit alike, through `LaunchEditFlags`. `LaunchEditFlags::fields` always sends `permission_flags: None`. The
app's launcher does offer Custom permissions with typed flags.

Fix: say that only the user can set custom permission flags, in the Farhelm app, and that an agent can then apply a
saved template with `--template NAME`.

Suggested bucket: `other`, because the agent can ask the user, and nothing is lost.

Confidence: confirmed from source.

Possible cover: none found.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
