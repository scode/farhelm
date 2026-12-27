# Hosts are marked 'Credentials not delivered' when the credentials did arrive

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm marks a sandbox or container as "Credentials not delivered" although every credential arrived and works. The
step that failed was an extra one: setting a preference so that Claude Code skips its first-run questions, or
registering the token with the `gh` tool. It can happen even when the recipe uses no credentials at all. You check
tokens that are fine, and the warning comes back at every connection.

## Details

Also at `a6f7af1805adb5df244ea479345f180b81e0170c`,
`crates/farhelm-helm/src/provisioning/credential_delivery.rs:227–235` reports that the new API credentials or GitHub
token are in place when it cannot confirm removal of old temporary copies. Check a successful replacement followed by a
cleanup failure. Host details, the attention list, the host indicator and Settings should report a credential warning
without claiming delivery failed. Distinguish Git helper setup waiting for cleanup from setup that ran and failed. Keep
actual delivery failures explicit.

First-run setting: `apply` keeps a failed seed as `claude_onboarding`
(`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1757-1786`), and `DeliveryReport::message` (`:446-453`)
publishes it as the host's credential warning even when nothing else is wrong. Example: a custom image where
`~/.claude.json` is a symbolic link, is larger than the limit, or has a syntax error.

`gh`: `apply_github_token` writes the token file and then fails the slot when `gh auth setup-git` fails (`:2191-2211`),
for example because `~/.gitconfig` is read-only. The token is in place and Git in Farhelm's sessions uses it without
`gh` (R-AJ5AV). A replacement of the token in Settings also reports that it "couldn't deliver" to that host.

The app puts "Credentials not delivered: " before every such warning
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:298`) and names the attention row the same
(`crates/gui/farhelm-gui/src/session_list/attention.rs:303`). Neither text says what the user loses: Claude asks its
first-run questions, or tools that read only Git's configuration files lack the login.

Fix: carry these steps under a label of their own, or let the helm supply the whole sentence, and say what does not work
because of it.

Confidence: confirmed from source and the tests' text. Suggested bucket: `other`: wrong information on a narrow set of
images. Possible cover: R-VH8QE requires a warning when seeding is prevented, R-GEKT5 leaves the slot unfinished after a
`gh` failure, R-B3HPR routes warnings to the attention list. None accepts calling this undelivered credentials.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
