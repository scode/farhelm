# Claude may read as signed out on a remote Mac where the user has already signed in

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user signs in to Claude at the screen of a Mac mini, as the docs say ("sign in on that host the way you normally do"),
adds that Mac to Farhelm as an SSH host and starts a Claude session. Claude may say that it is not logged in, although
it works in the Mac's own Terminal. Claude (Farhelm) now says to sign in again from a terminal tab. Terminal Claude and
the docs still don't explain the difference.

## Details

Confidence: confirmed for the cause, likely for what the user sees. Suggested bucket: `other`, since what is established
is a missing explanation and one more login. It would be `high` if a login made inside a Farhelm session does not last
either, because Claude would then be unusable with a subscription on remote Macs.

The service Farhelm installs on a remote Mac is limited to the Background session type and loaded for the user outside
the screen login (`crates/farhelm-helm/src/provisioning/macos.rs:95`, R-KXYW8 and R-GGEHB in
`crates/farhelm-helm/src/provisioning/CONTRACT.md`). Every session there is started from that service, and nothing in
`crates/farhelm-supervisor/src/service/core/host_launch.rs` changes the login context.

The vendor's side: Claude Code's authentication page (code.claude.com/docs/en/authentication) says that on macOS
credentials are stored in the Keychain, and that when the Keychain rejects the write, "such as when it's locked in an
SSH session", the login goes to `~/.claude/.credentials.json`. Issues 5957, 44089 and 66462 on the
anthropics/claude-code repository report being asked to log in over SSH although the login is in the keychain.

Confirmed 2027-01-01 on macOS 26.6.2 with somebody logged in at the screen: a launchd job in the Background session
could neither read nor write the login keychain (`security` exit 36, "User interaction is not allowed"), and
`claude auth status` reported no login there while it reported one in the logged-in session. With a dummy login in
`~/.claude/.credentials.json`, or `CLAUDE_CODE_OAUTH_TOKEN` set, the same job reported a login. Still unverified: that a
real login made inside a Farhelm session ends up in that file, as the vendor documents, and what happens after a reboot
with nobody logged in.

Fix: say in the add-a-remote-host and Claude docs pages that on a remote Mac the login should be made in a Farhelm
session or over SSH, or that the keychain has to be unlocked with `security unlock-keychain`. Claude (Farhelm) already
points to a terminal tab in the pane. No code change is known to be needed for terminal Claude. Farhelm deliberately
does not handle subscription logins (`CONTRACT/harness-claude.md`).

Rules that might seem to cover it: R-06JRG says that a session behaves as if the user had connected over SSH and typed
the command. Plain SSH appears to have the same limit, so the behavior follows the rule, but the rule does not mention
or accept this effect.

From the whole-product user-experience review at the reviewed commit. The keychain measurements came later, while adding
Mac support to Claude (Farhelm).
