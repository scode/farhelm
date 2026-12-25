# Taking over a host deletes the credentials the other Farhelm had put there, and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves to a new Mac, or lost their Farhelm data, and follows the website: add each host again and confirm Take
over. The hosts turn green and the sessions come back. On the old installation the host had been given a GitHub token
and an API endpoint. The new entry has none chosen, so Farhelm removes both from the host during the first connection.
Running sessions keep working, which hides it. The next session or Restart can no longer push to GitHub, and the agent
falls back to another login or asks for one. The host reads "Connected" with no warning.

## Details

Suggested bucket: `highest`. Credentials the user chose are deleted on a documented route. I cannot tell whether triage
counts them as lost: the old Farhelm normally holds its own copy, but this route is meant for users whose old Mac or
data is gone, and then the host may have held the last copy. If a new token from the vendor is considered good enough,
`high` is right, because later sessions lose access without a word.

After a take-over the helm forgets or resets what was delivered (`settle_take_over`,
`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1017-1080`), and the connection's delivery pass then writes
this Farhelm's choices; with none chosen it removes the files. Tests in
`crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs`, about 3620 and 3680, pin that a first connection
with nothing chosen removes both files and records no warning. On the user's own computer both files are removed
directly, with failures only logged.

The question in Add host says only that the other Farhelm will lose access
(`crates/gui/farhelm-gui/src/hosts/add.rs:602-662`). The menu's Take over asks nothing and its help mentions no
credentials (`crates/gui/farhelm-gui/src/hosts/menu.rs:403-431`), while the help of Adopt does name them.
`website/src/content/docs/docs/using/manage-hosts.mdx:129` says only that running sessions reappear.

Fix: say in the question, the menu's help and the website that credentials the other Farhelm delivered will be removed
and are chosen again in Host settings, and say afterwards when files were in fact removed. Keeping the files until the
user has chosen something is an alternative that needs a decision. On current main a later change finishes this cleanup
even after a restart of Farhelm; it keeps both the removal and the silence.

Confidence: confirmed from source and tests for the removal, the missing warning and the texts. What each agent then
reports was not checked.

Possible cover: R-VFXDK, R-T95MM and R-QXX9C specify the removal. None accepts that the user is not told. The plan
`removed-credentials-stay-removed` says that "Take over's own text and what an ownership refusal waits for do not
change."

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
