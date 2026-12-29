# Restart with reports an invalid custom Agent ID as a missing registration instead of an invalid selection

Reviewed commit: 8d74d70de925a0afac69b061766c9c04cb0a33d9

## TLDR

A client that submits a malformed custom agent ID is told “the custom agent is no longer registered” even though no
registration could ever have that ID.

## Details

Review lifecycle-5/l10 at 8d74d70de925a0afac69b061766c9c04cb0a33d9 adds the marker and contract to the existing lookup
order.

crates/farhelm-helm/src/sessions/CONTRACT.md:99–101 R-Y7NHS requires 400 for invalid choices and a marked 404 for a
missing registration alone. In crates/farhelm-proto/src/launch.rs:1108–1115 the optional ID is a plain string. In
crates/farhelm-helm/src/sessions.rs:4035–4046,4070–4078,4294–4299 the Agent edit reaches resolve_registered_launch
unchanged. At :3183–3196 and custom_agents.rs:92–110 the lookup checks only row existence. At sessions.rs:3146–3151 the
Agent branch rejects omission but a present empty ID passes that check and takes the missing branch before compilation.
:4099–4106 attaches RestartRegistrationMissing. An empty ID fails crates/farhelm-proto/src/custom_agents.rs:74–84 and
cannot identify a registration. Validate the ID shape before classifying a miss, keeping previously reserved IDs valid
under R-7K330. Check the invalid-choice and absent-valid-ID cases separately alongside sessions_tests.rs:11481–11500.
Clarification after checking the exact error text and adjacent tests: the body reports absence, not recovery
instructions. The invalid-choice test at sessions_tests.rs:11591–11598 uses a built-in selection. The Command path
validates the ID shape at crates/farhelm-proto/src/session_launch.rs:209–215 before returning a missing-registration
error. No restart is dispatched.

Suggested bucket: other, misleading REST status and marker. The normal editor holds a saved ID and does not offer to
register malformed IDs. Confidence: confirmed by source and contract, no runtime observation.

Possible coverage: none
