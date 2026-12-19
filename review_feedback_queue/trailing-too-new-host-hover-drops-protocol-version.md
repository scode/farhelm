# Too-new connected host hover drops the protocol version required by R-15A3P

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When a remote host runs a newer Farhelm build on the same protocol version as the desktop app, hovering its "Too new"
status no longer shows the protocol version required by the product contract.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Too-new connected host hover drops the protocol version required by R-15A3P and weakens its enforcing test

Reviewer record `copy-hosts-approvals-and-goldens/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:233`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (diagnostic detail / spec compliance; no security, data-loss, or major UX degradation).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

`CONTRACT/hosts-ui.md` R-15A3P specifies: "A host whose supervisor is newer than the helm, by a newer build on the same
protocol or a higher protocol version, says `Too new` instead, is not offered Update, and its hover names the host's
version, the helm's, and their protocol versions."

In `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:233-244`, commit `6add9ae0fa3031f713300ec3e064f2615a818e5d`
removed `farhelm_proto::PROTOCOL_VERSION` from the `HostStateView::Connected { newer_version: true, build_version, .. }`
branch of `hover()` (changing `", which is newer than this helm's {} (both speak protocol {}); update the helm"` to
`", which is newer than your helm ({}). Update Farhelm on this machine."`), whereas the adjacent
`HostStateView::VersionSkew` branch at lines 245-261 still names both `peer_protocol` and `our_protocol`. The same
commit also removed the `&format!("(both speak protocol {})", farhelm_proto::PROTOCOL_VERSION)` assertion from
`a_newer_host_reads_too_new_with_both_versions_on_hover`
(`crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs:179-189`), which is the `enforced_by` test for R-15A3P.

How to verify: Inspect `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:233-261` and
`crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs:179-189` against `CONTRACT/hosts-ui.md` R-15A3P. Conclusion is
supported directly by source and contract analysis.

Fix: Either restore the protocol version in `phase.rs:238-242` (e.g., naming `farhelm_proto::PROTOCOL_VERSION`) and
re-assert it in `a_newer_host_reads_too_new_with_both_versions_on_hover`, or if protocol versions are intentionally
omitted for same-protocol connected hosts, update R-15A3P in `CONTRACT/hosts-ui.md`.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-hosts-approvals-and-goldens/f2` (finding), group `copy-hosts-approvals-and-goldens`, findings log line 2
