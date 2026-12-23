# A Guarded /clear that waits through lost output trusts an old permission mode

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

After /clear in a Guarded chat-view session, if some of the agent's output is lost at the wrong moment, Farhelm can
still send a waiting prompt relying on an old report that the agent asks before acting, although the lost output may
have said it stopped asking.

## Details

Bucket: `other`. The stronger consequence, a prompt that runs without approvals, needs an agent that leaves its asking
mode by itself, which nobody has shown. Evidence of that would move this to `highest`. The triaged decision behind the
plan `guarded-clear-gap-fail-closed.md` asked for a failed run also while a model or effort step is pending; the landed
code exempts a step that was not sent yet, and `R-BWGME` states that exemption.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `supervisor-direct-agents/f4` (findings log line 19); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:4800`. Source and contract analysis only.

Commit: 48940948d191e91c7fd6ca69690f50b34e6ecdaa (it closed the other cases; this exemption is kept by it).

Details (source reading only, nothing executed): on_gap calls clear_cut_short, which now fails a Guarded run, only when
the setup request being waited for may have reached the agent (acp.rs ~4796-4803, clear_request_unsent 3143). Take a
clear whose Guarded switch is already confirmed and whose model or effort step is still unsent. The lost output cannot
hold that step's answer, but it can hold a report that the agent left its asking mode. The clear goes on. If the step's
answer lists the configuration in full, the mode is read again and checked. If it is a bare success or an error, the
recorded mode is untouched (on_response, SetConfig arms ~3596-3630), next_startup_step's guard check passes on the old
report (guard_not_applied/current_mode_is_guarded, 2226-2283), and send_queued releases the held prompt. The doc comment
of clear_cut_short (3091-3100) gives exactly this as the reason not to trust an earlier report: 'the lost output may
have held a refused switch or a later change to a mode that does not ask'. R-3CZP5 (direct_agent/CONTRACT.md:1208-1211)
says a Guarded clear the agent reports switched to a non-asking mode during model or effort setup sends no held prompt.
Verify: follow a Guarded clear with the mode switch answered and the model step unsent through on_gap, then a bare model
answer. No test covers it: an_adopted_clear_setup_unwritten_through_a_gap_keeps_waiting has the mode switch itself
unsent, which must still be confirmed. Fix: when the waiting step is not Guarded's own switch, mark the mode unknown at
the gap so the step's answer must report an asking mode, or fail the run as for the other cases; adjust R-BWGME's
exemption.

Suggested bucket: other. A prompt could run without approvals in a Guarded session, but it needs lost output during a
short window, an agent that changes its own mode then, and an answer without the configuration. An unprompted mode
change lost while the session is simply ready is not caught either. Confidence: likely; control flow confirmed from
source, unverified that the installed agent changes mode by itself or answers this way.

possible_cover: R-BWGME (direct_agent/CONTRACT.md:1283): 'unless the request the clear waits for had not yet been handed
to the agent, whose answer the lost output cannot have held'. It states the exemption, but its reason covers only the
missing answer, not a lost mode change, and it does not call this accepted.

proposed_drop: none.
