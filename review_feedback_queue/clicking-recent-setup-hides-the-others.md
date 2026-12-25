# Clicking a recent setup in the launcher removes the different ones from the list

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The New dialog shows up to three recent setups. The user clicks one, by mistake or to see what it fills in, and the
setups with a different agent, model or folder disappear from the list at once. They cannot simply click the right one.
Reset choices clears the agent choices but keeps the folder or repository the click filled in, so the list can stay
short.

## Details

`recent_rows` (crates/gui/farhelm-gui/src/launcher/view/recents.rs:53) filters by the form's current agent, custom
agent, model, effort, explicitly chosen permission and destination (`recent_filter`, 40-49). `take_recent` (95) fills
exactly those, and `restore_selection` (crates/gui/farhelm-gui/src/launcher/draft.rs:681-710) marks the permission as
explicitly chosen. `matches_filter` (crates/gui/farhelm-gui/src/launcher/recents.rs:133) then drops every setup that
differs in any of them. A chosen repository keeps only that repository's setups.

`LaunchDraft::reset_choices` (draft.rs:1001) leaves the destination alone. The click also replaces a partly filled
form's agent choices, flags and wrapper prefix with no undo, which makes a wrong click costlier. The ways back are
typing `recent:`, which searches the unfiltered history, or closing and reopening New. Nothing on screen says so.

To verify, call `strip` before and after `take_recent` with setups for two agents.

A fix would not narrow by choices that came from a recent setup, for example by keeping the list as it was until the
user edits a choice by hand.

Confidence: confirmed from source. Bucket: `other`; three reviewers reported it, one as `high`, but nothing launches and
there are ways back. R-7Y3X4 keeps the row that filled the form marked and R-CHJ9S shows the group only with matches for
the current filter; neither accepts the others vanishing. The test `the_strip_shows_matching_setups_only` covers an
agent the user chose by hand. This finding came from the whole-product user-experience review and was read from source,
not run.
