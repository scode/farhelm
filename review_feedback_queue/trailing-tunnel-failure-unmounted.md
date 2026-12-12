# Switching sessions loses a pending tunnel open’s failure notice

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

Switching sessions can hide a failed tunnel open.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l5`, log line 73, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/terminal/tunnels.rs:451-471`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f, follow-up 15dfec7d3947ce15fb3031627d42efb60defb2b5.

TLDR: Cmd-click a remote link with consent, switch sessions while it opens and return. If opening failed, Farhelm has
lost the reason. Even a browser launch failure can leave the listener running with no explanation.

Details: crates/gui/farhelm-gui/src/direct_agent/links.rs:768-771 hands off to terminal/tunnels.rs:407-409,429-455. Once
the open has been sent, the only path to settled and its notice (465-472) is through the original weak view.
session_pane.rs:13-18,506-516 drops that set on selection change. direct_agent/view.rs:521-524 and
terminal/tunnels.rs:221-255 reuse only closing state. Returning builds fresh empty failures. operations.rs:1089-1101
stores the refusal on OpKey::tunnels, but its only uses in the GUI are terminal/tunnels.rs:440,530 to start commands.
The notice (304-312,789-801) never consults it. crates/farhelm-helm/src/tunnels.rs:447-474 publishes before native
dispatch and can report an opener failure with the listener still live.

R-99F5K (direct_agent/CONTRACT.md:140-142) and the follow-up R-14Z7Z (CONTRACT/open-url-and-tunnels.md:94-95 at
15dfec7d3947ce15fb3031627d42efb60defb2b5) promise dismissible failures, R-97RYH (CONTRACT/helm-connection.md:33-34)
requires outcomes absent a reset.

R-CJBKS (crates/gui/farhelm-gui/src/approvals/INTERNALS.md:109-115) conditions dispatch after consent save on view
lifetime, not reporting an already sent operation. Persist pending results per session or consume the operation's
refusal on remount with Dismiss clearing it.

Check a late refusal after switching away and back.

Bucket other, confirmed source only. Caveat: inherits the terminal behavior. No unauthorized listener or data loss
shown.

possible_cover: pre-existing shared handler. proposed_drop: false, no rule allowing lost refusals found.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 this is a session selection change, not a shell tab switch.
terminal/set.rs:946-951,1510 shares the same tunnels entity across tabs. session_pane.rs:506-516 still replaces it on
session selection. direct_agent/view.rs:689-703 reuses only while_closing, entered by terminal/tunnels.rs:481-494, not
send_open. No other OpKey::tunnels reader in the GUI. Losing pending startup prompts in ready:r13 has a related remount
trigger but a separate data owner and consequence. No assertion of lost prompt content here.
