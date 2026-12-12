# Down can no longer restore a draft after startup failure empties history

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

After setup fails and empties history, Down can stop restoring your draft. Reopening the view can still recover it.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r40`, log line 112, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1138-1151,1717-1753,2823-2852`

TLDR After setup fails and you restart in the same pane, Down can leave the dropped prompt in the editor instead of
bringing back the draft you were writing.

Details in crates/gui/farhelm-gui/src/direct_agent/view.rs:1461-1467 queue one prompt during a fresh start. With no
previous prompts, Up from a separate draft shows the only queued entry, keeping the draft in the history walk
(:1708-1753). A failed setup now removes that sole entry (:1138-1151) and hides the editor without removing its state
(:2823-2852). A same-pane named Restart with can reopen it even before any history is replayed. Down at the end of the
one-line recalled text returns at :1735-1737 on empty history, before taking the walk and restoring its draft.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI view.rs:1190-1204,1539-1551,1802-1855,2945-2976 still does this.
CONTRACT/sessions-lifecycle.md R-0B625:348-353, GUI launcher/entry.rs:300-324,389-397 and supervisor
service/core/direct_agents.rs:1713-1734,1889-1895 permit a named target without prior capture and start without an
initial prompt. launcher/launch.rs:766, session_pane.rs:507-532, terminal/set.rs:1602-1605 retain the same surface on
that path. GUI INTERNALS.md R-F8PMQ:404-412 says “leaving the walk restores what the user had typed.” Restore a saved
draft on Down even with no entries left or unwind the walk on dropping its last entry.

Check a failed start followed by a same-pane restart with no transcript prompts.

Bucket other. Confirmed source only. The kept draft is still available on remount if untouched, so this alone is not
permanent loss. No setting or slash required, no unmount as in r13 or slash/l54.

possible_cover none. proposed_drop false. Confirmed with a live host after a new-session error (tip
acp.rs:1732-1737,754-759). session_pane/card.rs:97-115 requires Interrupted or terminal_missing, so a setup Error alone
leaves the view. service/core/direct_agents.rs:201-208,321-341 accepts a connected core for Restart with stop consent,
and :367-410 carries a transcript that need contain no prompts. GUI transcript.rs:674-676 ignores error notices and the
separator when building prompt history. The startup failure test at tip tests.rs:6107-6153 and the history test at
:1757-1784 do not combine these states. Compare parent 002ce5d86db1965e902ad4f68eaa96cd4bb50438 view.rs:1013-1024,2617
where this closure required exit. r41 separately requires a chip update followed by unmount to lose the saved text.
