# `recent:` and `folder:` say nothing matches when the host's history has not been read

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Searching the launcher for an earlier setup or folder can answer 'No recent setup matches' or 'No folder matches' while
Farhelm is still loading the history, failed to load it, or cannot read it because the host is suspended. The user is
told the setup does not exist when it may.

## Details

Bucket: `other`. Only the words are wrong. Nothing is lost or launched.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-1/f5`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-PZ31S lists 'a pending model or template list' among the live reasons and says nothing
about history.

Location: `crates/gui/farhelm-gui/src/launcher/search.rs:975`

empty_message returns those fixed warnings for Scope::Folder and Scope::Recent
(crates/gui/farhelm-gui/src/launcher/search.rs:975-976). Inputs carries a pending flag for the catalog and a state for
repositories, so `model:` says 'Loading models…' and `gh:` says loading or "Couldn't load recent repositories", but only
an Option for the launch history. launch_history is None while the read is out, after it failed, and while the host is
not connected (view/history.rs, history_key and launch_history). The failure is stored in history.failed and used only
for New's folder default; send_history_read shows nothing, and follow_environment_history drops an error entirely. On a
suspended host the empty pane still offers retained repository setups (command_pane_history) while `recent:` for the
same setup says none matches.

Why wrong: R-PZ31S promises a live reason and lists a pending list among them; its detail names only model and template
lists, so the history case is unspecified rather than accepted. R-0GZCQ asks failed operations to surface, and no
exception rule for this read was found. view/history.rs documents the silent failure for the folder list, but a code
comment is not a rule.

How to verify: open New, leave GET /api/launch-history unanswered or answer 500, type `recent:x`. Source analysis only.

Fix: pass the history read's state into Inputs and word loading, failed and not-connected as `gh:` does.

Confidence: confirmed in source.

Possible cover: search_tests.rs no_history_offers_no_history_rows (1341) pins 'No folder matches' when there is no
history ('none yet, or none for this host'); its stated reason is about not offering stale rows, not about the words.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. Three reviewers reported
the search answers described above, and two of them the same silence in a second place: the list of recent setups beside
the form.

When the chosen host is offline or reconnecting, or its history could not be read, that list simply has no Recent group.
`recent_rows` (crates/gui/farhelm-gui/src/launcher/view/recents.rs:53) returns nothing when there is no history, and no
line explains it. A user who normally starts from that list concludes that their setups are gone. Templates in the same
column do better: `start_rows` (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:74-90) passes on the reason
when they cannot be listed. Setups that ran in new sandboxes or containers come from a separate read and still show.

Waiting does not help after a failed read on a connected host. The history is read once per connection
(`follow_history`, crates/gui/farhelm-gui/src/launcher/view/history.rs:110), and the failure is only stored (line 215).
Reopening New, or a reconnect, asks again. Nothing tells the user so.

The fix proposed above, passing the history read's state on, should also give the side list a line for loading, failed
and not connected, and the failed state a way to ask again. The recorded completion criteria mention only the search.
R-CHJ9S shows the Recent group only when it has matches and does not speak of history that could not be read.

One reviewer suggested `high` because the information is false in an ordinary situation; the other two suggested
`other`. Confidence: confirmed from source, not run.
