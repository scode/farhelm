# The launcher's Recent list leaves out setups from other folders and does not say more exist

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens New while looking at project A and wants yesterday's setup from project B. The list headed "Recent" does
not have it, and nothing says that only setups for the current folder count. In another folder the three places can be
taken by setups for unrelated GitHub repositories or sandboxes, so the folder's own are missing. In a narrow window
there is no list at all. All setups can be found by typing "recent:", which the launcher never mentions.

## Details

`ranked` (crates/gui/farhelm-gui/src/launcher/recents.rs:157-201) keeps, for a folder draft, the entries of that folder
and also every entry with a repository or a new environment (177-182). `strip` cuts the result to three
(recents.rs:204-211). The column is drawn only when the window is wide enough (`command_pane_fits`,
crates/gui/farhelm-gui/src/launcher/view/search.rs). The examples under the command box are `claude`, `host:`, `gh:`,
`tl:` and a session name (crates/gui/farhelm-gui/src/launcher/view/search.rs:936-944); `recent:` is missing, and the
list has no row leading to the rest.

To verify, build a history with one folder's setup used once and three repository setups used twice, and call `strip`
for that folder: the folder's own setup is not returned.

A fix would put the current folder's setups first, add a last row such as "More recent setups" that opens `recent:`, and
add `recent:` to the examples.

Confidence: confirmed from source; how often it happens depends on the user's history. Bucket: `other`; the setups can
be found by typing a project or agent name. R-7Y3X4 allows up to three setups, R-CHJ9S shows the group only with
matches, and R-W091R says `recent:` reaches setups in a narrow window. None accepts leaving that unsaid. A code comment
explains admitting repository setups but not that they outrank the folder's own. This finding came from the
whole-product user-experience review and was read from source, not run.
