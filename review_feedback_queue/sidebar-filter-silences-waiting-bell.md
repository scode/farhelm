# A sidebar filter turns off the waiting bell for every session it hides

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user clicks Running, or one host in the rail, and then turns to another window. An agent asks a question. The
Session waiting bell is on, but nothing plays, because sessions the filter hides make no status sound. Under Running or
Idle this happens to every session: the moment it starts waiting it no longer matches, so its row leaves the list and no
bell rings. The user finds the stalled agent only when they next choose All or Waiting.

Settings says the switch plays a bell when a session starts waiting, and its only stated exception is the session being
viewed. The bell therefore looks broken, or the user trusts a silence that means nothing.

## Details

`StatusSounds::observe` (`crates/gui/farhelm-gui/src/sounds/owner.rs:134`) builds the statuses from
`collections.ordered::<SessionRow>()`, which is the list the sidebar's current query selects. `SoundRules::events`
(`crates/gui/farhelm-gui/src/sounds/rules.rs:230`) walks only the sessions in that listing, so a session that left it
raises nothing. The helm's filter compares the effective status exactly (`SessionFilter::matches` in
`crates/farhelm-helm/src/store.rs`), so a waiting session matches neither Running nor Idle. Choosing All again moves the
view number (`owner.rs:160`), and the wait is then recorded without a sound. Turn finished has the same gap: under any
one of the Running, Waiting and Idle filters the rules can never see a session go from running to idle.

The words in the app are `SOUNDS_HELP` (`crates/gui/farhelm-gui/src/settings.rs:229`) and the switch's tooltip
(`crates/gui/farhelm-gui/src/settings/choices.rs`, `Choice::SoundWaiting`). Only the website mentions the filters
(`website/src/content/docs/docs/using/session-list.mdx`, "Sounds when an agent needs you"). The filters are not saved,
so the gap lasts while one is on.

To verify, extend the owner test `a_view_change_records_the_new_views_statuses_silently`: choose Running, answer the
query, then push a listing without the session that began to wait, and see that nothing plays.

Fix: judge the waiting and turn-finished sounds over all sessions, as approval requests already are. That needs the helm
to push the statuses the query hides. At the least, the Sounds card should say that sessions hidden by the sidebar's
filters make no sound.

Confidence: confirmed from source, not run. Suggested bucket: `high`, because an ordinary use of the list defeats an
alert that is on by default. `other` is defensible, since the website documents it.

Possible cover: R-J5VZS (`CONTRACT/notifications-alerts.md`) specifies that status sounds follow the host selector and
filters. Its detail gives no reason and does not call the missed bell accepted. R-2KP80 exempts only approval requests.
`filter-change-waits-for-slow-commands.md`, which the plan `host-commands-do-not-wait` fixed, was about sounds muted
while a filter change is unanswered, a different cause.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
