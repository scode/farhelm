# Farhelm keeps logging in to a server that refuses the user's key, with no pause

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A server is rebuilt, or the user's key is removed there, and the server accepts only keys. Farhelm shows the host as
unreachable and goes on logging in, about 80 times an hour. Many servers block an address after a few failed logins. The
user then repairs the account by another route, tries ssh, and finds that this fails too. While Farhelm runs, the block
can return after it ends. Nothing warns about this, and the only ways to stop the attempts are to remove the host or
quit Farhelm.

## Details

Suggested bucket: `other`. Being locked out is serious, but it needs a server with a banning tool that counts these
failures, which was not verified.

A refusal without a question ends as a failure before any question (`crates/farhelm-helm/src/ssh_sign_in.rs:775-791`),
which the manager treats like a machine that is off: attempts 1, 2, 4, 8, 15 and 30 seconds apart
(`crates/farhelm-helm/src/manager.rs:120-127`) and then every 45 seconds (145). SSH's "Permission denied" is kept in the
text and never used to decide. The host menu offers Retry and Remove and no pause.

Fix: when SSH reports that the login was refused, say "The host refused this login" and try far less often, for example
every 15 minutes, with an immediate attempt on Retry or a changed setting. Logins that wait for an approval elsewhere
are a separate item from the same review; one change to the retry policy could serve both.

Confidence: likely. The rate and the missing distinction are confirmed from source. The unverified premise is that a
banning tool counts these failures; that depends on the server.

Possible cover: R-K0SBY says that a failure before any question still retries automatically, and R-HJNNB gives the
reason that a host that comes back should reappear by itself. Neither mentions refused logins.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
