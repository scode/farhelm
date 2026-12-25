# Farhelm tells users to restart a host's supervisor but never says how

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The website says that turning off Farhelm's agent hooks takes an environment variable on the supervisor and a restart of
the supervisor. The user sets it, quits Farhelm and opens it again, and nothing changes, because the supervisor keeps
running on purpose. For a remote host the menu has Retry, Update, Settings, Uninstall and Remove, and none says that it
restarts anything. The website gives no command and does not say where to set the variable.

## Details

The website's text is `website/src/content/docs/docs/how-it-works/agent-hook-injection.md`, 'Turning it off'. A search
of the docs for `systemctl` and `launchctl` found nothing. The host menu is in
`crates/gui/farhelm-gui/src/hosts/menu.rs`. The refusal to attach to an unreadable terminal gives the same advice
(`crates/farhelm-supervisor/src/service/handlers.rs`, about 1742). The local supervisor outlives the app (R-QG9WJ).

Verify: search the docs and the menu. Fix: a 'Restart supervisor' item in the host menu, which sessions survive
(R-5519D), or at least the commands per system on the website, with the place for the variable.

Suggested bucket: `other`, because few users need it, but they get no further.

Confidence: Confirmed from source that neither the docs nor the host menu offer a way. Other ways to turn the hooks off
in the app's settings were not searched for.

Possible cover: R-AXJCJ says that ordinary operation never requires SSH or a command line, which supports the finding.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
