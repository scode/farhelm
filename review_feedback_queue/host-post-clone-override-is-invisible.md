# Nothing shows which hosts have their own post-clone command or how to change one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Months ago a user gave their build machine its own post-clone command from the command line. Now they change the command
for all hosts in Settings and read "Post-clone command saved". New checkouts on the build machine go on running the old
one. Settings says that hosts with their own command keep it, but not that any exist, which ones, or what command
changes them. That host's own settings do not mention it either.

## Details

The note is `COMMAND_NOTE` (`crates/gui/farhelm-gui/src/settings/checkout_field.rs:60-62`). The command it means is
`farhelm helm checkout-config set-post-clone --host <number>` (`crates/farhelm/src/main.rs:1334-1397`), which the
website and the app never name; `website/src/content/docs/docs/using/settings.md:182` says only "from the CLI".

`farhelm helm checkout-config show` without a host prints the global values only
(`crates/farhelm-helm/src/checkout_config.rs:1828-1852`), and a global change is confirmed without mentioning hosts that
keep their own (`:1814-1822`). The user must ask for each host by number, and those numbers are hard to find
(`checkout-config-host-number-not-shown.md`).

A fix lists the hosts with their own values, by name, in the global `show` and in the confirmation of a global change,
says in host settings that a host has its own command, and names the command in the docs.

Confidence: confirmed from source.

Suggested bucket: `other`. Commands for one host are rare.

Possible cover: `R-CNYS2` and `R-8AK1X` keep these commands on the command line and out of the app, without a reason.
Neither says that the user need not learn that one exists.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
