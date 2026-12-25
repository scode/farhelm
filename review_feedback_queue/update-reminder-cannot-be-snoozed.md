# The update reminder animates every 15 minutes with no way to postpone it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An update installs itself in the morning and the user decides to restart in the evening, because agents are busy or
tunnels are open. For the rest of the day the version pill flashes and a red arrow bounces beside it every quarter of an
hour. Farhelm offers no way to say later, and looking at the menu does not stop it.

## Details

`INTERVAL` is 15 minutes and `RECENT` five (`crates/gui/farhelm-gui/src/update_readout/view/reminder.rs:15-16`).
`update_reminder` schedules the next one whenever none is due. Nothing records that the user opened the menu, and the
interval never grows. A reminder is held back only while the window is inactive or idle, or when the system's reduced
motion setting is on.

The menu holds only Restart to update and What's new (`crates/gui/farhelm-gui/src/update_readout/view.rs`,
`UpdateMenu`), and Settings, App has no choice for it. Turning automatic updates off does not affect an update that
already waits. The steady red pill remains visible in any case.

Fix: remind once when the update is ready and then at most daily, or stop after the user has opened the menu, or add an
item such as Remind me tomorrow.

Confidence: confirmed from source. How distracting the motion is was not observed.

Suggested bucket: `other`. It is common, but each instance is short.

Possible cover: R-EJ3YB and R-CRVYB specify the interval and give no reason for repeating it or for offering no way to
postpone it. R-8JGY2 says that updates are never forced.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
