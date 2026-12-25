# Starting a session with an empty message file is reported as a success

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A script or an agent starts a session and passes the first message from a file or a pipe. The file was never saved, or
the program that should have written it failed. Farhelm starts the session anyway and prints its ID and "created". The
caller reports that the work has started. The user comes back later to a session with nothing to do. An empty message to
a running agent is refused, so only a new session hides the mistake.

## Details

`read_initial_prompt` (`crates/farhelm/src/main.rs:1255-1275`) checks only with `check_initial_prompt`
(`crates/farhelm-proto/src/launcher.rs:543-556`), which tests size and control characters. The check for running agents
next to it refuses blank text, and its comment says that initial prompts "retain their existing empty-text rule",
without a reason. The helm (`crates/farhelm-helm/src/agent_launch.rs:363-371`) passes the empty text on.

Fix: refuse a blank `--prompt-file`, and a blank standard input, for create and spawn, naming the source. A template
edit may still need `--prompt ''` to blank a saved prompt.

Suggested bucket: `other`, because the mistake starts outside Farhelm and the session itself is intact.

Confidence: confirmed from source that the empty message is accepted and passed on. How each agent treats it was not
checked.

Possible cover: only the code comment quoted above. No rule was found.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
