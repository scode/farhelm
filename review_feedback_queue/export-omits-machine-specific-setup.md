# Export & import never says which machine-specific setup the user must move themselves

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves to a new laptop, exports everything and imports it there. The result says the hosts and custom agents
arrived. The hosts do not connect, because the SSH keys and the aliases in `~/.ssh/config` are still on the old machine,
and Take over, which the page told the user to expect, cannot appear until they do. A custom agent's program may be
missing too, and a checkout folder such as `/Users/oldname/work` arrives unchanged although the account name is
different. The page lists what the file leaves out but mentions none of this. A user who has already wiped the old
machine cannot get the keys back.

## Details

`EXPORT_HELP` (`crates/gui/farhelm-gui/src/settings/transfer.rs:98-101`) says the file leaves out 'this machine's
identity, running sessions, and per-app settings such as automatic updates and window layout'. An SSH host is exported
as its destination, Farhelm paths, appearance and permissions, with no key or SSH configuration. A custom agent is
exported as its registered text only. The import question (`ImportSummary::render`, line 932) and `imported_line` (line
775) say nothing about any of these. The website's Export & import section does not either.

The checkout folder is checked for shape only (`check_checkout_values`,
`crates/farhelm-helm/src/store/config_bundle.rs:2750`), so any absolute path is accepted. The New dialog then shows the
folder path as if it were ready, and the launch fails with 'could not create the checkout folder on this host: ...'
(`crates/farhelm-supervisor/src/service/core.rs:10517`), which names neither the folder nor the setting. The general
trouble with an absolute default checkout folder on other machines is a separate matter; this file is about the import
not mentioning it. A folder written with `~` is not affected.

Verify by reading the strings. A fix is a sentence on the export card, for example: 'Copy your SSH keys, ~/.ssh/config
and any programs your custom agents run yourself. Folder paths are kept as they are.' The import could also say when the
default checkout folder cannot be used on this machine.

Confidence: confirmed that the app says none of this and that the file does not carry the keys, SSH configuration or
programs. The unverified premise is that an ordinary account cannot create the old home path on the new machine, which
rests on normal macOS permissions. Suggested bucket: `other`, a missing warning at the moment it is useful. Possible
cover: `R-9TEP1` makes the way SSH reaches a host the user's own business but does not accept leaving that unsaid here;
`R-CC2S1` and `R-YQD2C` say that checkout settings travel and do not mention paths.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
