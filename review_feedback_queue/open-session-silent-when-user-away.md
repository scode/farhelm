# The open session never rings while Farhelm is in front, even when nobody is at the computer

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with one session gives the agent a task, leaves Farhelm in front and goes to the kitchen, expecting the waiting
bell. The agent asks a question. Nothing plays, because the open session stays silent while the window is active, and
the sound is not made up for later. The user comes back to an agent that has been waiting since. For someone who runs a
single session, the bell that is on by default never rings in this situation.

## Details

`StatusSounds::observe` makes the selected session quiet whenever the window is active
(`crates/gui/farhelm-gui/src/sounds/owner.rs:130`). `ticker::is_active` is GPUI's `is_window_active`
(`crates/gui/farhelm-gui/src/ticker.rs:385`), with no look at recent input. `choose`
(`crates/gui/farhelm-gui/src/sounds/rules.rs:266`) then skips that session's waiting, turn-finished and approval events,
and `observe` consumes them.

Phone alerts already make this distinction: R-46MDH says that window focus and having a session open do not count as
attention, only acting in it does. They are off until set up.

Fix: keep the open session quiet only when there was a key, click or scroll in the window recently, for example within
the last 30 seconds.

Confidence: confirmed from source, not run. Suggested bucket: `other`: common, but Settings says "No sound plays for the
session you're currently viewing", which a user away from the desk may not apply to themselves.

Possible cover: R-KTGQA (`CONTRACT/notifications-alerts.md`) specifies the behavior and gives no reason. The reason,
that the user is looking at it, appears only in a test's comment. Triage may decide that the rule stands.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
