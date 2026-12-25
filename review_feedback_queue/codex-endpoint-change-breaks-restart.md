# Turning a host's Codex API endpoint on or off makes earlier Codex conversations fail to restart

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host's settings let the user give Codex an API endpoint of its own. The help there says to restart a running session
to pick up a change. When the endpoint is added or removed, that advice breaks sessions: Farhelm stops the running
agent, and Codex then refuses to open the conversation because it was started with a different provider. This affects
every earlier Codex conversation on the host at once, and nothing links the failure to the setting.

## Details

Farhelm writes `model_provider = "farhelm"` and the definition of that provider into its Codex profile only while the
host has an endpoint (`crates/farhelm-supervisor/src/agent_kind/codex.rs:541-568`). Codex stores the provider with each
conversation.

- Endpoint removed: conversations started with it name the provider "farhelm", which is no longer configured.
- Endpoint added: earlier conversations name Codex's own provider, and Farhelm's profile now asks for "farhelm".

In Codex's public source on 2026-12-24, `load_for_resume` in `codex-rs/app-server/src/config_manager.rs` checks that the
saved provider is configured. It refuses a different one with "Cannot change this thread's model provider from ... to
... on resume." The terminal client treats a provider set by a profile as an explicit request
(`codex-rs/tui/src/app_server_session/provider_selection.rs`).

The advice is at `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:165-166`: "Restart a running session to pick
up a change." The guide's section on credentials for an SSH host
(`website/src/content/docs/docs/using/manage-hosts.mdx:59`) says changes apply to restarts. Changing only the address or
the token of an existing endpoint is fine, because the provider keeps its name.

To verify, start a Codex session on a host with an endpoint, submit a prompt, set the endpoint to None and press
Restart.

Fix: remember whether a conversation was started with the endpoint. When that has changed, say so before the running
agent is stopped and offer Replace or restoring the setting. At the least, correct the help and the guide.

Suggested bucket: high. One setting affects all earlier Codex conversations on the host, the agent is stopped first, and
the app's own advice leads there. The conversations are not deleted, and undoing the change should make them open again.
Confidence: likely. Farhelm's part and Codex's source were read; the refusal was not observed.

Possible cover: R-V0VJX, R-D20J7, R-MQEMM and R-GGTZ5 describe how the endpoint is applied and removed. None mentions
conversations started with the other provider.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.

Sandboxes and containers behave the same after their recipe has changed and they have reconnected, and the recipe editor
gives the same advice to restart (`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:107`). Opening the
conversation by its ID fails as well.

In Codex `rust-v0.180.0`, `merge_persisted_resume_metadata` restores the saved provider, and `core/src/config/mod.rs`,
about line 4397, then answers "Model provider `farhelm` not found". The test
`codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer` never changes the endpoint to None. A
possible fix is to tell Codex explicitly which provider to use on every resume.
