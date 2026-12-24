# The test that claims to cover every Settings switch's saved field covers 6 of 18

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. If the switch that brings back Muse's or Antigravity's folder-trust hint, or
Antigravity's hook setup reminder, ever saved another agent's choice instead of its own, every test would still pass,
although one test says every switch is covered.

## Details

Bucket: `other`. A test gap behind an inaccurate claim; the shipped mapping is right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/settings/tests.rs:2165`.

each_switch_saves_its_own_preference_field_under_the_preferences_key (settings/tests.rs:2165) specifies 'for every
switch, in its section, a click sends PUT /api/preferences with only its field', but walks a hand-written table of six
choices (tests.rs:2169-2206), not Choice::ALL, which holds 18 (crates/gui/farhelm-gui/src/settings/choices.rs:196-215),
and nothing asserts what the table leaves out. Others are covered elsewhere: the four sounds
(each_sound_switch_saves_its_own_preference_field), Codex's hint (tests.rs:4047-4055), Claude's hint
(crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs:646-649), announcements
(crates/gui/farhelm-gui/src/settings/search/tests.rs:101-103), Grok's hook reminder (tests.rs:3839 on) and What's new
(App section tests). For ShowMuseTrustHint, ShowAntigravityTrustHint and ShowHookSetupHint(Antigravity) a search of
crates/ for the field names, element ids and variants finds only aggregate read checks and one pushed Antigravity value
(tests.rs:4066), no save. The aggregate read check (tests.rs:2413-2440) sets all six dismissals to one value at once, so
a swapped field in Choice::stored passes it too. The current mapping is right by reading (choices.rs:243-264, 270-292;
crates/gui/farhelm-gui/src/hook_setup.rs:91-103).

Verify: change choices.rs:257 to the Codex field and look for a test that would notice.

Fix: drive the write test from Choice::ALL with an exhaustive field table, and set one dismissal at a time in the read
test.

Confidence: confirmed from source; no test was run.
