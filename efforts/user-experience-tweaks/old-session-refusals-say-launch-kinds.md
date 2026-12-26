# Sessions from an old Farhelm are refused as "created before launch kinds"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who has kept a session since an early release asks an agent to restart it with other settings or to copy it. The
answer is "this session was created before launch kinds, so Restart with cannot change its launch". "Launch kinds" is a
term from Farhelm's own development history and appears nowhere in the product. The reader can follow the advice to use
Replace with, but cannot tell what is wrong with their session.

## Details

The phrase is in `crates/farhelm-supervisor/src/service/core.rs:4038-4044`,
`crates/farhelm-proto/src/session_launch.rs:702-706` ("a launch from before launch kinds cannot be used to start a
session; start a new agent or command launch instead"), `crates/farhelm-supervisor/src/service/handlers.rs:3822` and
`crates/farhelm-helm/src/sessions.rs:2513`. Tests require it: `core.rs:20357`, `session_launch.rs:1230`,
`handlers.rs:4739` and 4855, and in the helm `sessions_tests.rs:5590` and `agent_requests.rs:11745`.

The app's own words for the same state avoid the term (`crates/gui/farhelm-gui/src/session_list/restart.rs`: "this
session can't be resumed. Use Replace with... to start over"). The app normally does not offer the refused actions, so
the readers are mostly agents that use the `farhelm agent` commands and the people they report to.

A fix says "this session was created by an older version of Farhelm, so its settings can't be changed; use Replace with
to start it over".

Confidence: confirmed from source. Suggested bucket: other. R-EY4Z6 names the remedy and not this phrase.
`trailing-r-ey4z6-stale-agent-clone-remedy.md` is about which remedy a refused clone names. One change could handle
both. This came from the whole-product user-experience review.

Clone reaches the phrase from `crates/farhelm-helm/src/agent_requests.rs:4265` and 4756. The agent manual uses the same
term, "sessions from before launch kinds" (`crates/farhelm/src/agent_instructions.rs:241-242`), and should change with
it. The app already says in the launcher that the session was created with an older version of Farhelm
(`crates/gui/farhelm-gui/src/launcher/entry.rs:448-451`). The test `clone_of_a_legacy_source_is_refused_with_a_remedy`
pins the phrase. R-WAKXR lists such a source as refused and does not fix the words.
