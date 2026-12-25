# Setting the checkout folder to `~/work` from the command line saves this computer's home path for every host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The help says that `~/...` is accepted and kept as written, so that every host uses its own home. Typed the ordinary
way, the shell replaces `~` before Farhelm sees it. On a Mac the command answers "set checkout root: /Users/me/work",
which looks right. New checkouts then work on the Mac. On a Linux host Farhelm tries to create `/Users/me/work` and the
launch fails with "Permission denied", without naming the path or the setting it came from.

## Details

The help of `SetRoot` (`crates/farhelm/src/main.rs:1357-1361`) says "stored UNEXPANDED (only the target supervisor
expands it)" and never says to quote the value. `validate_root_path` accepts any absolute path, and the setting is
global when `--host` is left out (`crates/farhelm-helm/src/checkout_config.rs:1790-1794`). The error on the other host
is "could not create the checkout folder on this host: …" (`crates/farhelm-supervisor/src/service/core.rs:10512-10519`),
without the folder. The field in the app is not affected, since no shell is involved.

Fix: show a quoted example in the help (`set-root '~/work'`). When a global folder lies under this user's home
directory, print a note that other hosts will use exactly that path. Name the folder in the creation error.

Suggested bucket: `other`, because the command is rarely used and the setting is easily corrected once understood.

Confidence: confirmed from source and standard shell behavior.

Possible cover: R-B9MTB (`CONTRACT/checkouts.md`) says that `~` expands on the target host. It does not mention the
shell.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
