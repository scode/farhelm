# Product rules disagree on whether a first message alone rebuilds the replacement launch

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

Following the creation rule literally would discard the saved launch when the agent supplies only a new first message.

## Details

CONTRACT/agent-cli-launch.md:93-99 explicitly counts --prompt and --prompt-file as launch flags but excepts them from
rebuilding. CONTRACT/session-creation.md:41-43 (R-DMGBE) says any agent replacement other than one without flags or
template composes anew. crates/farhelm/src/main.rs:1196-1204 puts prompts in the launch edits.
crates/farhelm-helm/src/agent_requests.rs:3374-3393 correctly copies the stored launch with a prompt alone. Use
R-NSDWM's copy predicate in R-DMGBE and the parallel shorthand in CONTRACT/launch-agent-options.md:162,
CONTRACT/durability-and-upgrades.md:141, the Cursor and Grok retirement rules and the wrapper example in
crates/farhelm-proto/src/launch/CONTRACT.md:290. The exact copy retains its wrapper prefix without applying the size and
word limits again. Verify by comparing the prompt-only branch with these summaries.

Suggested bucket: other, a specification contradiction with correct current behavior. Confidence: confirmed by source.

Possible cover: R-NSDWM and R-MDQ4B state the intended behavior.

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review request/f2, relay/c1.
