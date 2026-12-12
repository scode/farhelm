# An unavailable host can turn a selected agent command into Farhelm’s destructive clear

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

A host outage can turn a selected agent command into a clear when you press Enter after reconnecting.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q6`, log line 49, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1444-1475,1990-2016,3635-3648`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR An unavailable host can turn a selected agent command into
Farhelm’s destructive clear. Tab-complete the agent’s /clear over a queued prompt as in direct_agent/tests.rs:5260-5320.
Host unavailability keeps the view but makes it inert (session_pane.rs:564-581, terminal/set.rs:917-922,1426-31). The
editor anchor disappears. direct_agent/slash.rs:589-600,640-650 treats automatic layer closure like user dismissal and
forgets the pick. When the host returns with work still waiting (e.g. pending permission), the editor still says /clear.
Enter now bypasses the new protection because is_open is false and executes the built-in, deleting queued work instead
of sending the selected command. No edit, explicit dismissal or alternate choice occurred. Preserve a collision guard
through automatic closure and check a completed pick across unavailable/recovery with the queue held. A submitted prompt
can be substantial, and the agent row never warned of queue deletion.

Bucket highest.

Confidence confirmed by source.

possible_cover R-P8XKC GUI direct_agent/CONTRACT.md:170-176 runs exact closed-menu commands.

R-51AQN GUI direct_agent/INTERNALS.md:258-263,280-285 says the menu closes on inert, but also “The refusal ends when the
pick is shown again or the user edits, chooses another row or dismisses the menu.” No explicit acceptance or rationale
for forgetting an agent pick on involuntary closure. proposed_drop false. Verified GUI src/layers.rs:1130-1137 observes
anchor release and schedules closure. Reviewed direct_agent/view.rs:815-838,2940-2942,3650-3660 hides the anchor but
retains the view, and flush on return remains blocked by a pending ask (1350-59,1388-94). Completed agent pick
demonstrated by source of tests.rs:5175-5192,5272-5283.

R-P8XKC exact closed-menu clause at CONTRACT.md:177-181. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI
direct_agent/view.rs:827-846,2970-2975,3663-3693. Automatic anchor loss retains the draft. Returning calls flush, but a
continuing ask on a mid-turn-capable run prevents it (:1369-1378,1407-1411). After refocus, Enter with nonempty draft
can dispatch the built-in on a live ready surface despite that ask (:1455-1457,1465-1499,2006-2049).

R-51AQN INTERNALS.md:289-291,305-311,318-326 distinguishes closure from a user's dismissal. Distinct from slash:l11/q11
recovery of sent text or slash:l2/q15 noncanonical names. Confirmed queue-loss route, retain highest. proposed_drop
false.
