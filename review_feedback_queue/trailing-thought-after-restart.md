# Reattaching after Restart can move an open thought to a different drawer

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

Reconnecting after Restart can open a different thought and collapse the one you were reading.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r37`, log line 98, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:403-409,504-509`

TLDR After Restart, opening a thought in the new conversation and reconnecting can leave a different thought open
instead, even while the new turn is fully preserved.

Details in crates/gui/farhelm-gui/src/direct_agent/transcript.rs:257-271,283-285 rebuild preserves folds but starts
fresh thought counters. :403-409,523-525 index a thought by turn number and ordinal. The new Restart boundary :504-509
resets last_turn and turn without separating the counts for earlier runs. :812-818,824-844 read and change the drawer by
this key.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 supervisor service/core/direct_agents.rs:1749-1777 and
CONTRACT/sessions-restart.md R-TK73X:251-254 keep prior transcript when resuming. Supervisor
direct_agent/acp.rs:459,1584-1585 restarts at turn 1, :2025 emits thoughts. With one earlier turn-1 thought and two
distinct current turn-1 thoughts, the current first gets ordinal 1. As more output arrives, direct_agent/transcript.rs
(supervisor):435-449 can omit only the earlier run's turn while retaining the full current turn at reattach. Current
ordinals become 0 and 1, so the second thought inherits the first's open state (GUI transcript.rs:819-825,831-851).

R-W4Y0S GUI INTERNALS.md:129-132 (tip :159-162) requires “a snapshot's rebuild carries it over, so the defaults never
undo a choice.” Use stable per-run identities plus per-turn ordinals, and check a suffix rebuild after a resume with
repeated turn numbers. Simply resetting the counter would alias the two runs while both still show.

Bucket other. Confirmed source only for a resumed transcript and a surviving view. Existing ordinal mechanism, missed by
revised restart handling. No lost work or disclosure claimed.

possible_cover none, distinct from tool ID reuse and a thought whose own turn start is cut. proposed_drop false.
Attribution check: the two numbered-turn case already existed in parent 002ce5d86db1965e902ad4f68eaa96cd4bb50438 GUI
transcript.rs:199-229,296-297,367-376,400-401. This is a remaining gap in the changed run-boundary handling, not a
regression in numbered-turn behavior.

At tip acp.rs:2011-2026 two thought blocks separated by an assistant message are distinct GUI items
(transcript.rs:389-411). The user can open the current drawer after Restart, so only the subsequent ordinary reattach
needs the same view.
