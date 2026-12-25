# After a change of login shell, new sessions keep starting the old shell

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user switches a remote Linux host from bash to zsh with `chsh` and moves their PATH setup to `.zshrc`. A new SSH login
gives them zsh. New Farhelm sessions and terminal tabs on that host still start bash, without the new setup, and may not
find the agent. Quitting and reopening Farhelm does not change it, and nothing in the app says which shell is used.

## Details

Confidence: likely. The lookup order is confirmed from source. How long the old value stays comes from systemd's
documentation and was not observed. Macs were not checked. Suggested bucket: `other`: uncommon, but confusing when it
happens.

`resolve_shell` (`crates/farhelm-supervisor/src/launch.rs:615-650`) uses the `SHELL` variable of Farhelm's background
service and asks the account database only when that is unset or empty. R-HV366 notes that systemd before 255 does not
set `SHELL` for user services, so on those hosts the account database is asked at every launch and the change is picked
up. On newer ones, systemd's `systemd.exec` manual says that user services typically inherit `SHELL` from the user
manager. That manager keeps running while the user stays logged in or lingering is on, which Farhelm's hosts normally
use, so restarting only Farhelm's service need not help.

How to verify: on a host with systemd 255 or later and lingering on, change the login shell, restart the Farhelm
service, and print `$SHELL` in a new terminal tab.

Fix: ask the account database first and fall back to `SHELL`, or compare the two and use the account's current shell.
The lookup already exists and is bounded to five seconds (`launch.rs:677-708`). Some users set `SHELL` on purpose where
they cannot change their account, so the order needs a decision. Naming the shell in errors about a missing agent would
help as well.

Rules that might seem to cover it: R-HV366 specifies the fallback for an unset `SHELL` only. R-06JRG (a session behaves
as if the user had connected over SSH) and R-G7PC5 (the environment is evaluated at each launch) point the other way.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
