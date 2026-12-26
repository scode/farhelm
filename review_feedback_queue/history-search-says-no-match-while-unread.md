# The recent setups beside the form vanish without a word when the host's history was not read

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When the chosen host is offline or reconnecting, or its launch history could not be read, the launcher's list of recent
setups beside the form simply has no Recent group. Nothing says why, and after a failed read nothing offers to ask
again. A user who normally starts from that list concludes that their setups are gone.

## Details

Bucket: `other`. Nothing is lost or launched, but the list is misleading in an ordinary situation.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. This is what remains of an
item about the launcher's search: the recorded decision covered only `recent:` and `folder:`, which now say that the
history is loading, failed or cannot be read. The list beside the form was reported in the same item and has no decision
yet.

`recent_rows` (crates/gui/farhelm-gui/src/launcher/view/recents.rs) returns nothing when there is no history, and no
line explains it. Templates in the same column do better: `start_rows`
(crates/gui/farhelm-gui/src/launcher/view/search/start.rs) passes on the reason when they cannot be listed. Setups that
ran in new sandboxes or containers come from a separate read and still show.

Waiting does not help after a failed read on a connected host. The history is read once per connection
(`follow_history`, crates/gui/farhelm-gui/src/launcher/view/history.rs), and the failure is only stored. Reopening New,
or a reconnect, asks again. Only a `recent:` search tells the user so.

Suggested fix: give the list a line for loading, failed and not connected, and the failed state a way to ask again. The
search already has the state to show: `host_history_state` and `environment_history_state` in the same history.rs.

R-CHJ9S shows the Recent group only when it has matches and does not speak of history that could not be read. R-0GZCQ
asks failed operations to surface.

One reviewer suggested `high` because the information is false in an ordinary situation; the other two suggested
`other`. Confidence: confirmed from source, not run.
