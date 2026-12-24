# A credential delivery whose reply is lost can leave a withdrawn token on a sandbox or container

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If delivering a newly chosen API endpoint token or GitHub token to a sandbox or container host loses its reply
(connection drop or timeout) after the file was written, and the user then goes back to None, Farhelm believes the host
holds nothing and never removes the token. New agents there keep using it.

## Details

Bucket: `highest`. A credential the user withdrew or replaced can stay in use unseen. The stale stamp after a lost reply
is confirmed from source; only its frequency is unknown, and rarity does not lower the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-credentials-1/f2`, `helm-credentials-2/f3`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-0FYHC (crates/farhelm-helm/src/credentials/INTERNALS.md) says 'Environment hosts keep
their earlier stamp until success' because two provisioning steps read it, and 'Whether an abandoned provisioning
command can still complete on the host is not handled.' It names the gap and explains why the stamp is kept, but does
not say that a withdrawn credential staying on the host is accepted. The same rule describes that exact harm as the
reason for the fix on ordinary SSH hosts.

Location: `crates/farhelm-helm/src/provisioning/credential_delivery.rs:194`.

`forgets_before_send` returns false for `DeliveryTransport::Provisioning` (`credential_delivery.rs:194-199`), so
`forget_before_send` (2122-2136) leaves the previous stamp in place while `sync_file` runs. The remote half of
`install_source` (`backend.rs`, the Remote arm) ends in one shell command, 'chmod ... && mv -f -- `<temporary>`
`<dest>`', whose result comes back over the same transport. The rename therefore takes effect before the helm learns of
it: a connection lost after the mv is returned as an error (a missing status record fails the step, R-2TYD7), and
connect can drop the pass at its deadline while that command runs. The cleanup after a failed install removes only the
temporary, never the destination. The durable stamp then still reads Cleared (launch file) or Absent (GitHub). When the
recipe returns to None, `apply_agent_environment` (2288-2291) and `apply_github_token` (2166) compare equal and send
nothing; the clean pass clears the warning. Mirror case: stamp Endpoint A, a switch to B or None applied but not
acknowledged, then back to A: nothing is sent and the host keeps B or nothing.

The project already treats this as real: schema 109 (`store.rs:6053-6064`) repaired past records of it for Claude
logins, and R-FZTH7 says 'Even a Cleared stamp can predate a delivery the helm never recorded'. The code still produces
new ones, for endpoint tokens and GitHub tokens alike. On ordinary SSH hosts the same hazard was closed by making the
stamp unknown before sending (R-0FYHC).

Verify: source reading of those sites. Fix: make the slot unknown before sending on provisioning transports too, and
give the two readers of old stamps (gh helper setup, Setup's skip on a known Codex stamp) their own durable marker. The
same change would also fix the deterministic case where a host has no gh and keeps a withdrawn GitHub token.

Confidence: confirmed by source that a lost reply after the rename leaves the stale stamp; not executed, and how often
it happens is unknown.

A removal is one `rm -f` (`crates/farhelm-helm/src/provisioning/backend.rs:1407-1428`), so it too takes effect before
its result comes back. The harm does not depend on a remote command outliving the killed client: a connection lost after
the remote rename and before its reply is enough.

Possible cover: R-0FYHC (`crates/farhelm-helm/src/credentials/INTERNALS.md`) says 'Environment hosts keep their earlier
stamp until success' because two provisioning steps read it, and 'Whether an abandoned provisioning command can still
complete on the host is not handled.' It names the gap and explains why the stamp is kept, but does not say that a
withdrawn credential staying on the host is accepted. The same rule describes that exact harm as the reason for the fix
on ordinary SSH hosts.
