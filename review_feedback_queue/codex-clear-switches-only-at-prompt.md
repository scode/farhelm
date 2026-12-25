# After /clear, /new or /resume in Codex, Restart still opens the previous conversation until the next prompt

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm learns that a Codex user moved to another conversation only when they send the next prompt there. If the host
reboots or the user presses Restart before that, the session comes back in the conversation they had left. The button
says that restarting resumes "this conversation". The Codex guide says that running /clear switches Farhelm off the old
conversation immediately, which is wrong.

## Details

Farhelm follows Codex through the report Codex sends when a conversation starts, and Codex holds that report back until
the next prompt is submitted. Farhelm's own live test records this for `/new` and `/clear` with Codex 0.172.0
(`crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs:147-149`, `:244-249` and `:1137-1165`).
Reading Codex's public source suggests that `/resume` behaves the same way; that part was not tested.

Until the report arrives, the earlier conversation stays the target, and the help of the Restart button says "restarting
resumes this conversation" (`crates/gui/farhelm-gui/src/session_list/restart.rs:189`).

The guide says the opposite at `website/src/content/docs/docs/agents/codex.md:90-91`: "Running `/clear` switches Farhelm
off the old conversation immediately". The Muse guide describes the same delay correctly at
`website/src/content/docs/docs/agents/muse.md:55-57`.

To verify, run `/clear` in a Codex session that has a captured conversation, send nothing and press Restart.

Fix: correct the Codex guide to say what the Muse guide says and include `/new` and `/resume`. In the app, the help for
Codex and Muse could say that Restart resumes the last conversation in which a prompt was sent.

Suggested bucket: other. Nothing is deleted, and the other conversation can be reached again inside Codex. Confidence:
confirmed for `/new`, `/clear` and the guide; likely for `/resume`.

Possible cover: R-BPTZ2 accepts resuming the previous conversation "within a brief window" after a switch, and this
window can last for hours. R-XW9NN records the gap for Muse only. R-PBPAY and R-MV6RX do not mention the delay after a
later switch.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
