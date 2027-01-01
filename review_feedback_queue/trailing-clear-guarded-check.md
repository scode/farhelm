# A discarded Guarded mode check leaves Claude Clear pending until timeout

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When the host reports that the mode check after Clear never reached Claude, the pane can keep waiting and collecting
messages for a minute before reporting failure.

## Details

Review report launch-2/l13 on 181c18e1fa24a35425e53e3208daa1de0a754f12

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:1651–1654 (R-650Q4) requires a clear whose setup step is
lost to broken stdin to end there. R-ACCKR at :3723–3731 covers held messages, and R-3CZP5 at :2752–2756 requires
Guarded verification. claude/clear.rs:324–335 stages Auto as Protocol and enters CheckingAuto for 60 seconds.
runtime.rs:3631–3637,3441–3458,3488–3499 deliver live and inherited discards to lost at :3517–3542. The generic warning
appears but the phase is Ready, and claude/runtime.rs:155–169 handles NewConversation and ignores Protocol. With stdout
still open, claude/queue.rs:60–84 can keep queueing messages until claude/mod.rs:224–232 fails the mode check. Compare a
host discard with an explicit negative mode receipt. Identify the discarded setup write specifically, settle Guarded
failure and return waiters immediately without mistaking unrelated protocol writes for Auto. Follow-up source check
narrows the remedy. claude/runtime.rs:227–235 keeps Ready throughout this stage and runtime.rs:2638–2650 blocks only
unnamed Clear. driver.rs:667–676 prohibits outbound writes in this callback. Preserve that limit when settling the loss,
instead of invoking a mode-conflict path that stages an interrupt.

Suggested bucket: other, a bounded unnecessary wait and delayed recovery on a broken input stream.

Confidence: confirmed by source for host-reported discard with output remaining open. No runtime observation.

Possible cover: R-BWGME at CONTRACT.md:3022–3024 discusses nonfailure under the ACP heading. R-650Q4 independently
requires immediate settlement.

Proposed drop: none
