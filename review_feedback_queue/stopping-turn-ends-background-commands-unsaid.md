# Interrupting a turn also ends commands left running, and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has the agent start a dev server, which keeps running. Later the agent goes the wrong way on another request
and the user presses Escape. The server is ended along with the turn. The transcript says 'Turn cancelled' and nothing
more; the server's own row, further up and usually folded away, changes to cancelled or failed. The user finds out when
the page stops loading and has no reason to connect it with Escape.

## Details

Bucket: `highest`, uncertain. A process that the user left running ends, and that goes beyond what "Stop the agent's
turn and withdraw its questions" says. The rule states it as fact, and the repository has an opt-in test against the
real agent for exactly this case, described below. It would be `high` if triage weighs that the user did press stop and
that such a command, a dev server for example, can usually be started again. Two things stay open: no recorded result of
that test was found, and commands that the agent starts as daemons were not shown to end.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`R-7SXR6` (`CONTRACT/harness-antigravity.md`) says: 'Cancelling the turn, with Escape or Ctrl+C, also ends those
commands.' The end-to-end test `cancelling_a_turn_ends_the_commands_a_mid_turn_prompt_carried`
(`crates/farhelm/tests/e2e/direct_agents.rs`, from about line 1252) pins it against a stub, and its comment says that
only a turn's own command was probed. The test against the real agent goes further: `cancel_and_check`
(`crates/farhelm/tests/e2e/real_agent_capture/drift/acp_mid_turn_prompt.rs`, from line 190) cancels a second turn that
carries a command started in the first, and fails unless that same process exits. `docs/harness-drift-tests.md` (from
line 45) describes it. `efforts/direct-agent-experience.md` (about line 2951) cites the vendor's 1.5.10 release note,
which says that cancelling a prompt stops background work.

What the user reads: 'Turn cancelled' (`stop_words`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, line
3431), 'Esc cancels the turn' (`direct_agent/view/prompt_strip.rs:675`), and the Stop turn button's help, 'Stop the
agent's turn and withdraw its questions' (`direct_agent/view/question_dock.rs:1100-1106`). The activity line counts
other running calls as '(+N more)' without saying that Escape ends them.

A related way in: while only such a command runs, the session keeps reading Working, so a user may press Escape to end a
turn that looks stuck. `TODO.md` has a deferred entry for that display ('Show an Antigravity (ACP) turn held only by
background commands as idle'); it does not cover this.

Fix: name what ended, for example 'Turn cancelled. This also stopped: npm run dev', and say in the Stop turn help that
commands the agent left running end too.

Confidence: confirmed from source for the missing words. That the real agent ends a command of an earlier turn rests on
the rule, the vendor's note and the test that requires it; no run of that test was seen. Possible cover: `R-7SXR6`,
whose '(accepted gap)' is attached to the sentence before this one and which gives no reason for leaving the user
untold.
