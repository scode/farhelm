# Moving with a default export silently turns alerts off and unselects every saved token

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone moving to a new computer exports with credentials left out, which is the default and the choice the warning
label encourages. The page says the file holds alert settings, remote hosts and recipes. After the import, phone alerts
are switched off, and no host or recipe has a GitHub token or API endpoint token selected any more. The app says neither
thing. The user adds the same tokens again under the same names and believes the move is complete, then misses an alert
or finds an agent that cannot sign in. Every host and recipe has to be opened and its token chosen again, from memory.

## Details

`scrub_secrets` (`crates/farhelm-helm/src/store/config_bundle.rs:1283`) deletes the named credentials and also removes
the reference to them from every recipe (`recipe_without_token_names`, line 1361) and every SSH host
(`host_credentials_without_token_names`, line 1385). Endpoint base URLs stay. `ntfy_without_credentials` (line 1417)
writes `enabled: false` and an empty topic. The test `an_import_without_credentials_clears_them_on_the_destination`
(line 5272) pins the result.

What the app says, all in `crates/gui/farhelm-gui/src/settings/transfer.rs`: `EXPORT_HELP` (lines 98-101) promises
'alert settings' and lists what is left out without these. The checkbox help (line 72) speaks only of secrets. The
import question (line 975) says 'Credentials: not included. Importing will clear your saved credentials, Tensorlake API
key, ntfy token, and ntfy topic on this Farhelm', which on a fresh machine reads as nothing to lose. `imported_line`
(lines 775-791) adds only counts, Take over and removed hosts. The danger banner that reveals that the ntfy topic counts
as a credential is drawn only when the box is checked. The website's Settings page does mention both results.

Afterwards the affected hosts show no warning. An endpoint with no token is a valid setting, so credential delivery
succeeds (`resolve_endpoint`, `crates/farhelm-helm/src/provisioning/credential_delivery.rs:2551`), and Claude Code is
given the placeholder bearer `farhelm-tokenless` (`provisioning/agent_endpoints.rs:331`). The first sign is a refusal
inside a session, or a missing alert.

A small fix says, beside the unchecked box, in the question and in the result line, that phone alerts will be off and
that hosts and recipes need their tokens chosen again, and names those hosts and recipes in the result. A larger one
keeps the credential names (not the secrets) in the file and shows them as missing; that changes `R-YDKKK` and
`R-XQSR9`.

Confidence: confirmed from source for the stored result and the words. That an endpoint refuses the agent is likely; it
depends on the endpoint requiring its token. Suggested bucket: `high`, because moving machines is what this feature is
for, the default choice leads here, and the failure appears later and somewhere else. Possible cover: `R-CC2S1` ('alerts
arrive turned off', 'name no token') and `R-YDKKK` specify the behavior, and the latter's reason explains leaving
secrets out. Neither accepts leaving the user untold. `R-5YFKT` and `R-D49ES` govern the page's and the question's
words.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
