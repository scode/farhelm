# Declining an automatic update's sign-in does not stick

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host asks for a one-time code for each connection. The user signs in for their sessions, and Farhelm then asks a
second time because it wants to update that host. They cancel. After the laptop sleeps, or the next time they open
Farhelm, the update question is back. The website says that after a cancelled or expired prompt Farhelm 'stops retrying
on its own so it does not keep interrupting you, including after you restart Farhelm'. There is no setting for a single
host.

## Details

The automatic update remembers an attempt only for the current connection and only in memory
(`AttemptState::Attempted(incarnation)`, `crates/farhelm-helm/src/provisioning/automatic.rs`, about 100). A new
connection or a restart forgets it. The preference is one switch for all remote hosts. The website's promise is in
`website/src/content/docs/docs/using/manage-hosts.mdx`, 'Sign in to a host', and does not limit itself to the connection
for sessions.

Verify: read the attempt state and the page. Fix: remember a cancelled update sign-in per host and version and leave
only the Update badge, or correct the page and offer a way to leave one host out.

Suggested bucket: `other`, because the question takes no focus and can be cancelled, though it keeps coming back for
people whose hosts need codes.

Confidence: Confirmed from source.

Possible cover: R-6F85B and R-ZXJSR say that a reconnect or a restart gives a fresh attempt. They give no reason, and
the website promises otherwise.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
