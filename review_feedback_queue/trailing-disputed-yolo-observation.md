# The summary card hides an actual YOLO observation along with disputed launch settings

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When launch records conflict, the card says checks may be off even if Farhelm separately saw the agent running without
checks.

## Details

Review report warnings-2/l8 on 81c7b6274560fb9d4d8b6f1bf25348109df5e3bf

crates/farhelm-helm/src/session_cache.rs:130-148 can retain screen_yolo while marking a row disputed. For example, a
numbered Rename with a positive footer reading can conflict with an older unnumbered terminal cache entry after
reconnect. crates/gui/farhelm-gui/src/session_list/summary.rs:313-318 returns before consulting either observation
source and row_marks.rs:375-386 supplies the same generic warning. CONTRACT/session-status-row.md:324-331,406-417
distinguishes independent evidence from launch facts. R-B7Q33 requires the question mark and R-PE5YE omits disputed
claims, but the conflict itself and a separate definite observation are different. Keep the question mark and
distinguish independent current-run evidence from uncertainty, or explicitly specify when evidence attribution is
impossible. row_marks_tests.rs:52-93 clears the dispute before setting the flag.

Synthesis: Specifically take a pre-upgrade cached Claude terminal and a restored supervisor record with different launch
settings for the same creation (R-6BT3F, R-86HKJ). After reconnect and a positive status reading, Rename before the
first successful listing replaces the old cache. manager.rs:3297-3339 reconciles even without an epoch change. The
numbered reply can itself carry the observation. Open the summary before the follow-up check. The warning loses the fact
that unrestricted access was observed. This requires a still-unnumbered cache, a reading on the reattached terminal and
a visible disputed push. No runtime confirmation. R-XK5ZE distinguishes the conflict alone from independent evidence.
Because the OR at session_cache.rs:146 also admits old-only evidence, preserve attribution when merging or describe an
observation on one of the launches, never infer the current mode from that OR. R-6BT3F accepts inaccurate restored
settings but does not address suppressing an observation.

Suggested bucket: other, the user still sees a warning and this is display only

Confidence: likely, the rules do not expressly address an independent observation beside a disputed command

Possible cover: none

Proposed drop: none
