# A refused Send from a gone session’s notice replaces the open chat’s persistent microphone error

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Trying to attach existing audio to a full chat removes the microphone recovery instructions for a separate failed
recording.

## Details

Review report dictation-1/l12 on b91b32f63b213dca56d4b8fb7ad05183be06f259

Pass 2 clarification. CONTRACT/voice-dictation.md:230-235 (R-EF4P7) lets the new refusal expire. It does not retire the
earlier failure. Under crates/gui/farhelm-gui/src, compare voice/controller.rs:620-624 (rejected before capture) with
638-648,1396-1421,1313-1318,1357-1364 (attempted opening fails with no audio, persistent). A failed continuation has
earlier audio at 925-935 and goes to keep at 1316 instead, per R-3J7J9 lines 346-347. For the persistent case, fill the
remaining attachment slots after the failure. voice/notice.rs:425-429,249-269 and voice/controller.rs:127-142 still
offer Send for an older recording from a gone session (R-3J7J9 lines 386-390). controller.rs:962-974,983-998,260 checks
admission without starting dictation. direct_agent/view.rs:8363-8373,8355-8358,8407-8413 returns Full including pending
uploads. The refusal at controller.rs:998 replaces the only persistent message with an eight-second one at 1368-1381.
This pre-existing refusal path conflicts with the new persistence guarantee. Preserve the earlier error and surface the
refusal separately.

Suggested bucket: other, uncommon loss of guidance with audio intact. Confidence: confirmed by source.

Possible cover: R-EF4P7 lines 234-235 covers expiry of a refusal itself, not a different microphone error.

Proposed drop: none
