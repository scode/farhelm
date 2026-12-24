# Importing before taking over this machine keeps its old remote entry's permissions and blocks its own entry

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You move Farhelm to a machine that your old Farhelm managed as a remote host, and import your configuration before
pressing Take over there. The import does not recognize the imported remote entry as this same machine, so the entry
keeps its permissions, credential choices and tunnels. The machine's own entry then says that it is a duplicate and
offers no Take over until you remove the imported one.

## Details

Bucket: `high`. This machine's own host is unusable after an ordinary migration, and permissions and credential choices
that the spec says to clear are kept. Not highest: the user gave that trust to this same installation, nothing is lost,
and removing the imported entry recovers. A stricter reading of the kept permissions would make it highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Both rules promise that the imported entry loses its trust. R-YQD2C mentions a local host
without an identity only for templates, and the comment on `collides_with` describes that case without accepting it.
(crates/farhelm-helm/src/store/CONTRACT.md R-YQD2C; CONTRACT/durability-and-upgrades.md R-CC2S1)

Location: `crates/farhelm-helm/src/store/config_bundle.rs:1512`.

`collides_with` (`config_bundle.rs:1512-1520`) and `apply_contents` (3315, 3348) compare with the local row's stored
`host_identity`. When the local supervisor is owned by another helm, the hello is refused and the actor returns
`AttemptOutcome::OwnedElsewhere` with the identity only in memory (`crates/farhelm-helm/src/manager.rs:6283-6318`).
`record_first_contact`, the call that stores it, runs only after an accepted hello (`manager.rs:6481-6484`). So the
stored value is still NULL, nothing collides, and the SSH row is inserted with its identity, five grants, credentials
and tunnels. `config_routes.rs` 306-470 has no check for this. On the local row's next attempt `host_identity_claimant`
finds the imported row and returns Duplicate, both after a refusal (`manager.rs:6296-6311`) and with an approved
takeover (`manager.rs:6211-6230`). The imported row can then be taken over and used with the old grants. This
contradicts R-YQD2C and R-CC2S1 (`CONTRACT/durability-and-upgrades.md`: an imported SSH host whose identity matches this
machine's arrives without its identity, permission grants, saved credential choices or outbound tunnels). The comment at
1509-1511 describes the no-identity case but gives no acceptance. R-T95MM and R-QXX9C describe taking over this
machine's local host after another Farhelm managed it, so the state is a supported one. The tests for the collision
(5031, 5059) use a destination whose identity is already stored.

How to verify: follow the NULL identity through the lines above, or add a route test with a local supervisor owned by
another helm.

Fix: have the import use the identity the local actor currently reports, and refuse with a clear message when this
machine's identity is unknown or its ownership is unsettled.

Confidence: confirmed from source; not executed.

Possible cover: R-YQD2C names the unidentified local host for templates only.
