# Claude may read as signed out on a remote Mac where the user has already signed in

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user signs in to Claude at the screen of a Mac mini, as the docs say ("sign in on that host the way you normally do"),
adds that Mac to Farhelm as an SSH host and starts a Claude session. Claude may say that it is not logged in, although
it works in the Mac's own Terminal. Nothing in Farhelm or its docs explains the difference or says what to do.

## Details

Confidence: likely. Suggested bucket: `other`, since what is established is a missing explanation and one more login. It
would be `high` if a login made inside a Farhelm session does not last either, because Claude would then be unusable
with a subscription on remote Macs.

The service Farhelm installs on a remote Mac is limited to the Background session type and loaded for the user outside
the screen login (`crates/farhelm-helm/src/provisioning/macos.rs:95`, R-KXYW8 and R-GGEHB in
`crates/farhelm-helm/src/provisioning/CONTRACT.md`). Every session there is started from that service, and nothing in
`crates/farhelm-supervisor/src/service/core/host_launch.rs` changes the login context.

The vendor's side: Claude Code's authentication page (code.claude.com/docs/en/authentication) says that on macOS
credentials are stored in the Keychain, and that when the Keychain rejects the write, "such as when it's locked in an
SSH session", the login goes to `~/.claude/.credentials.json`. Issues 5957, 44089 and 66462 on the
anthropics/claude-code repository report being asked to log in over SSH although the login is in the keychain.

Unverified premise: that a job started by launchd in the Background session cannot read the login keychain either, with
and without somebody logged in at the screen. To settle it, sign Claude in at the screen of a remote Mac set up by
Farhelm and start Claude from Farhelm, once while logged in and once after a reboot. Then sign in inside the Farhelm
session and check that the next session stays signed in.

Fix: if confirmed, say in the add-a-remote-host and Claude docs pages that on a remote Mac the login should be made in a
Farhelm session or over SSH, or that the keychain has to be unlocked with `security unlock-keychain`. No code change is
known to be needed. Farhelm deliberately does not handle subscription logins (`CONTRACT/harness-claude.md`).

Rules that might seem to cover it: R-06JRG says that a session behaves as if the user had connected over SSH and typed
the command. Plain SSH appears to have the same limit, so the behavior follows the rule, but the rule does not mention
or accept this effect. FILTER.md, "Harm whose route is not established in shipped code", could apply if triage considers
the launchd premise unproven.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
