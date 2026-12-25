# An error tells the user to use --state-dir, an option the desktop app ignores

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user whose home folder or state folder contains a percent sign, a double quote or a backslash adds a Tailscale host or
a sandbox. The connection fails. The message names the character correctly and says to "move Farhelm's state directory
(--state-dir) to a path without it". They start the desktop app with that option. Nothing changes and nothing says that
the option was ignored.

## Details

Suggested bucket: `other`. Such paths are rare, but the advice given cannot be followed.

The texts are at `crates/farhelm-helm/src/ssh.rs:417-428` and 487-502. The desktop program accepts only `--licenses` and
ignores everything else (`crates/farhelm-desktop/src/main.rs:12-20`). The app takes its folder from an environment
variable or from the default, which follows `XDG_STATE_HOME` (`crates/farhelm-desktop/src/bundle.rs`, about 6-11). A
helm runs only inside the app, so no reader of this message has the option.

Fix: name a setting that the app honors, such as `XDG_STATE_HOME`, and say that the app must be started with it.

Confidence: likely. The ignored option is confirmed from source. The unverified step is that the message reaches the
screen unchanged through the Tailscale and sandbox code.

Possible cover: R-M3X3G asks the user to move the state directory. It does not say how, and the option named here does
not exist in the app. R-EF0DR asks for a clear refusal of unsupported setups, which this is apart from the advice.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
