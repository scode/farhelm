# A relative folder is refused only after the user approved the create, in words about Farhelm's internals

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent gives a create a relative folder, as `farhelm spawn` accepts. The user sees an approval card and clicks Allow.
Then the command fails with a sentence about which process a path would resolve against. It does not say what to do,
which is to give the full path of the folder on the target host. The corrected command needs a second approval.

## Details

`agent create` sends `--cwd` as typed (`crates/farhelm/src/main.rs:376-392`). `farhelm spawn` resolves a relative folder
itself (`spawn_cwd`, `crates/farhelm/src/agent_client.rs:452`), which is right there because it always runs on the same
host. `create_for_agent` calls `approve_launch` (`crates/farhelm-helm/src/agent_requests.rs:2312`) and only then sends
the create. The supervisor refuses it in `ensure_cwd_usable`
(`crates/farhelm-supervisor/src/service/core.rs:4391-4400`). One case is checked earlier: a launch that carries
workspace trust reads the folder before the card (`agent_requests.rs:2262-2272`), but trust is off by default.

Fix: refuse a folder that starts with neither `/` nor `~` in the command or before the card, and say "give the full path
of the folder on the target host, or one that starts with ~". The template write in `template-saves-relative-folder.md`
needs the same check.

Suggested bucket: `other`, because it costs one wasted approval and nothing is lost.

Confidence: confirmed from source.

Possible cover: none found.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
