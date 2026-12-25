# Nothing on a new machine tells the user that their old setup can be imported

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Export and import exist so that a move to a new computer does not mean setting everything up again. On the new computer
nothing mentions them. The Welcome screen offers a session, a remote host, the guide and feedback. The documentation
passage about recovering remote hosts on a new Mac says to add each host again. A user who finds Import later learns
that it replaces everything they have entered meanwhile, and that a sandbox or built recipe made in the meantime has to
be deleted first.

## Details

Welcome's actions, the same in the empty main pane and in the dialog, are in
`crates/gui/farhelm-gui/src/welcome/content.rs:84-126`: Start a session, Add a remote host, Get started guide and Send
feedback. The import is reachable only through Settings, Export & import.

In the documentation, `website/src/content/docs/docs/using/manage-hosts.mdx:129` says 'This is also how you recover your
remote hosts on a new Mac or after losing your local Farhelm data: add each host again and confirm Take over'. The
install page does not mention import either. Only `using/settings.md` describes it.

Coming to it late costs more than coming to it first: a confirmed import replaces every host, template and recipe on the
machine, and a sandbox, container or built recipe blocks it (`destination_blockers`,
`crates/farhelm-helm/src/store/config_bundle.rs:3163`).

A fix adds a quiet 'Import from another machine' link on Welcome that opens Settings at Export & import, and a sentence
at the documentation passage above and on the install page. Docs pages change under the docs rules in
`website/AGENTS.md`, not in the code change.

Confidence: confirmed from source. Suggested bucket: `other`; nothing breaks, but the feature is missed at the moment it
was made for. Possible cover: `R-H0KM3`, `R-RGF7Y` and `R-Y8HCE` describe Welcome's actions without this. `R-5YFKT`
gives the purpose: 'moving to a new laptop otherwise means redoing every host, template, recipe and agent by hand'.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
