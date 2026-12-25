# The recipe editor's advice to restart a session does not apply the change

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You change the Claude Code or Codex endpoint in a recipe, or set it to None, and save. The text beside the choice says
"Restart a running session to pick up changes." You restart the session in a sandbox or container that is connected, and
it still talks to the old endpoint with the old token. A new session there does the same. No warning appears, and it
stays that way until the sandbox or container reconnects, which can take days.

## Details

The help is at `crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:95-96` (Claude Code) and `:107`
(Codex). A session reads the delivered file when it starts, and that file changes only when a delivery pass runs. Saving
a recipe starts none: the passes run at a connection, at setup, when a credential's value is replaced
(`crates/farhelm-helm/src/credentials.rs:524`) and at an ordinary SSH host's own save. Even a value replacement sends a
connected sandbox the choices it connected with (the doc of `push_one` in
`crates/farhelm-helm/src/provisioning/credential_delivery.rs`, about `:1440-1450`; test
`replacement_defers_recipe_edits_until_the_next_connection` in `credential_delivery_tests.rs`).

The accurate sentence, "Tunnel, endpoint, and credential changes apply to existing sandboxes and containers the next
time they connect", stands alone at the bottom of the form (`crates/gui/farhelm-gui/src/environment_ui.rs:1791-1801`)
and contradicts the advice beside the field. The same advice in Host settings
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:149`, `:165`) is correct, because that save is sent at once.

The withdrawal case is worth stating too: after a recipe's GitHub token is set to None and the token deleted from
Farhelm, a connected sandbox still holds the file and hands the token to new sessions until it reconnects.

Fix: either deliver a saved recipe's choices to its connected hosts, or word the help as reconnect first, then restart,
and name the way to reconnect (Retry in the host's menu).

Confidence: confirmed from source and the cited test's text. Suggested bucket: `highest`, uncertain. The app gives a
false instruction here. A user who moves a recipe off an endpoint, or sets it to None, and restarts the session as told
keeps sending the agent's traffic and the old token to the old endpoint, with no warning, until a reconnect that can be
days away. That needs no rare step. The argument for `high` is that the accurate sentence stands at the bottom of the
same form, and that R-42X20 specifies that a recipe edit waits for the next connection. R-42X20 gives no reason for the
wait, and R-76Y51, which sends the user to the vendor for a leaked credential, does not speak of an endpoint the user
stopped trusting. Possible cover: R-W34RE, R-VWMFB, R-42X20 and R-HK5RP specify the timing; none accepts the
contradicting text.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
