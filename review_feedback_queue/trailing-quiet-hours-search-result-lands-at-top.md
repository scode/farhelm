# Settings search results for the quiet-hours hour selects land at the top of Notifications

Reviewed commit: 2f2daf333b20abf81142966996691c4139d0cff6

## TLDR

Searching Settings for "night", "23:00", "Quiet hours start" or "Quiet hours end" and opening the result shows the
Notifications page scrolled to its very top, with focus back in the search field. The Start and End selects sit at the
bottom of the long ntfy card, so the user still has to find them.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### Settings search results for the quiet-hours Start/End hour selects land at the top of Notifications, not on the selects.

Reviewer record `c06/f1` (finding); location: crates/gui/farhelm-gui/src/settings/search.rs:503.

Reviewed commit: 2f2daf333b20abf81142966996691c4139d0cff6

The commit adds two search entries per hour select (crates/gui/farhelm-gui/src/settings/search.rs:502-513 at the tip,
ids `ntfy::QUIET_START_ID` and `ntfy::QUIET_END_ID`) with `Target::Top`. `SettingsDialog::search_target` maps
`Target::Top` to `None` (crates/gui/farhelm-gui/src/settings.rs:1129), and `open_search_target` then resets the page
scroll to the origin and focuses the search field (settings.rs:1211-1216). Part settings-and-preferences R-2KR14 says a
result "opens it and reveals its control, or the top of its section for a choice group or help entry". The Start/End
hour pickers are single focusable controls (each a `Select` with its own focus handle and the `Role::ComboBox`), the
first `Select`s in Settings outside the recipe editor, so they are not a choice group (the priority segments, a
`RadioGroup`, fit that exception; the Grace period radio group is the existing precedent for it). The quiet-hours switch
entry does reveal its switch (`Target::NtfySwitch(Switch::QuietHours)`), so a search for "quiet hours" works; the gap is
results that resolve to the hour entries: the commit's own search test pins "night" to the start select's entry and
"23:00" to the end select's (hour labels are only in the selects' words, search.rs:502-513; the extra words are at
search.rs:178-191). The search test added for them (crates/gui/farhelm-gui/src/settings/search/tests.rs, the quiet-hours
rows of `authored_help_and_radio_options_lead_to_their_settings`) checks only which entry id a query matches, not where
opening it lands. Verify by reading settings.rs:1201-1231 against search.rs:502-513. Fix: give the selects a target that
resolves to the select's focus handle (for example a `Target::NtfyQuietHour(Start|End)` that `NtfyAlerts` answers with
the select's control handle when the form is unlocked, as `search_focus` does for switches), or point those entries at
`Target::NtfySwitch(Switch::QuietHours)`, whose switch sits directly above the selects.

Reviewer's suggested bucket: other (a navigation shortfall in Settings search; nothing is lost or mis-set).

Confidence: confirmed (from source; not exercised in the app).

proposed_drop: none

possible_cover: none known
