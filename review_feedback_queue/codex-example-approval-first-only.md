# The docs' Codex command example only sets approval rules for the first conversation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The docs page on custom commands gives a typical Codex command with `--approve-for-me`, the option that keeps Codex in
its sandbox and reviews its requests. A reader who copies it will expect the whole session to run that way. Codex
applies the option only to the first conversation. After `/new` or `/clear` in the same session, Codex goes back to the
settings in the user's own configuration. If those are looser, for example no approvals and full access, the agent now
runs with that freedom. Farhelm still shows the session as not being in YOLO mode, because the user answered No when
creating it. The page does not mention the limit.

## Details

Bucket: `highest`, because following the documentation can leave an agent with fewer restrictions than the reader
believes. This happens only if the user's own Codex settings are looser than the option. With Codex's defaults the
likely effect is more approval prompts, which alone would be `other`, so triage may lower it.

The example is in `website/src/content/docs/docs/agents/custom-commands.md:74-80`, as an agent command and as a resume
command. The limit is recorded at `crates/farhelm-supervisor/src/agent_kind/codex.rs:500-510`: Codex documents the flag
"as applying to the initial conversation only", so a conversation started later in the same process "would fall back to
the user's own approval and sandbox settings". For its own Guarded mode Farhelm therefore writes the same settings into
a session profile. A command launch gets no such lines (`agent_kind/mod.rs`, about 3987). The Codex page
(`codex.md:33-36`) explains this for Guarded only.

Verify: with looser settings in Codex's configuration, start the example command, use `/new`, and check the approval and
sandbox mode Codex reports.

Fix: use an example that holds for the whole process, by setting approval, sandbox and reviewer through Codex's own
`-a`, `-s` and `-c` options, which the comment in `codex.rs` says apply to every conversation. Otherwise state the limit
beside the example and point to Guarded on the Agent tab. Docs changes go through the docs flow described in
`website/AGENTS.md`.

Possible cover: R-ANTM3 and R-T7RS3 state what Guarded promises, including for later conversations. Neither mentions
commands or this example.

Confidence: confirmed from source that the example has the limit the repository describes. Codex's behavior after `/new`
is the repository's account of Codex's documentation and was not observed.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
