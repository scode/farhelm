# Restarting an old Grok session from the command line is refused without a next step

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After an update, a user asks an agent to restart their Grok session. The command says that Farhelm cannot verify that
the new Grok can reopen the conversation, and stops there. In the app the same explanation ends by pointing to "Replace
with…". For a Cursor session the same command says to start a new session with another agent. The agent has nothing to
tell the user to do.

## Details

`require_restartable_launch` (`crates/farhelm-helm/src/sessions.rs:2468-2476`) gets a remedy from its callers and drops
it in the old-Grok branch. The agent's restart supplies "start a new session with another agent or command"
(`crates/farhelm-helm/src/agent_requests.rs:782-785`). The text is `OLD_GROK_RESTART_UNAVAILABLE`
(`crates/farhelm-proto/src/lib.rs:1799`), and the app adds its own next step. The manual gives the reason and only says
to "tell the user instead" (`crates/farhelm/src/agent_instructions.rs:138-141`).

Fix: add the caller's remedy on the agent path, for example "Start a new session with --agent grok-build". One
end-to-end test pins the exact text for the app's route (`crates/farhelm/tests/e2e/agent_listing_real_stack.rs:1152`).

Suggested bucket: `other`, because it concerns sessions of one retired agent, and the user can see the next step in the
app.

Confidence: confirmed from source.

Possible cover: R-C34JG (`CONTRACT/session-view.md`) asks for "the same restriction as the UI, without a timing claim or
feedback invitation". It leaves out only those two, while R-1DHJ0 has the app point to Replace with. FILTER.md's rule on
harnesses without first-class support needs a rare or unconfirmed trigger, which this is not.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
