# Starting Pi or OMP on a session file is refused when its path is over 128 characters, without saying why

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone starting a Pi or OMP session on an existing session file by its absolute path is refused when the path is longer
than 128 characters. The message lists spaces, quotes, dashes and placeholders, none of which apply, so nothing tells
them the path is too long.

## Details

Bucket: `other`. The launch is refused safely, and a shorter relative path works around it. How often default Pi and OMP
paths are longer than 128 bytes is not established; if usually, it could be high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-MT5QX sets 128 printable ASCII characters for the agent CLI's --conversation without
mentioning file paths; R-Q5V18 refuses 'oversized' selectors with no size. Neither covers the message.
(crates/SHARED/agent-relay.md R-MT5QX; CONTRACT/session-creation.md R-Q5V18)

Location: `crates/farhelm-proto/src/conversation.rs:45`.

`is_plausible_conversation_id` (`crates/farhelm-proto/src/conversation.rs:43-51`) caps the value at
`MAX_CONVERSATION_ID_LEN` = 128 (line 7, documented as the bound of a 'bare conversation selector').
`validate_named_conversation` (55-60) applies it to every named start, and `validate_launch_conversation` (64-70) adds
only the tilde check for harnesses whose selector is a file.

Route: New/Clone, Agent tab, Pi or OMP, More options, session file: `crates/gui/farhelm-gui/src/launcher/request.rs:643`
shows the refusal; the helm repeats it at `crates/farhelm-helm/src/launches.rs:1349` and the supervisor at
`crates/farhelm-supervisor/src/service/core.rs:1932`. Captured session paths are allowed 4096 bytes
(`crates/farhelm-supervisor/src/agent_kind/mod.rs:495`), so Farhelm can itself hold and resume a path the user cannot
enter. The refusal text (line 57) omits both the length bound and the ASCII-only rule. The one test
(`named_conversation_ids_keep_the_custom_agent_contract`) covers 128/129 bytes for ids only, never a file selector.

Verify by reading the three call sites.

Fix: give file selectors a path-sized bound and name length and non-ASCII in the refusal.

Confidence: confirmed from source for the cap and message. How often default Pi/OMP paths exceed 128 bytes is not
established.

Possible cover: `crates/SHARED/agent-relay.md` R-MT5QX holds an agent's --conversation to 'a non-empty literal of at
most 128 printable ASCII characters', so the number is specified for the agent CLI, without mentioning file paths or
saying the consequence is accepted. `CONTRACT/session-creation.md` R-Q5V18 refuses 'oversized' selectors with no size;
R-2H1PS says Pi and OMP take a session file. Raising the bound needs R-MT5QX changed too; the message fix does not.
