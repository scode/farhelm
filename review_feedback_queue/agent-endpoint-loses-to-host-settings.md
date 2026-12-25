# An endpoint chosen for Claude Code can silently lose to the host's own settings

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You once pointed Claude Code at a gateway on your server with `export` lines in `~/.bashrc`. Now you add the server to
Farhelm and choose a new API endpoint and token for Claude Code in its settings. Farhelm says "Credentials saved and
sent to this host". New and restarted sessions still use the old address, because your startup file runs afterwards and
replaces what Farhelm set. Nothing in Farhelm suggests looking there, so the new gateway or token looks broken.

If the startup file sets only the address, Claude sends your new token to the old gateway.

## Details

The supervisor puts `ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN` into the terminal's environment before the login
shell starts (`crates/farhelm-supervisor/src/service/core/host_launch.rs:553-565`), and the agent runs through that
shell with `-l -i -c` (`crates/farhelm-supervisor/src/launch.rs:1000-1016`). An export in a startup file therefore wins.
Nothing sets or compares the values again; `crates/farhelm-supervisor/src/launch.rs` names `ANTHROPIC_AUTH_TOKEN` only
to hide it in probe output. Terminal tabs work the same way. Codex's address travels in its per-session profile instead,
so the two agents behave differently.

A second source of the same conflict is Claude's own `~/.claude/settings.json`, whose `env` entries are documented to
apply to every session. That these beat the environment Farhelm supplies was not verified and is the open premise here.

The page's texts reassure instead of warning: "won't touch your existing agent or Git configs"
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:91`) and "Farhelm supplies the endpoint to new Claude Code
sessions" (`:149`). The website warns about mixing only for sandboxes.

How to verify: export `ANTHROPIC_BASE_URL` in the host's startup file, set another endpoint in Host settings, and read
the variable in a new terminal tab. Fix: apply Farhelm's values again after the login shell for agent launches, or say
in the help and docs that the agent's own configuration and the host's startup files win and must be cleared first.

Confidence: confirmed from source for startup files; likely for Claude's settings file. Suggested bucket: `highest`,
uncertain: a startup file that exports only the address replaces Farhelm's address and leaves Farhelm's new token in
place, so the token goes to a server the user did not choose for it. That is a disclosed credential, and the route is
confirmed from source. Triage may judge it differently, because that gateway is one the user once configured Claude to
use on that host. Without the token part this would be `high`: a setting reported as applied has no effect, for the
users most likely to choose it. Possible cover: R-8SJ0X says that credentials already in the host's configuration give
undefined results and that Farhelm does not reconcile the two; its summary line calls that a known gap. It gives no
reason and does not accept that the user is not told. R-AJ5AV states the same precedence for `GH_TOKEN` only.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
