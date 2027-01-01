# A missing retained choice shadows available prefix matches and becomes a Home destination

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When a saved option disappears, typing can jump to the unavailable placeholder instead of the first usable matching
choice. Home can land there too.

## Details

Review report menus-1/f1 on a13308fc7a0988d0df44904a6786e03eeee5252b (typeahead),
58af69be1fae25c24cb9b54e1c6fcd7053c56b5d (Home)

Under crates/gui/farhelm-gui/src/, settings/named_credentials.rs:252–283 retains a missing name with an unavailable
suffix. components/select.rs:385–396 inserts it first with the default availability. Lines 726–744 and 785–806 skip only
explicitly unavailable rows. With a missing name beginning N, typing N highlights it before None. Enter then closes
without changing the choice (843–868). R-CNNSD explicitly calls this an unavailable choice. templates/editor/rows.rs:881
also retains a missing host. R-PNDBS and R-D7J94 require skipping unavailable options. Trace both the label matcher and
tab stops. Distinguish unavailable retained values from valid custom values such as settings/choices.rs:121–154.
Preserve their display and make unavailable placeholders ineligible for search and navigation.

Suggested bucket: other, extra navigation needed to repair a missing choice. Confidence: confirmed by source.

Synthesis: templates-1/l2 confirms another caller. launcher/destination_rows.rs:150–166,301–320 retains a saved name
alongside a disabled empty-catalog explanation. Navigation and matching see the saved name as the only enabled option.
Here reselection is observable (lines 63–71), unlike the credential case. A caller-specific unavailable state must also
respect R-JWW47’s single-row requirement for empty recipes. Keep the credential case even if the recipe-specific issue
is fixed.

Additional shipped case: settings/voice.rs:286–329 retains “Saved microphone unavailable” with on_pick, so a fresh S can
match that row ahead of System Default and Enter sends the missing UID to save_choice rather than simply closing. The
assertion about no change above concerns named credentials. Check this caller when distinguishing valid reselections
from missing options.

The microphone consequence extends through settings/voice.rs:82–97, settings.rs:1761–1787 and drafts.rs:157–164,211–222.
A reselected UID still counts as an edit, so an idle preferences operation can submit that same missing UID instead of
clearing the pin. The default's literal label is at voice/overlay.rs:993. No claim that the helm changes the saved value
or that audio is lost.

Possible cover: templates-1/l2 for empty recipes only, existing retained opening behavior at
components/tests/select.rs:680–699 does not require typed matches or Home to target unavailable rows.

Proposed drop: none
