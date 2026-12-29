# Moving a directory aside as instructed leaves an unnamed main terminal blocking every Delete until supervisor reload

Reviewed commit: 03786dece6f715fffaaa2c71efa7b7b0e25bff62

## TLDR

After startup with a folder in place of an unconfirmed launch record, following Delete’s advice to move the folder aside
and retry leaves the session stuck. Even restoring the file does not clear the refusal until reload.

## Details

Review launch-8/l3 at 03786dece6f715fffaaa2c71efa7b7b0e25bff62

Confirmed by source, updating the earlier lead. With no matching live host and no saved address,
crates/farhelm-supervisor/src/launch.rs:1423-1454 rejects the directory. Under crates/farhelm-supervisor/src/service/,
core/host_handover.rs:1693-1704,1719-1724,1772-1781 leaves an Unidentified main placeholder pointing to the hosts
directory itself. hosts/terminal.rs:734-739 (under supervisor src) rules out automatic readoption.
session_hosts.rs:522-526,562-566 advises moving the folder aside. Once moved, :657-661 finds no damaged path, so
:691-696 and :1064-1082 pass the directory name to HostName::parse at :968-980. It fails under every guard including
force. teardown.rs:921 can also remove the last damaged path before later cleanup fails. Compare the directory test
which plants the directory after startup with no placeholder. Re-resolve the unnamed main's record under the lifecycle
claim, preserving the need for consent if unaccounted for, or tell the user when a supervisor reload is required.
R-1N89H, R-M9NRD.

Suggested bucket: other, unusual damage requires extra manual recovery. Confidence: confirmed by source.

Possible coverage: R-1P2ZG describes lost runtime identity, here no runtime adopted a host.

Synthesis confirms a second path from forced cleanup of an unreadable file. session_hosts.rs:1813-1818 permits the
unnamed case while damage remains. teardown.rs:921 removes records before quarantine at :937 or the transaction at
:1084. A returned failure exits at :1200 before removing the session at :1203. After repairing that later failure, retry
still fails the socket check. R-QV14R in CONTRACT/sessions-delete.md requires “another Delete must be able to continue
cleanup.” R-HVSQB does not retry adoption for unreadable records. Fix both checks at session_hosts.rs:692 and :1818. The
directory fixture created after startup and the reload fixture at core/tests/host_terminals.rs:3455-3496 each miss this
transition.
