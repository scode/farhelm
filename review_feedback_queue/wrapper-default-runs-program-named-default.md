# The manual's way to reset a template's choice does not work for `--wrapper`

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The manual for agents says to pass `default` to reset a choice that a template set. For the wrapper this does something
else: the session is started through a program called `default`, which does not exist. No other option removes the
wrapper, so "use my review template without the wrapper" cannot be done, and the attempt produces a session that cannot
start.

## Details

The manual's sentence is at `crates/farhelm/src/agent_instructions.rs:209-210`. `--model`, `--effort` and
`--permissions` treat `default` as a reset (`crates/farhelm/src/main.rs:1022` and `1051`, and
`LaunchEditFlags::fields`). `parse_wrapper_prefix` (`main.rs:1015-1017`) calls `split_wrapper_prefix`
(`crates/farhelm-proto/src/launch.rs:1172`), which has no reset word. The helm checks only the form of the words
(`crates/farhelm-helm/src/launches.rs:529-535`) and puts them before the agent's command. In
`farhelm agent template edit` the same option would save that wrapper into the template.

Fix: name the options `default` works for. Add `--no-wrapper`, like the existing `--no-resume-command`, or say that a
template's wrapper cannot be removed.

Suggested bucket: `other`, because on most hosts the user sees the odd command on a card, and the failed session is
visible.

Confidence: confirmed from source up to the composed command. That the start then fails follows when no program of that
name exists.

Possible cover: none. R-M69AZ describes `--wrapper` without a reset.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
