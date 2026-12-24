# Spec rules disagree on whether a setting may show or apply before it is stored

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No user harm today. The spec says in one place that no screen may show a value ahead of what is stored, and in another
describes undoing a setting that already took effect everywhere. Someone changing Settings later could follow the wrong
one and make an unsaved choice take effect.

## Details

Bucket: `other`. Contradictory spec text with no user-visible effect today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-settings-core-1/f3`, `gui-list-nav-4/l3`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-KBJZH describes the same queue for a group's collapse only. It does not add the rail's
expansion to the exceptions.

Location: `crates/gui/farhelm-gui/src/store/CONTRACT.md:106`.

The same three exception rules (R-51HMW, R-H800G, R-898GY) are also contradicted by the host rail's expansion and the
queued sidebar preferences; one wording fix should cover all of these controls.

R-51HMW (store/CONTRACT.md:106 and its detail at :268) says that besides the sidebar width and the terminal text size
'no view keeps a copy of a value ahead of the store'; R-898GY (crates/farhelm-helm/src/ui_channel/CONTRACT.md:211) names
the same two exceptions. Settings' switches, Appearance, the link choice and the idle picker all show the pressed value
while its save is out, on purpose and under test: settings/tests.rs:2242 ('the pending value shows while the save is in
flight'), and the appearance, link choice and idle picker tests. Nothing outside the dialog was found that reads that
pending value, so the shipped behavior is sound. CONTRACT/settings-and-preferences.md then goes the other way: R-MX3GK
says a failed save of quick-launch naming, terminal frame colors and terminal link clicks 'also reverts the shared
(app-wide) choice. Mounted terminals and later actions cannot keep using a failed save', and R-P8E54 speaks of a
trust-hint choice 'copied by a reopened Settings dialog or another mounted hint'. Both presuppose an app-wide unsaved
copy that R-898GY and R-H800G forbid and that settings/INTERNALS.md R-8WHZV denies ('The hint band follows only the
stored dismissal, never a pending one'). R-GP73S's reason, 'for the host confirmation choices and opt-out-on there is no
optimistic copy', implies its other settings have one.

Verify by reading these rules side by side.

Fix: name a control's own pending value during its save as another case in R-51HMW, R-H800G and R-898GY, and restate
R-MX3GK and R-P8E54 as 'an unsaved choice never applies outside its control'.

Confidence: confirmed for the texts and the code; that R-MX3GK and R-P8E54 were carried over from an earlier interface
is a guess.

Second route, merged when recorded: The spec allows two settings to show before they are saved, but the rail's expansion
does too

Location: `crates/gui/farhelm-gui/src/session_list/host_rail/expansion.rs:92`

R-898GY (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`) says "the GUI needs no optimistic updates, with two
exceptions held in the GUI", the sidebar's width and the terminal text size. R-51HMW
(`crates/gui/farhelm-gui/src/store/CONTRACT.md`) says "No other view keeps such a copy" and that one shared mechanism
waits for a third such value. R-H800G names the same two values. The code: `Expansion::shown` returns the queued or
in-flight choice before the stored one through the shared `QueuedPreference::shown`
(`crates/gui/farhelm-gui/src/session_list/queued_preference.rs:77-83`), whose module docs say the list's order, Compact
and the rail's expansion all work this way. The test `expanding_writes_the_preference_and_shows_the_choice_in_flight`
(`host_rail/expansion/tests.rs`) requires it and is cited by R-2G9MF, though that rule's text does not mention it.
R-WTXW1 says a failed expansion save "falls back to the saved value", which implies an earlier display. R-KBJZH
(`crates/gui/farhelm-gui/src/session_list/INTERNALS.md`) describes the same queue for a group's collapse, so the
contradiction is wider than the rail.

Verify: compare the three rules with `queued_preference.rs`.

Fix: add the queued preferences to the exceptions in R-898GY, R-51HMW, R-H800G and the sentence in R-Z9VG6.

Reviewer's suggested bucket: other; spec text against deliberate, tested behavior, with no harm to a user today.

Confidence: confirmed for the contradiction; that the spec is the side to change is my judgment.

Possible cover: R-KBJZH for group collapse only. The module docs of `queued_preference.rs` cite
`docs/gpui/parity/sidebar-and-session-view.md`, which I did not read.
