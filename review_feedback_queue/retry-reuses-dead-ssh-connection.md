# After a laptop wakes or changes network, Retry goes through the same dead SSH connection

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens their laptop on another Wi-Fi network. The remote host still reads "Connected", but its terminal does not
react. They choose Retry, whose help says "Reconnect to this host now". The row changes to "Connecting" and stays there
until the attempt fails after 20 seconds, while ssh to the same host in a terminal works at once. Pressing Retry again
gives the same result until SSH itself gives up on the old connection.

## Details

Suggested bucket: `other`. Waking on another network is common, but the wait ends by itself within about a minute and no
work is lost.

Farhelm runs its connection over a shared SSH connection. A new attempt first asks the local SSH process whether that
shared connection is alive and returns at once if it says yes (`crates/farhelm-helm/src/ssh_sign_in.rs:187-192` and
408-440). That check only asks the local process; a comment at `crates/farhelm-helm/src/ssh.rs:129-130` says that it can
still answer after a Wi-Fi change or sleep. The new attempt then uses the same dead connection. Nothing closes it on
Retry or after a timed-out attempt for an ordinary SSH host. It ends when SSH's keepalive gives up, 15 seconds three
times (`crates/farhelm-helm/src/ssh.rs:129-132`).

Fix: after a user's Retry, or after an attempt over an existing shared connection timed out, stop using that connection
and open a new one. Two cautions apply: Farhelm also reuses connections the user opened by hand, and a
password-protected host would then ask again.

Confidence: confirmed from source that Retry reuses a shared connection whose local process still answers. The wait
after a real sleep was not measured.

Possible cover: R-G3NY6 specifies the keepalive and R-S63TE the reuse. Neither accepts a Retry that cannot help. R-68S0P
accepts late notice of a supervisor that stops answering, which is another case.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
