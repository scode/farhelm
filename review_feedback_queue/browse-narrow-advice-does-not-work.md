# Browse says to narrow the path, but a partial folder name is refused as missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps 300 projects in one folder and browses it to find "website". The list is alphabetical and stops after 200
folders, before the letter w. It says "More folders exist. Narrow the path and browse again." The user types the first
letters of the name, browses again and is told that the folder does not exist. The advice cannot work, because Browse
accepts only complete paths of existing folders. The user has to know the full name, which is what they opened Browse to
find out. In a folder with thousands of files, the list can be missing any of its folders, or be empty, with the same
advice.

## Details

The sentence is at crates/gui/farhelm-gui/src/launcher/view/browse.rs:242-245. On the host, `browse_directory_blocking`
(crates/farhelm-supervisor/src/service/core.rs:6401) reads at most 1,024 entries (`DIRECTORY_BROWSE_SCAN_CAP`, line
152), counting files as well as folders, in the order the filesystem returns them. `select_directory_browse_children`
(line 6519) then sorts what was read and keeps 200 (`DIRECTORY_BROWSE_CAP`, line 145). `ensure_browse_cwd_usable` (line
6571) refuses a path that is not an existing directory, and nothing in the request can carry a filter.

So beyond 200 folders the end of the alphabet is missing. Beyond 1,024 entries the missing folders are arbitrary, and
"More folders exist" may not even be true. The test `directory_browse_bounds_file_heavy_scans` in the same file pins an
empty list that is marked as cut off.

A good fix treats a last path part that does not exist as a filter on its parent folder, applied before the 200 limit.
The same request would supply the completion described in `folder-field-never-completes-paths.md`. Plain files should
not use up the scan limit so quickly. At the least, the text should say that the full folder name has to be typed, and
should distinguish "only the first 200 folders are shown" from "this folder has too many entries to list".

R-BMT37 asks for one bounded directory level per request. It explains the limits and does not mention the advice.

Confidence: confirmed from source; not run. Suggested bucket: other, because it needs a large folder and the full path
can still be typed.

This entry came from the whole-product user-experience review.
