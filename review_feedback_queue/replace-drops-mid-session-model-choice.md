# Replace promises "the same settings" but goes back to the model chosen at launch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts an Antigravity (Farhelm) session on a fast model and later changes to a stronger one with `/model` and
`/effort`. The strip above the editor shows the new choice. For a clean start they press Replace. The menu, the hover
text and the question all promise a fresh session with the same settings. The new session runs on the old, weaker model.
Nothing says so except the small values on the strip, so the user can work for a while before noticing. Restart and
`/clear` both keep the choice, which makes this harder to expect.

## Details

The promise is in `crates/gui/farhelm-gui/src/session_list/replace.rs:61-69` ("a fresh session with the same settings
takes its place"), `session_list/menu.rs`, about 1178 ("Fresh conversation, same settings"), `session_pane/header.rs`,
about 1466, and the website's `website/src/content/docs/docs/using/stop-restart-resume.mdx:17` and 193. A plain Replace
starts from the stored launch (`crates/farhelm-helm/src/sessions.rs:5180-5199`). The e2e test
`agent_restart_keeps_the_choices_but_new_sessions_use_the_launch`
(`crates/farhelm/tests/e2e/direct_agents.rs:1056-1077`) pins that both forms of Replace return to the model and effort
of the launch.

Two possible fixes. Carry the accepted model and effort into a plain Replace, which changes R-QHC43. Or have the
question say which model and effort the new session will use when they differ from the current ones.

Confidence: confirmed from source and the test's assertions. No test was run. Suggested bucket: other, because it is
limited to one agent and visible on the strip.

R-QHC43 says that Replace, Replace with and Clone "still use the session's original launch settings, never mid-session
`/model` or `/effort` choices". It gives no reason and does not address the words "same settings", so it settles the
behavior more than this defect. `restart-reverts-terminal-model-change.md` is the same surprise on Restart of a terminal
agent. This came from the whole-product user-experience review.
