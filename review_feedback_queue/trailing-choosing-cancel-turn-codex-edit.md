# Choosing Cancel turn on a Codex edit leaves the turn available for messages and other decisions

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

Farhelm can send a held message to the turn the user just cancelled, or keep asking for decisions on that turn.

## Details

Review codex-9/l8 at 4202cc9c28b46500c00eb1f7758f80980186f53e

At crates/farhelm-supervisor/src/direct_agent/codex/requests/permissions.rs:216-218 the explicit option is Cancel turn.
requests.rs:75-83 documents that this interrupts the whole turn. Yet :374-413 merely replies and removes that one wait.
codex.rs:1175-1179 then releases input. With the final root wait gone, codex/input.rs:389-424 dispatches a queued steer
in that same step. If other requests remain, :250-255 still accepts decisions on this turn. Compare the stop path
:984-996 which marks stopping and settles sibling requests under R-HCKBW (CONTRACT.md:2764-2767). Apply the root
cancellation transition on that choice before release, keeping child targets separate and avoiding a duplicate answer.
Check one held steer and separately two waits on the same turn. This is about dispatch, not whether the peer ultimately
accepts the steer.

Suggested bucket: other, unnecessary delivery attempt or stale questions pending turn completion. Confidence: confirmed
for local dispatch and outstanding waits from source. Peer acceptance is not assumed.

Possible coverage: none
