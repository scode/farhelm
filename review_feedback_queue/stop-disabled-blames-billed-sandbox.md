# While the host list cannot be read, Stop is disabled with a remark about a billed sandbox

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone who uses only their own computer and SSH hosts wants to stop an agent. Farhelm has just failed to refresh its
list of hosts, so Stop is greyed out. The help says: "Farhelm can't tell whether this session runs in a billed sandbox.
Check Hosts before stopping the session."

They have no sandbox and wonder whether they are being billed for one. Nothing says that the host list could not be
read, and checking Hosts does not enable Stop. They are not told that Stop returns once the list loads.

## Details

Bucket: `other`. It needs a host list that is still loading or fails to refresh, which is uncommon.

`STOP_UNRESOLVED` (`crates/gui/farhelm-gui/src/environment_ui.rs:453`) and `BULK_STOP_UNRESOLVED`
(`environment_ui.rs:470`) are used by `stop_disposition` (`crates/gui/farhelm-gui/src/session_list/environment.rs:125`)
for every unresolved case: the list has not arrived, its refresh failed, the host is missing from it, or a sandbox's
details are incomplete. After a failed refresh the last known entry may plainly say that the session runs on this
computer.

Rule: R-M9ES0 (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) requires withholding Stop in these cases, with an
explanation. It does not specify the wording. Whether Stop should be withheld at all from a host last known to be an
ordinary one is a separate question.

Fix: say what happened and what helps, for example "Farhelm couldn't load its list of hosts, so Stop is unavailable. It
returns when the list loads." Mention billing only when the last known host is a sandbox. Change the text for marked
sessions with it.

Verify: the test `plain_stop_waits_for_the_host_registry` covers the state; read the help it finds.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
