# With a long Mac account name, every failed connection opens with a message about socket bytes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a corporate account name such as firstname.lastname adds a host that needs a password. Farhelm shows no
question. The details say that "The SSH socket needs 104 bytes in the helm's state directory and the limit is 103" and
that interactive questions cannot be shown. The user checks their disk space. Nothing says that the length of the
account name is the cause or that setting up an SSH key for that host would work. Later, a host that does work with a
key is simply switched off, and the same sentence leads its error, so the user blames the socket.

## Details

Suggested bucket: `other`. It is limited to long account names, and login with a key still works there.

`sign_in_unavailable` (`crates/farhelm-helm/src/ssh.rs:636-648`) builds the text. The manager puts it in front of the
error whenever an attempt failed while still connecting to the host (`crates/farhelm-helm/src/manager.rs:5730-5739`),
without checking that SSH was refused for lack of an answer. A timeout or an unknown name gets it too.
`crates/farhelm-helm/src/transport.rs:313-324` limits it to ordinary SSH hosts.

Fix: add it only when SSH's failure was a refused login or an unconfirmed host key, put it after SSH's own error, and
say it in the user's terms: the account name is too long for Farhelm to show SSH questions, so set up key login for this
host.

Confidence: confirmed from source. The arithmetic for an 18-character name was read from the code and its test.

Possible cover: R-VE1SC, R-6HYTC and R-Q7XMP accept the limit and require an error that names the cause. R-Q7XMP also
says that a failure before reaching the host names the state-directory constraint, so changing when it appears touches
that rule. None accepts the missing remedy or the message leading errors that have another cause.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
