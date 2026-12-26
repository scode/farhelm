# Hosts and the attention list say only 'Waiting for sign-in' for a connected host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When Farhelm wants to update a connected host and needs a sign-in for that, the host's row in Hosts and the attention
list say 'Waiting for sign-in' in place of the host's state. That reads as if the connection were lost, although the
sessions there go on working, and nothing but the question's own text says that the sign-in is for an update.

## Details

Bucket: `other`. Misleading wording while a sign-in question is open; an automatic question can stay open as long as the
user leaves it.

This note is what is left of an earlier finding about the same words on the host rail, where plan
`session-pane-cards-offer-help` put the connection state beside them ("Connected; waiting for sign-in"). It was added
after that finding had been triaged, so no decision covers it.

The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` adds two more places and the
missing reason.

The same precedence decides the attention list (`crates/gui/farhelm-gui/src/session_list/attention.rs:216-225`) and the
host's row in Hosts (`crates/gui/farhelm-gui/src/hosts.rs`, about 609 and 1436 to 1452). A user working in a session on
a password host hears a chime and reads 'Waiting for sign-in' in the session list and in Hosts, where the row said 'Old
version' before. The words suggest that the connection was lost, although the sessions there go on working.

Nothing outside the question names the update. The question itself says only 'For setup and updates'
(`crates/gui/farhelm-gui/src/sign_in.rs:574-577`). R-9ZQ3Y specifies the words and their order for the attention list
and gives no reason for leaving the update out.

Fix: for a setup question on a connected host, keep the host's own state words and say 'Sign in to update', on the host
rail, in Hosts and in the attention list alike. Confidence: confirmed from source, not run.
