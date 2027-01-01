# A full chat queue leaves a dictated prompt in the draft without the promised spoken notice

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

With a busy agent and a full queue, Farhelm can leave the recording in the prompt box without announcing that it was not
sent.

## Details

Review report dictation-1/l7 on c8d4e492d4382482fb7cb54892a739fcc8837c59

Under crates/gui/farhelm-gui/src, direct_agent/view.rs:8576-8613 checks queue occupancy only for steering agents and
installs the spoken note only if it decides against trying to send. For an ordinary queueing agent an otherwise empty
live draft can pass, then send_prompt at 5828-5836 returns on the queue limit at 5488-5489. The chip and text remain.
Only a static refusal appears (1025-1026,1355-1357,1474,14260), with no polite live region (host_text.rs:566,577),
unlike the advice at 1453-1456. Compare direct_agent/tests.rs:2503-2523 for the queue boundary. Verify the automatic
path with that queue state and check the spoken result before any manual Enter. Have send_prompt report whether it
accepted the prompt, and announce a retained dictation with the actual refusal reason on failure. Avoid advising Enter
while still blocked.

Suggested bucket: other, accessibility and feedback gap with an intact draft. Confidence: confirmed from source.

Possible cover: R-27FD6 requires polite announcement when the recording stays in the active draft.

Proposed drop: none
