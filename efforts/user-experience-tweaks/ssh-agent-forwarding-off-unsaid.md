# Nothing says that Farhelm turns SSH agent forwarding off

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You keep no keys on your development server and set `ForwardAgent yes` for it, as many people do. In your own SSH window
`git push` works. In every Farhelm session on the same server it fails with "Permission denied (publickey)". Farhelm
turns agent forwarding off on purpose, so that an always-open connection does not hand your keys to the agents running
there. Neither the app nor the docs says so, and you suspect the server, GitHub or the agent.

## Details

`CONNECTION_OVERRIDES` sets `ForwardAgent=no` on every connection (`crates/farhelm-helm/src/ssh.rs:120-127`, with the
reason in the comment above). A remote supervisor runs as a user service and has no agent socket from a login either, so
sessions have none unless the host itself provides one. A search of the website's docs finds no mention of agent
forwarding. The page Add a remote host invites the opposite belief: it says to check that `ssh` works with the "keys, or
agent setup you normally use" (`website/src/content/docs/docs/get-started/add-a-remote-host.mdx:25`).

Fix: keep forwarding off and say so where a remote host is added and in the host's Credentials help, with what to do
instead: put a key on the host for Git over SSH, or choose a GitHub token there for Git over HTTPS. R-06JRG's list of
deliberate exceptions should name it too.

Confidence: confirmed from source and docs for the override and the silence; how many users depend on forwarding is a
judgment, and Git's message is general knowledge. Suggested bucket: `other`: simple ways round exist once the cause is
known. Possible cover: R-R70J7 (CONTRACT/security.md) specifies the override and why. It does not say that leaving users
untold is accepted. This finding does not ask for forwarding to be turned on.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
