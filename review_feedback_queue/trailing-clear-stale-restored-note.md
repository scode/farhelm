# After /clear the desktop can still say a lost prompt is in the empty editor

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

After a clear, a notice can claim the empty editor still contains a recovered prompt.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q13`, log line 54, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1998-2021,3217-3229`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR After /clear the desktop can still say a lost prompt is in
the empty editor. A reconnect with an ordinary unconfirmed prompt restores it and sets Unsent::Restored (2944-2953).
Clearing that text with Ctrl+C (1547-62), typing /clear (1831-39), and dispatching it now preserves self.unsent, unlike
the pre-change common cleanup. Even after the new snapshot the row at 3217-3219 still prints “it is back in the editor”
(304-305), although the editor was emptied.

R-A70GF GUI direct_agent/CONTRACT.md:96-105 distinguishes restoration from naming. Retire Restored when the draft no
longer contains that text, or name the earlier unresolved send separately.

Check the note after reconnect and successful dispatch. Other uncertain notices should stay independent.

Bucket other.

Confidence confirmed by source.

possible_cover R-F20D9 GUI direct_agent/CONTRACT.md:240-244 requires separate warnings, not a stale location claim.
proposed_drop false. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. GUI direct_agent/view.rs:2976-2985 sets
Restored, :1863-1871 does not retire it on edit, :2019-2050 clears the editor but preserves unsent on this branch, and
:3249-3251 continues the location claim. Unlike slash:l7 (:1974-1979) the note survives. Unlike ready:r11 (:3249-3262)
no upload failure is needed. Diagnostic only, retain other. proposed_drop false.
