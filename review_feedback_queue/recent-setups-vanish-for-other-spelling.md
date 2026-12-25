# Recent setups for a folder disappear when the folder is spelled differently from its last use

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The launcher's side column should offer earlier setups for the folder in the form. If the same folder was used once as
\~/project and later under its full path, typing \~/project again leaves the column without any setup for that folder.
Clicking the older setup makes it vanish from the list instead of staying marked.

## Details

Bucket: `other`. Suggestions go missing, but typed search still finds the setups and nothing launches in the wrong
place.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-3/l5`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-WJ053's 'no aliases are guessed' concerns legacy rows without a canonical path; these
rows have one.

Location: `crates/gui/farhelm-gui/src/launcher/recents.rs:94`

The strip keeps a plain-folder launch only when its canonical path equals canonical_destination(draft folder)
(recents.rs:177-181). canonical_destination looks the draft's text up only among the saved folders' display_cwd
(recents.rs:94-100) and otherwise uses the text itself. The helm keeps one row per canonical folder and replaces
display_cwd with each newer create's spelling (crates/farhelm-helm/src/store.rs:155-180, called at 11085), for every
ordinary folder create, agent creates and command launches included (crates/farhelm-helm/src/sessions.rs:2316). So after
a newer create as /home/me/project, '\~/project' resolves to nothing, compares as the literal '\~/project', and equals
no launch's canonical path. The launch rows themselves still hold the pair cwd '\~/project' and canonical_cwd
'/home/me/project', which the lookup does not consult.

Routes in shipped code: (1) launch in \~/project; later press New beside an open session in that folder, which prefills
the session's expanded path (entry.rs:635-648; expansion noted at sessions.rs:2180), and launch; then type \~/project in
Folder. (2) With the older launch's choices differing from the newer's, its row shows \~/project; clicking it fills that
spelling (view/recents.rs:120, draft.rs:1192-1198) and the refiltered strip drops the row just taken. R-7Y3X4
(CONTRACT/launcher-composer.md:253) says 'The row that filled the form remains marked'. (3) With no session open, New
starts from the newest launch's own spelling (recents.rs:286); an agent's later create in that folder under its full
path changes only the saved folder's spelling. A symlinked path behaves the same way. The typed recent: search is
unaffected.

The test aliases_group_by_canonical_folder (recents_tests.rs:259-280) says 'the draft's spelling finds them through the
history's folders' but looks up only the spelling the folder row holds, never the other one, so it does not see this.

Verify: from source, strip() with launches ('\~/w', canonical /home/me/w) and ('/home/me/w', same canonical), a folder
row displaying /home/me/w, and a draft of '\~/w' keeps neither. Not executed.

Fix: when no saved folder has the spelling, resolve it through the newest launch whose cwd is that text and which has a
canonical_cwd; add the reverse case to the test.

Confidence: confirmed from source.

Possible cover: R-WJ053 says no aliases are guessed, but only for legacy rows without a canonical path; these rows have
one. None known otherwise.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The setups also
disappear for a spelling that was never used before, which the fix proposed above does not reach.

A user last launched in `/home/me/src/app`, picked from the folder browser or filled in from the open session. Today
they type `~/src/app`, or the same path with a trailing slash, into Folder. The form accepts it without a warning, and
the list beside it has none of the setups used there. No launch and no saved folder has that text, so looking it up
among recorded spellings finds nothing either.

The launcher already knows the answer. Its folder check asks the host and keeps the resolved path of a usable folder
(`FolderCheck` and `current_folder_check`, crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:97-99 and 196). The
checkout code compares by it (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:881). `canonical_destination`
(crates/gui/farhelm-gui/src/launcher/recents.rs:94) does not.

A fix that covers both cases would use the folder check's resolved path when there is one, and the recorded spellings
until it arrives. Confidence: confirmed from source, not run. The bucket stays `other`; typing `recent:` still finds the
setups.
