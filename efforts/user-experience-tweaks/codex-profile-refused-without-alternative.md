# A user with a Codex profile is told to remove it and not told what to do instead

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Codex users can keep named profiles, for example one for work with its own model and provider. In Farhelm's launcher,
putting `--profile work` in Custom permission flags is refused: Farhelm needs that option for itself. The message says
to remove it and stops there. If the user then writes their own command with the profile and declares it as Codex, so
that it can be restarted, Codex itself refuses to start because the option appears twice. Nothing in the app or the docs
says how to use a profile's settings with Farhelm.

## Details

Bucket: `other`. Codex still works without the profile, and the failures are visible.

The refusal is in `crates/farhelm-helm/src/launches.rs:800-821`: "Remove any -p or --profile option from Custom
permission flags. Farhelm uses --profile itself to pass Codex its per-session settings." The comment above it records
that Codex 0.177.1 refuses a second `--profile` outright. On the Command tab a declared Codex command gets the same
option through `{farhelm_args}`, with no check.

Two things work: moving the profile's settings to the top level of Codex's `config.toml`, or running the command without
declaring an agent type, which gives up tracking and Restart.

Verify: launch a command `codex {farhelm_args} -p work` declared as Codex and read the pane.

Fix: add the alternative to the refusal, for example "Put the profile's settings in your Codex config.toml instead, or
run Codex from the Command tab without an agent type." Say the same in the docs pages for Codex and for custom commands.
The refusal for Claude's `--settings`, added on main in #6142, already names an alternative in this way.

Possible cover: R-QTED7 specifies the refusal, and R-EM332 lists the duplicate in commands as a failure the user can
see. Neither says that no guidance is needed.

Confidence: confirmed from source for the message and the missing guidance. Codex's reaction to two profiles is the
repository's recorded observation and was not repeated.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
