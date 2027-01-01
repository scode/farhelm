# A refused explicit pick of the currently displayed model or effort can stay off screen

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Choosing the displayed model again sends a real request. If the host refuses it while the user reads earlier messages,
the editor clears the command without showing the refusal.

## Details

Review report chat-1/l6 on 7154ca7c50c10effdf629b33734fd9d3d745c04f

Under crates/gui/farhelm-gui/src/direct_agent, slash.rs:1280–1285 accepts the current choice and view.rs:7990–8017
tracks then sends it. With no earlier same-option change, action_notes.rs:249–261 skips tracking it. If a blocking form
arrives at the host before submission but has not reached the viewer,
crates/farhelm-supervisor/src/direct_agent/acp.rs:6795–6801 refuses it. The generic refusal
(service/direct_stream.rs:179) then finds no live setting at action_notes.rs:329–356. view.rs:4454–4460 skips the editor
copy required by R-51AQN (INTERNALS.md:1028–1035). Trace this order with no permission answer in flight. Track the
outstanding submission separately from whether it needs a reconnect or uncertainty note. The switch-back test in
tests/action_notes.rs:1021 covers a different case, replacing an outstanding pick.

Suggested bucket: other, a missed diagnostic in a narrow timing window.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
