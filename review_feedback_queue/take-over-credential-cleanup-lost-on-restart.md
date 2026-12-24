# Quitting Farhelm right after a Take over can leave the other Farhelm's credentials in use

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After you take a host over from another Farhelm app, this app must replace or remove the credentials the other app left
there. If this app exits (quit, crash, update) before that finishes, it forgets the job. The next start sees nothing to
do: agents on that host can keep using the other app's API key or GitHub token while settings here show this app's
choice, and any warning about the unfinished cleanup is gone.

## Details

Bucket: `highest`. Agents on the host can keep using another Farhelm's API key or GitHub token while this app shows its
own choice and no warning. The route is confirmed from source; the window is short but rarity does not lower the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-credentials-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-VFXDK (crates/farhelm-helm/src/credentials/CONTRACT.md) says 'The obligation lasts only
while this helm runs and the host stays added', and R-QXX9C (CONTRACT/environments-credentials.md) says 'While this helm
keeps running, it retries unfinished cleanup on subsequent connections.' Both state the limit; neither says the
consequence is accepted or why. R-VFXDK's own reason, that 'a stamp match would skip a file that needs rewriting',
describes the harm that remains.

Location: `crates/farhelm-helm/src/provisioning/credential_delivery.rs:1000`.

A successful take-over hello calls `CredentialDelivery::took_over` (`crates/farhelm-helm/src/manager.rs:6382-6386`),
which only sets the in-memory `Live.take_over_pending` (`credential_delivery.rs:1000-1001`). `settle_take_over`
(1016-1091) does the durable part: it forgets the stored stamps for a managed host, or removes both files on the local
host. If that fails or times out, the flag stays set only for this process. The supervisor, however, records the new
owner durably before it answers the hello (`admit_helm`, `record_helm_connection`,
`crates/farhelm-supervisor/src/service/agent_relay.rs:561-615`). So after a restart the helm is already the owner, the
approval (ActorStatus.takeover, `manager.rs:1041`, also memory only) is gone, no later hello carries a take-over, and
`took_over` is never called.

This also covers a take-over whose hello reply was lost: the supervisor committed it, and the helm relies on the
retained in-memory approval to repeat it on the next dial (comment at `manager.rs:6276-6280`). A restart, or an edit of
the host's connection settings (`manager.rs:2321` clears the approval), in between loses it.

The result for a managed host: stamps stored before the host was lost still match this helm's current choice, so the
connect pass sends nothing over the other helm's files. This needs a host this helm had delivered to before. For the
local host the two removals are never sent.

Verify: `take_over_pending` appears only in `credential_delivery.rs`, and no write reaches the database between the
hello and `settle_take_over`. Fix: before sending a take-over hello, durably forget the stamps of a managed host (cost:
one resend if the take-over fails), and persist the local host's removal obligation.

Confidence: confirmed from source, not executed.

Possible cover: R-VFXDK (`crates/farhelm-helm/src/credentials/CONTRACT.md`) says 'The obligation lasts only while this
helm runs and the host stays added', and R-QXX9C (`CONTRACT/environments-credentials.md`) says 'While this helm keeps
running, it retries unfinished cleanup on subsequent connections.' Both state the limit; neither says the consequence is
accepted or why. R-VFXDK's own reason, that 'a stamp match would skip a file that needs rewriting', describes the harm
that remains.
