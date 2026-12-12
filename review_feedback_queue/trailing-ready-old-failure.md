# A refused file drop can leave a setup failure below Agent ready after Restart

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

At the reviewed tip a refused file drop could leave the old setup error after Restart. A later change appears to clear
it.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The independent check (DR28) found that an ordinary file drop and Restart suffice after failure. No narrow interruption
is needed for the stale error. After the reviewed range, bcc99b7af introduced AttachmentRefusal::Closed and clears it as
soon as the pane reopens (direct_agent/view.rs:1160–1164,2175–2178 at 9be1d563). Check that change first at triage. This
looks resolved.

Reviewer `ready/r24`, log line 66, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1994-2000,1082-1086,3117`

TLDR Drop a file after setup fails and then restart successfully in the same pane. The old failure can still appear
immediately below “Agent ready”.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:3591 accepts drops, :1994-2000 stores the old closed line
(:263-270,432-436) as an editor refusal even with no prompt. :1082-1086 retires only the starting refusal and :3117
renders the old reason when no unsent note masks it. Tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61
launcher/launch.rs:766, session_pane.rs:407-416,507-525 and terminal/set.rs:1602-1605 keep a mounted direct-agent pane
on Restart with. direct_agent/view.rs:3749,2179-2183,2118-2123 stores the sentence, :1249-1279,1122-1132 leave it,
:3192-3206,3249-3269 render both “Agent ready” and “The agent could not be set up to take prompts. Its transcript stays
here.” (:273-274).

R-1S9PD GUI INTERNALS.md:390-393 gives that refusal for closed panes.

R-0STE1 CONTRACT/direct-agents.md:118-127 gives the new run its own cue. Correct initial refusal and correct header,
inconsistent current status in the unlabelled editor note. Clear just the closed reason when the pane reopens or label
it as a past failed upload. Extend GUI tests.rs:3169 with a same-pane successful restart (:6032), no unsent prompt.
Distinct from q17 disconnected command and r11 masked refusals.

Bucket other, confirmed source only, conditional on surviving pane, no suggestion a file went through.

possible_cover no explicit permission to retain an obsolete closure note. proposed_drop false.
