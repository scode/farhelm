# Restarting a working session from the command line never names `--stop-if-running`

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent to restart another session. The user approves the card. Because the target is working, the command
fails and says to confirm stopping it and send the restart again "with that consent". A command line has nothing to
confirm in, and the option that gives the consent, `--stop-if-running`, is not mentioned. "This session's agent" also
reads as the session the command was typed in. The corrected command needs a second approval.

## Details

The sentence is written once for every client in `refuse_unconsented_stop_reading`
(`crates/farhelm-supervisor/src/service/core.rs:4114-4130`). The helm's restart arm
(`crates/farhelm-helm/src/agent_requests.rs:742-835`) asks for approval and then sends the restart, without checking the
known status first or rewording the refusal.

The refusal for a delete does it well: "the target session's agent or terminal tabs may still be running; pass
--stop-if-running to permit stopping them before deletion" (`agent_requests.rs:3127-3141`), and it comes before the
card.

Fix: on the agent path, check the known status before the card and say that the target's agent is working and that
`--stop-if-running` stops and restarts it. Reword the late refusal the same way.

Suggested bucket: `other`, because the option is in the help and the manual, and the cost is one wasted approval.

Confidence: confirmed from source.

Possible cover: R-CRBR1 and R-ZHVGQ require the option and the question, not this wording.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
