# Clicking a drawn /clear row can clear the replacement attachment

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

If a click reaches the previous menu after reconnect, it can clear the replacement conversation.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l14`, log line 63, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:763,824-827, view.rs:1065,1667-1682,1720-1734`

Reviewed commit 4c88ac40108fc0fb2f92619a778024de93db3377, interface to clear at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR: A click on /clear can go to the replacement conversation before its
transcript appears.

At tip crates/gui/farhelm-gui/src/direct_agent/slash.rs:762,823-826 captures the command row and weak view only.
view.rs:1023-1032,1044-1060 can deliver Attached, Snapshot and ReplayComplete in one batch, replacing the attachment
(:1249-1262) and going live (:1210-1227) before the requested redraw. Cargo.toml:294 selects vendor/gpui-pre. Its
src/window.rs:6221,6429-6463 dispatches mouse input to rendered_frame.mouse_listeners, while dirty redraw at :6510
applies to key handling. src/elements/div.rs:3181-3196 allows the release on a hovered row with pending press. Thus a
still-rendered listener can see the newly live view. view.rs:1941-1953,2006-2050 takes that live attachment, drains the
queue and sends the command. Prompt CONTRACT.md R-DT3YT:154-160 and R-2TZ5M:175-180 require the shown target even for
direct requests. R-CYFE7:108-118 concerns actual confirmations, absent here.

R-QHC43 CONTRACT/direct-agents.md:230-243 defines the queue at dispatch, not cross-attachment retargeting. Capture the
drawn attachment and refuse on mismatch.

Bucket high for unintended clear.

Confidence confirmed source for dispatch path, likely impact if the replacement has a different conversation and input
precedes redraw. No execution or demonstrated permanent loss. Potential highest only with established loss of work.

possible_cover none. proposed_drop false.
