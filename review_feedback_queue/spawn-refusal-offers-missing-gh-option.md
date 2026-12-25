# `farhelm spawn` without a folder is told to use `--gh`, which it does not have

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone runs `farhelm spawn` without a folder and is told that `--cwd` or `--gh` is required. Wanting a repository
checkout, they add `--gh owner/repo` and get a usage error, because this command has no such option.

## Details

`resolve_with` (`crates/farhelm-helm/src/agent_launch.rs:293-297`) has one message for create and spawn, although it
knows which one it serves: the arm just above (286-291) words its own refusal for spawn. Spawn's options
(`crates/farhelm/src/main.rs:88-145`) have `--cwd` and no `--gh`, and a template with a checkout is refused there as
well.

Fix: for a spawn, say "--cwd is required unless a template sets a folder".

Suggested bucket: `other`, because it costs one failed attempt.

Confidence: confirmed from source.

Possible cover: none. R-MA7AJ says that spawn never takes a checkout, which supports the finding.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
