# The launcher offers no way to use a word as the session name when it also matches something else

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher's examples say that plain words name the session. A user who has worked in ~/git/website types "website" as
the name. The list offers the saved folder and earlier setups and has no "Set session name" row. Enter changes the
folder or replaces the whole form with an old setup. The way out is typing "name:website", which the launcher does not
mention.

## Details

`search` adds the name row for unlabelled text only when nothing else matched
(crates/gui/farhelm-gui/src/launcher/search.rs:868-869). Folders, recent setups, agents and models all match by
containing the text, so a short name often matches something. The examples under the empty box include "fix login bug
names the session" and not `name:` (crates/gui/farhelm-gui/src/launcher/view/search.rs:936-944). The user guide does
describe `name:` for this case, and the Session name field in the form is the other route.

To verify, call `search` with a saved folder `/home/me/git/website` and the query `website`.

A fix would always add "Set session name" as the last row for unlabelled text, or use `name:` in the example.

Confidence: confirmed from source. Bucket: `other`; the highlighted row is visible before Enter and the form can be
corrected. R-CZ78B offers the row for unmatched text and does not accept its absence as a dead end. The settled
`trailing-launcher-search-farhelm-picks-antigravity.md` noted the same missing row for "farhelm" only. This finding came
from the whole-product user-experience review and was read from source, not run.
