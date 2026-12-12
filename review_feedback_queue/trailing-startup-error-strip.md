# An upload failure can hide which prompt a failed startup dropped

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

At the reviewed tip an upload error could hide which prompt startup dropped. A later change moved that warning clear of
the upload strip.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

At the reviewed tip the acp-attachment-limit plan protected the two warnings together. The independent check (DR36)
found it unclear whether the plan covered a dropped prompt on its own. After the range, bcc99b7af put the warning
outside the transcript even on its own (direct_agent/view.rs:3450–3487,3903–3918 at 9be1d563). This looks resolved.
Check that change first at triage.

Reviewer `ready/r34`, log line 92, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:3112-3116,3427,3619`

TLDR When setup fails after a file upload fails, the warning about the file can cover the name of the first waiting
prompt that never went. Scrolling cannot bring that last line any higher.

Details at the reviewed revision in crates/gui/farhelm-gui/src/direct_agent/view.rs:1996-2011 a live starting agent
accepts a file. ../terminal/attachments.rs:754-766,783-787 records a failed upload. Its strip at :283-327,885-893 is
opaque, bottom right, up to 80% wide. It stays until superseded (:602-609,681-686), but a closed surface refuses further
offers before attach. view.rs:1138-1151 drops the queue on failed setup and :3112-3116 puts the prompt name after the
explanation on a full-width row (:2543-2556). In a scrollable transcript, for instance after replay on Restart,
:3196,3388,3427 put that row at the bottom with no content after it. :3536,3619 overlays the strip. For a line that fits
the pane but whose identifying text extends under a wide failure, even the maximum scroll leaves that text obscured.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 view.rs:2114-2135,3256-3275,3527-3536,3568-3571,3762-3779 still do this.

R-A70GF GUI CONTRACT.md:99-102 (tip :106-109) requires “the note names the first one that never went”. Move the dropped
notice alongside the closure line, like the tip’s protected local clear notes (:3167-3186), or reserve strip space.

Check both text bounds after a failed setup with a long replay and failed upload.

Bucket other. Confirmed overlap by layout source, conditional on dimensions and history height, no rendered observation.
The closure line remains, and this does not imply further work loss.

possible_cover queue/q26 shares the overlay and a general layout fix, but concerns host totals after /clear. Here there
is no clear and the obscured note is local.

R-1S9PD GUI INTERNALS.md:386-393 discusses a file-count refusal yielding the note slot (r11), not occlusion by an upload
failure. proposed_drop false.
