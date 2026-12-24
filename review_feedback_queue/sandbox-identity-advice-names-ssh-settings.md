# Sandboxes and containers with an identity problem are told to change an SSH destination

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a sandbox or container host reports a changed, missing or already-used identity, its row advises changing the SSH
destination in Host settings. Those hosts have no such setting. The mismatch advice and the Adopt item also say adopting
clears saved credentials and outbound tunnels, which the spec limits to ordinary SSH hosts.

## Details

Bucket: `other`. Wrong advice only; nothing is lost or misdirected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:691`.

remedy() (`phase.rs:669-731`) words IdentityMismatch, IdentityUnverified and Duplicate from the state alone, with no
host kind. The Adopt item's help (`menu.rs:394-398`) is also the same for every kind. `HostKind::edits_destination`,
`offers_credentials` and `offers_tunnels` (`offers.rs:188-226`) are true only for Ssh. R-NQMYN limits the credential and
tunnel reset to an ordinary SSH host; permissions are reset for every kind. `host_evidence` in the same file already
takes provider wording for other phases, so the pattern for a fix exists.

Reachability, sandboxes and containers: `manager.rs` attempt() (about 5898-5990) runs the provider status gate and then
the same dial() as an SSH host; `record_first_contact` (`crates/farhelm-helm/src/store.rs:10024`) has no host-kind
exception, so a different reported identity gives `FirstContactOutcome::Mismatch`; adopt() (`manager.rs:3565`) has no
kind check. The supervisor mints its identity in its own database, and `ensure_host_identity`'s docs
(`crates/farhelm-supervisor/src/store.rs`, about 6706) say a wiped state directory yields a fresh one. Route: the user
deletes Farhelm's data directory inside the sandbox or container and its supervisor starts again.

Local host: `store.rs:1250-1255` has the local row adopt identity on the same terms, and it has no editable destination
and no Remove, so the advice is wrong there too. But helm.db and supervisor.db share the default state directory
(farhelm-helm `lib.rs:1557`, farhelm `main.rs:1412`), so wiping it resets both. Only losing supervisor.db alone, or
separate state directories, would reach it; no ordinary route was found.

Confidence: confirmed from source for sandboxes and containers, not observed running; for the local host the route is
not established.
