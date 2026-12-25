# Claude Code and Codex need different base URLs for one gateway, and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You want Claude Code and Codex to use the same gateway. Both fields ask for a base URL and show the same example, so you
enter the same address twice, and Farhelm reports that the credentials were saved and sent. Claude Code works. Codex
starts and fails at the first prompt with an error from the gateway. If you enter the usual address ending in `/v1` in
both, it is the other way round. Nothing says that the two agents add different paths to the address.

## Details

Claude Code asks for `/v1/messages` under the configured address and Codex for `/responses`. The live credential test
records exactly this (`crates/farhelm/tests/e2e/real_agent_capture/drift/credential_delivery.rs`, `path`). Farhelm
passes the text through unchanged, as `ANTHROPIC_BASE_URL`
(`crates/farhelm-helm/src/provisioning/agent_endpoints.rs:23`) and as the Codex provider's `base_url` with the Responses
protocol (`crates/farhelm-supervisor/src/agent_kind/codex.rs:551-570`).

Both fields use the placeholder `http://127.0.0.1:8080` (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:89`,
`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:45`) and the same help
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:854`,
`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:369`). There is no way to test an endpoint from the
form. The website's pages on hosts, Claude, Codex and sandboxes say only "a base URL".

Fix: one line of help per agent, for example "Claude Code adds /v1/messages to this address" and "Codex adds /responses;
most gateways need /v1 at the end and must offer the Responses API", and a Codex example that ends in `/v1`. A Test
action would be better still.

Confidence: confirmed from source for the paths and the texts; that a gateway serves the Responses API only under `/v1`
is the common layout and depends on the gateway. Suggested bucket: `other`: a confusing setup failure with no loss.
Possible cover: R-4GJDX and R-WTKZZ describe the field only.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
