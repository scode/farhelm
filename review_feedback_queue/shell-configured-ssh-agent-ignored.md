# A key agent chosen in shell startup files is not used, so a host that works in Terminal refuses Farhelm

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps SSH keys in 1Password, gpg-agent or a similar agent and selects it in .zshrc. They follow the website's
advice and confirm that ssh to the server works in Terminal. Then they open Farhelm from the Dock and add the server. It
answers "Permission denied (publickey)", or SSH asks for a password the user does not have. Another test in Terminal
works again. If Farhelm is once started from Terminal, it works there too, and fails at the next start from the Dock.
Nothing on the screen or on the website mentions the key agent.

## Details

Suggested bucket: `high`. Remote hosts are a main use, this is a common way to choose a key agent, it blocks every host
that needs those keys, and the documented check misleads.

At start the app runs the user's login shell and takes only the program search path from it
(`crates/farhelm-desktop/src/lib.rs:202-215`, `crates/farhelm-desktop/src/login_path.rs:23`). The helm's ssh runs with
the app's own environment and changes only the search path and the askpass variables
(`crates/farhelm-helm/src/ssh_sign_in.rs:238-259`). `SSH_AUTH_SOCK` is not read from the shell anywhere.
`website/src/content/docs/docs/get-started/add-a-remote-host.mdx:25` tells the user to test with ssh in a terminal
"using whatever ... keys, or agent setup you normally use". A user who sets `IdentityAgent` in the SSH config is not
affected, because ssh reads that itself.

Fix: read `SSH_AUTH_SOCK` in the same shell lookup and give it to the helm's ssh. At the least, name `IdentityAgent` on
the website and where a public-key login was refused.

Confidence: likely. That only the search path is taken over is confirmed from source. The unverified premise is that an
app opened from the Dock lacks variables set only in shell files, which is ordinary macOS behavior and was not observed
here.

Possible cover: R-FG4ZV (`crates/farhelm-desktop/INTERNALS.md`) says "No other variable from the login shell is
applied", without a reason, so a fix changes that rule. R-R70J7 and R-6DKB4 promise that the user's existing SSH access,
its agent included, is used.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
