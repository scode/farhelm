# A host that is switched off is reported as "SSH sign-in failed"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's remote machine is off, or their VPN is down. The session card and the details in Hosts say that the connection
attempt did not complete within 20 seconds and that "SSH sign-in failed while connecting or logging in to the host". The
user was never asked for anything. They read that sign-in failed and start checking keys and passwords. When the machine
simply does not answer, SSH prints nothing before it is stopped, so no other text corrects the impression. A misspelled
name and a rejected key start with the same words.

## Details

Suggested bucket: `high`. This is the only explanation for the most common host problem, and it points at the wrong
cause.

An ordinary SSH host first goes through a sign-in step that opens the shared connection
(`crates/farhelm-helm/src/transport.rs:281-311`), so this is the usual place to fail. When the step ends before any
question, `deadlined_attempt` writes the fixed sentence for a timeout and for a refusal alike
(`crates/farhelm-helm/src/manager.rs:5674-5681`), and `connection_timeout` (5760-5768) puts the 20-second text in front.
The result already says whether it timed out (`crates/farhelm-helm/src/ssh_sign_in.rs:794-805`). The helm passes no
`ConnectTimeout` to ssh for these connections, so SSH does not give up first and explain itself.

Fix: for a timeout before any question, say "The host did not answer within 20 seconds. Check that it is on and
reachable from this computer." For the other cases lead with a plain category taken from SSH's words: name not found,
connection refused, login refused. Keep the step name for the copied diagnostic. The quoting of the text is a separate
item from the same review.

Confidence: confirmed from source. A `ConnectTimeout` below 20 seconds in the user's own SSH configuration would add
SSH's text.

Possible cover: R-FNM4N says that starting SSH establishes neither login nor contact, and R-6Y9YG asks for the last
observed stage. Neither accepts calling this a failed sign-in.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
