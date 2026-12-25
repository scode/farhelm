# Spawning from a sandbox template is refused with advice that drops the sandbox

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user tells an agent to spawn a helper from a template that starts a sandbox. The refusal says that the template "sets
a host", which it does not, and to use `farhelm agent create --host`. Following that starts the session directly on the
named host, not in a sandbox. The right command is the same create without `--host`.

## Details

`resolve_with` (`crates/farhelm-helm/src/agent_launch.rs:236-248`) turns every spawn refusal about the field "host" into
that sentence. `apply_template` uses the same field name for a recipe target
(`crates/farhelm-proto/src/launcher.rs:1321-1326`). With `--host` given, the template's target is cleared without a word
(`agent_launch.rs:205-217`); that half is `host-option-silently-drops-template-sandbox.md`.

Fix: for a template with a recipe target, say that it starts a new sandbox or container and to use
`farhelm agent create --template NAME` without `--host`.

Suggested bucket: `highest`, because following the advice loses the isolation the user chose, the same harm as in the
other file. It is not certain that this counts as a security consequence, since the card shows an ordinary host, so it
is placed in the higher bucket. Otherwise it is `other`, a misleading message.

Confidence: confirmed from source for the text and its result. That an agent follows it literally is likely.

Possible cover: R-V8Z4G, R-RWJSJ and R-4FDET specify the behaviors, not the advice.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
