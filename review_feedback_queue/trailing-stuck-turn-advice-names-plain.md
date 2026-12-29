# Stuck-turn advice names plain Stop on a sandbox whose only stop action also suspends it

Reviewed commit: b2f2c196c82cd9383719f259a579525e9f4e45fa

## TLDR

A user trying to end a stuck turn can be directed to a missing action. On a session-owned sandbox the available action
also freezes sibling sessions.

## Details

Review lifecycle-4/l7 at b2f2c196c82cd9383719f259a579525e9f4e45fa

Under crates/gui/farhelm-gui/src, direct_agent/view.rs:8016-8026 assumes every session has Stop. Without Restart it
selects the literal fallback at :638,642,654,656. A direct launch can lack a captured conversation
(CONTRACT/sessions-restart.md:715-722 R-S249S). More specifically, CONTRACT/harness-codex.md:264-265 allows an
autonomous turn. On a fresh unconfirmed thread without a cold read,
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:720-771 starts it without the user acceptance at :626. An
interrupt reply alone does not end it (:774-775). On a session-owned sandbox, session_list/environment.rs:132-144
selects StopAndSuspend. session_pane/header.rs:1173-1181 and session_list/menu.rs:1555,1831-1846 provide only the
combined action. CONTRACT/environments-sandbox-sessions.md:230-235,1020-1034 R-5Y41Z and R-JNWNQ explain the different
scope. Check the ten-second line on a session-owned sandbox without Resume. Update R-F20D9 and use the actual stop
disposition for the fallback, including short text and guarded clear advice where applicable.

Suggested bucket: other, misleading recovery guidance. The real button names its broader action, and the advice itself
sends nothing. Confidence: likely by source only. The exact timing of a ten-second wait without a capture on a sandbox
has not been observed.

Possible coverage: GUI direct_agent/CONTRACT.md:824-825,864-865,881 requires the literal Stop fallback, but does not
explain or accept its mismatch with the only sandbox control. This is a spec issue too.
