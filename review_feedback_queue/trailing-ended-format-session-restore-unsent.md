# An ended format 12 session can restore an unsent model as a next-turn pick

Reviewed commit: 49244895ddca5a38a3512907ee7ce226ae77c8e8

## TLDR

After an upgrade a closed Codex chat can show a model selection that never took effect and cannot be sent.

## Details

Review codex-14/l5 at 49244895ddca5a38a3512907ee7ce226ae77c8e8

Under crates/farhelm-supervisor/src/direct_agent/, the format 12 writer in #7058 codex/settings.rs:614–616 cleared only
sent, preserving an idle pending pick through exit. Its immediate successor #7061 corrected live withdrawal but
codex.rs:1428–1439 only cleans ended format 11 checkpoints. runtime.rs:981–983 passes ended, :1588–1591 ignores repeated
exit. Thus codex.rs:1500–1507 and codex/settings.rs:867–877 expose NextStart in the restored snapshot, contrary to
R-A6JEC. See also crates/gui/farhelm-gui/src/direct_agent/slash.rs:352–353. Check the original writer’s pending field
against the current restore path. Withdraw outstanding picks on any ended or failed restore regardless of format. This
concerns builds between adjacent commits, with no claim of a stable release between them.

Suggested bucket: other, narrow cross-build display defect. Confidence: confirmed by source inspection only.

Possible coverage: Same defect as codex-15 l1. Consolidate under e7a81f736a0924fe5b63effa16f9b2b310940eee (#7061), which
introduced the visible unqualified pick and incomplete restore cleanup. #7058 supplied the format 12 writer. Confirmed
strip path at crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:1257–1267.

### Related report from codex-15/l1

On upgrade, an exited Codex chat can show a model the agent never used, without a pending label.

Review codex-15/l1 at e7a81f736a0924fe5b63effa16f9b2b310940eee

Synthesis adds the writer and test evidence. In the parent revision,
crates/farhelm-supervisor/src/direct_agent/runtime.rs:1586-1593 marks an exit dirty and lines 6513-6520 checkpoint dirty
cores on the timer. checkpoint.rs:432 writes format 12. The agent host survives the exit (R-W8GJX). The range-end
regression test runtime/tests/codex.rs:1182-1209 forces format 11 for both cases at line 1200. The range-end strip takes
the pending pair at crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:1257-1267 and slash.rs:353. This
concerns prior builds writing format 12 before the fix, without assuming a stable release shipped those builds. The
parent of this commit writes format 12. Its codex/settings.rs:614 abandoned sent alone at exit, leaving a pending pick
in the serialized settings. At range end crates/farhelm-supervisor/src/direct_agent/runtime.rs:981-983 passes ended to
codex.rs:1428-1447 but only format 11 clears picks. runtime.rs:1587-1591 ignores a repeated exit. codex.rs:1507 and
codex/settings.rs:866-889 therefore advertise NextStart indefinitely. crates/gui/farhelm-gui/src/direct_agent/slash.rs
Selection::from_meta removes the qualifier while idle, replacing the final model with the unsent one under R-QHC43.
R-A6JEC requires withdrawal on exit. Move the exit/failure cleanup ahead of the format guard. Extend
an_ended_legacy_session_withdraws_its_pick to adopt an exited format 12 body with pending set.

Suggested bucket: other, display error confined to older saved sessions. Confidence: confirmed by source only.

Possible coverage: Discovery cross-check confirmed codex-14/l5 covers the same defect. Consolidate once here under
#7061, which changed restore and unqualified display.
