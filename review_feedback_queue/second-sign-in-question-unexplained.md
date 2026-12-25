# A host can ask for the same password twice, and the app never says why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a host that needs a password or a one-time code and answers during setup. Shortly after, a second box
appears with the same prompt. The only difference is a small grey label, "For sessions" instead of "For setup and
updates". The likely reading is that the first answer was wrong. With a time-based code the user may have to wait for
the next code, because a server can refuse the same one twice.

## Details

Suggested bucket: `other`. The second answer works. The harm is confusion and an extra round for codes.

Farhelm keeps two shared SSH connections per host and signs in on each
(`crates/farhelm-helm/src/ssh_sign_in.rs:730-733`). The box labels them with the bare words at
`crates/gui/farhelm-gui/src/sign_in.rs:574-577`. The explanation exists only on the website
(`website/src/content/docs/docs/using/manage-hosts.mdx:121`).

Fix: when the other connection to this host has just signed in, say so in the second box: "Farhelm uses a second
connection to this host for sessions. The first sign-in worked." Using one sign-in for both would remove the question,
but that is a larger decision.

Confidence: confirmed from source for the two connections and their labels. The unverified premise is how often both ask
within a short time; a server's refusal of a reused code depends on that server.

Possible cover: R-17698 specifies the setup connection's own sign-in and does not discuss the missing explanation.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
