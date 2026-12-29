# Queue can include a file that finished uploading after the press

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

Pressing Queue while an upload is pending can send a different message when the mouse comes up, including files or
dictated text added after the press.

## Details

Reviewers differed on priority. This entry keeps the higher assessment (high). The narrower assessment below applies if
the additional consequence cannot occur.

Review codex-5/l2 at 88d4fd3346988017f7e2ef337539e8392c5fb834

Source inspection at crates/gui/farhelm-gui/src/direct_agent/view.rs:12635-36 captures only the turn and connection.
crates/gui/farhelm-gui/src/prompt.rs:1534-39 reuses that presentation through a redraw. view.rs:11468-77 checks only
that turn before submit_as reads the live draft at 4785-90 and send_prompt copies live chips at 4863 and recordings
at 4927. An upload can add a chip at 7086 and a voice instruction at 7096 during a held press without changing the turn.
A refused message can also populate an empty draft at 6806-11. Trace a plain nonempty draft with a pending upload
completing between press and release on the same button. R-DT3YT requires the shown command. Give Queue a distinct
presented snapshot including draft, command selection and attachment revision, and ignore a changed press. Synthesis
strengthens the geometry premise. In view.rs:13070-90,13236-62 Queue sits below the attachment/editor block, with no
spelling row for plain text and a flexible transcript above. In a roomy pane the upload strip and chip change space
above the button. The plain draft path at 6430-64 checks a slash target, not a chip revision. R-51AQN
(direct_agent/INTERNALS.md:848) also requires draft and pick checks for Queue.

Suggested bucket: high, an unintended submission to a running coding session, no established loss of work. Confidence:
likely, assumes the button stays under the pointer through the update.

Possible coverage: none

### Related report from messages-16/l3

A recording can finish while the user is pressing Queue on a recalled message. Queue can then include audio and words
absent when the user pressed it.

Review messages-16/l3 at c3967540ea92e281cd7677106229cb8dc058c879

Static source at crates/gui/farhelm-gui/src/direct_agent/view.rs:7012-7067 newly updates a displayed history entry when
its displaced upload finishes. A one-line draft and short preamble can still fit with the same Queue button. At
12635-12636 the presentation check captures only turn and connection. At 11468-11477 the click checks that turn then
uses live state at 6430-6444, 4785-4819 and 4863-4864. No draft or chip version is compared, so a press held through
completion on the same turn can send a changed message. Verify by tracing the press frame and completion in this order.
Capture a draft and chip revision for Queue and require it unchanged from presented press to activation. R-DT3YT and
R-G9KB0 apply. Ordinary Enter using completed chips is separate.

Suggested bucket: other, a narrow timing window with an unintended message on the intended session. Confidence:
confirmed from source under the stable button conditions below.

Possible coverage: codex-5 l2 for the shared Queue handler. CONTRACT/helm-connection.md R-5NHH8 and R-XRNS6 permit early
input before a background update displays. A held click spanning an intervening presented frame is distinct.

Further source validation: Confidence: confirmed by static control flow for a stable turn and connection. At
crates/gui/farhelm-gui/src/direct_agent/view.rs:6129-6137 an edit while browsing moves the outstanding upload to local
history. Up can show that local entry again before completion. Queue is below the editor (13070-13080), so with no
escaped spelling the additional chip and instruction grow above the button. vendor/gpui/src/elements/div.rs:3130-3155
and 3280-3307 retain the mouse down and activate listeners on hovered release.
crates/gui/farhelm-gui/src/prompt.rs:1498-1500,1534-1540 reuse the same presentation mark for unchanged data and offer.
direct_agent/slash.rs:1512-1515 takes the current draft with the menu closed. Thus even after another presented frame
the original press can activate the changed payload. This is the new recalled-entry path, independent of any earlier
behavior on a regular draft. Synthesis: The audio-specific case changes the actual message text as well as the path
list. A kept recording may be sent through view.rs:6934-6959. For an audio-capable destination
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:140-157,489 sends the WAV as localAudio. The normal file case
only adds a chip. A shared fix must check both, including a change in instruction text. The displacement guard at
view.rs:6132-6136 blocks auto-send only. tests/undelivered.rs:673-698,703-732 exercise displacement and a recalled fill,
without pressing Queue across completion.

### Related report from composer-1/l3

Holding Queue while an upload finishes can attach a file that was pending when the user pressed Queue.

Review composer-1/l3 at 88d4fd3346988017f7e2ef337539e8392c5fb834 (later caller, outside the assigned three commits,
surfaced per handler instruction).

Revised after checking layout. Under crates/gui/farhelm-gui/src/, direct_agent/view.rs:12635-12636 captures only turn
and connection. prompt.rs:1498-1501,1529-1544 reuses the shown action through redraws while those match.
direct_agent/view.rs:11455-11478 checks the press against it, then 4782-4821 resolves the live draft and 4858-4866 reads
current chips. An upload finishing at 7086-7105 adds a chip without changing turn or connection. Lines 13070-13098 place
both upload status and the editor above Queue, so in a tall pane with no escaped copy the same button can remain under
the pointer. Follow a held press over an upload completion and redraw before release. Unlike the contract for unfinished
uploads at 4844-4850, the press now includes a newly finished file. Bind the pointer action to the shown draft, command
identity and finished attachments and reject a changed offer through release (R-DT3YT, R-G9KB0).

Suggested bucket: other, rare unintended queue contents, no loss established. Confidence: confirmed from source, no
execution.

Possible coverage: R-XRNS6 covers input before redraw, not a held press spanning presentation. Same path independently
flagged by Codex-5 l2 and messages-16 l3 per coordinator. Consolidate under #6995.
