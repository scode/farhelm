# The custom agent guide's sample hook fails outside Farhelm, where the guide says it is silent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user connects their own agent to Farhelm on a remote server and copies the guide's sample hook, whose comment says
"Safe outside Farhelm too: exits 0 silently". In a Farhelm session it works. When they or a colleague run the same agent
over plain SSH, the shell cannot find the `farhelm` command there and the hook fails. Many agents show that as an error
at every start, and the comment sends the user to look elsewhere.

## Details

The sample is in `website/src/content/docs/docs/agents/custom-agent-contract.md:192-198` and runs
`exec farhelm custom-agent report-conversation --id "$1"`. The promise is at line 122 and in the test case at 234-238.
It holds only when the program can be run at all. Farhelm puts its own folder on PATH only inside its sessions. Remote
setup installs `~/.local/lib/farhelm/farhelm` and adds no link (`crates/farhelm-helm/src/provisioning/plan.rs`). The
same text is printed by `farhelm custom-agent spec`, which coding agents are told to follow.

Fix: guard the sample, for example with `[ -n "$FARHELM_SESSION_ID" ] || exit 0` before the `exec`, and say that
`farhelm` is on PATH only inside a session. The end-to-end test runs the program by its path, so it cannot show this
(`crates/farhelm/tests/e2e/hook_identity.rs:2261`).

Suggested bucket: `other`, because few users write such a hook, and the error is visible but harmless.

Confidence: confirmed from source and the document for the missing guard and PATH. How a given agent shows a failed hook
is likely, not observed.

Possible cover: none. R-6GZAH covers the reporter once it runs. This page is the contract document that code changes may
edit.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
