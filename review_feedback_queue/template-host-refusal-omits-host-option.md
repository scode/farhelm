# A template pinned to a reinstalled host is refused without saying that `--host` makes it work

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reinstalls a host and adds it again under the same name. An agent uses a template that was pinned to it and is
told that "its host names an install no host here has". The host is listed and connected, so the message looks wrong. It
does not say which host was meant, that a template remembers one installation and not a name, or that adding `--host` to
the same command works.

## Details

The text comes from the shared template code (`crates/farhelm-proto/src/launcher.rs:1299-1304`, format at 912-919), and
`resolve_with` passes it on for a create (`crates/farhelm-helm/src/agent_launch.rs:236-248`). Only the spawn case gets
words for the command line. The comment on `resolve` says that such a template "stays usable with an explicit `--host`"
(`agent_launch.rs:121-127`), but neither the refusal nor the manual does.

Fix: for a create, add "pass --host to choose a host for this launch, or change the template with farhelm agent template
edit NAME --host HOST".

Suggested bucket: `other`, because the refusal is safe and only lacks its known remedy.

Confidence: confirmed from source.

Possible cover: R-N5PTQ (`CONTRACT/templates.md`) specifies that the pin stops applying after a reinstall. It does not
cover the words.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
