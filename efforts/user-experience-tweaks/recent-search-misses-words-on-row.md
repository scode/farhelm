# Searching recent setups misses words the user can read on the row

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user looks for an earlier setup by typing what its row shows, and the launcher answers "No recent setup matches". Two
setups that differ only by effort or permission cannot be told apart by typing "recent:high" or "recent:yolo". A sandbox
setup is not found by its recipe's name. A row shown as "~~/src/app" is not found by "~~/src". "recent:codex widgets"
finds nothing although one row shows both words.

## Details

The rows under `recent:` are matched against one string made of the stored folder or repository, the agent's label and
the model, in that order (crates/gui/farhelm-gui/src/launcher/search.rs:843-850), plus a custom agent's name and ID. The
typed text must occur in that string as one piece. So:

The effort, permission, wrapper and environment words that `recent_choice` draws
(crates/gui/farhelm-gui/src/launcher/view/search/start.rs:484-560) are never compared.

A setup stored as `/home/me/src/app` is drawn through `abbreviate_home`
(crates/gui/farhelm-gui/src/session_list/row.rs:1082) as `~/src/app`, and the drawn spelling does not match. Saved
folders have the same mismatch (crates/gui/farhelm-gui/src/launcher/search.rs:823-830): `~/src` offers only to use or
browse that path. `compact_match` (start.rs:470) handles the display side only.

Two words match only if they are adjacent in the hidden order, which puts the folder first. The row puts the agent
first, so `widgets codex` works and `codex widgets` does not. Without the label the text becomes "Set session name:
codex widgets".

To verify, use `search` with one setup and the queries above. `recent_setups_match_their_place_agent_and_model` in
search_tests.rs pins that effort and permissions do not match, "so each row is one kind of choice"; that reason applies
to unlabelled text and not to `recent:`.

A fix would, at least under `recent:`, compare each typed word separately with the words the row shows, including the
shortened path.

Confidence: confirmed from source. Bucket: `other`; another single word from the path still finds the row. R-EYQVX says
that recent setups are searched and not by which words. The switcher's version of the path mismatch is queued as
`switcher-search-misses-home-abbreviation.md`; it is separate code. This finding came from the whole-product
user-experience review and was read from source, not run.
