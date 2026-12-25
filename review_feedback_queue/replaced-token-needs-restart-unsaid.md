# Nothing says that running sessions keep the old GitHub token until restarted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Your GitHub token expires and an agent's `git push` is refused. You replace the token in Settings, Credentials, or pick
another one in the host's settings, and the app confirms it. You tell the agent to try again and it fails in exactly the
same way, because a running program keeps the token it started with. No screen says so, so the new token looks bad too.
Restarting the session, or opening a new terminal tab, would have fixed it.

The same silence applies when you set a host's token to None: agents that are already running still have it.

## Details

The supervisor reads the token file each time it starts a process and puts it in that process's environment:
`crates/farhelm-supervisor/src/service/core/host_launch.rs:557`, `service/core/host_tabs.rs:661`,
`crates/farhelm-common/src/github_token.rs:74`. R-GGTZ5 and R-JEW0T specify that running processes keep their
environment.

Texts that leave it out: the GitHub help in Host settings
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:97-99`, "Sessions and terminals on this host get this token
as GH_TOKEN"), followed by "Credentials saved and sent to this host" (`:952`); the recipe editor's GitHub help
(`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:430`); and Settings, Credentials, where a value is
replaced: `INTRO` (`crates/gui/farhelm-gui/src/settings/credentials.rs:261`, "you can replace a token here without
editing any recipe or host") and the editor, which closes without a word on success
(`crates/gui/farhelm-gui/src/settings/credentials.rs:454-467`). Endpoint tokens replaced there have the same gap. The
Claude Code and Codex help in the same two forms does say "Restart a running session to pick up a change"
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:149`, `:165`;
`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:95`, `:107`), which makes the silence on GitHub look
deliberate. The website says it for SSH hosts and for sandboxes.

Fix: end the GitHub help in Host settings with the restart sentence and mention new terminal tabs. Say the same in the
credential editor, or after a replacement of a credential that something uses. In the recipe editor the sentence must
also allow for connected sandboxes and containers taking a changed choice only when they reconnect.

Confidence: confirmed from source. Suggested bucket: `high`, a moderate and common problem: tokens expire routinely, and
the feedback sends the user to replace a good token. A wrong belief that None revoked the token from running agents has
a security side; it does not move this to `highest`, because R-GGTZ5 specifies the behavior and R-76Y51 already sends
users to the vendor for a leaked token. Possible cover: R-GGTZ5, R-JEW0T and R-MQEMM specify the behavior; none accepts
leaving the user untold.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
