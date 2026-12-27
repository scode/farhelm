# A checkout refusal in a new sandbox directs users to settings for a host the helm has removed

Reviewed commit: 2ed2a85ff1dadd3bed857e27539717181e5ea232

## TLDR

After a new sandbox fails to launch because the default checkout folder is reserved, the first suggested fix is to edit
a host that no longer exists. Only the global setting can fix the next attempt.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/l19` at `crates/farhelm-supervisor/src/service/core.rs:10525`.

In crates/farhelm-helm/src/sessions.rs:204-222,1814-1846 the fresh host inherits the configured default and previews
after provisioning. A default under a reserved folder is accepted in Settings (CONTRACT/checkouts.md:450-452 R-B9MTB).
crates/farhelm-supervisor/src/service/core.rs:10449-10450,10518-10528 names this host's settings first.
sessions.rs:309,330-349 propagates InvalidRequest. provisioning/tensorlake_add.rs:1340-1347,1379-1404 removes the new
host, then publishes the same diagnostic with Not launched. Even if cleanup fails the next attempt uses a new host
(CONTRACT/environments-sandbox-sessions.md:334-335,448-456). Give the host-specific option only on persistent launches
or qualify it as such. Verify via the successful cleanup branch. Verified both ends of the user-visible route:
crates/farhelm-helm/src/checkout_config.rs:1689-1720 admits a short absolute reserved path.
crates/gui/farhelm-gui/src/launcher/launch.rs:1032-1052,1142-1169 preserves the run message as complete and
view.rs:3173-3186 presents it. No replacement wording removes the inapplicable remedy.

Suggested bucket: other, misleading recovery advice with a working second option.

Confidence: confirmed by source.

Possible cover: R-CNYS2 describes settings for existing hosts.

Proposed drop: none
