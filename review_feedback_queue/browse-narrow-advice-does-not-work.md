# Browse cannot find a folder beyond its limits

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps 300 projects in one folder and browses it to find "website". The list is alphabetical and stops after 200
folders, before the letter w. It says that only part of the folder was checked or shown and that the full path can be
typed. Typing the first letters and browsing again is refused, because Browse accepts only complete paths of existing
folders. The user has to know the full name, which is what they opened Browse to find out. In a folder with thousands of
files, the list can be missing any of its folders, or be empty, with the same message.

## Details

On the host, `browse_directory_blocking` (crates/farhelm-supervisor/src/service/core.rs) reads at most 1,024 entries
(`DIRECTORY_BROWSE_SCAN_CAP`), counting files as well as folders, in the order the filesystem returns them.
`select_directory_browse_children` then sorts what was read, with folders whose names start with a dot last, and keeps
200 (`DIRECTORY_BROWSE_CAP`). `ensure_browse_cwd_usable` refuses a path that is not an existing directory, and nothing
in the request can carry a filter.

So beyond 200 folders the end of the alphabet is missing. Beyond 1,024 entries the missing folders are arbitrary. The
test `directory_browse_bounds_file_heavy_scans` in the same file pins an empty list that is marked as cut off.

A good fix treats a last path part that does not exist as a filter on its parent folder, applied before the 200 limit.
The same request would supply the completion described in `folder-field-never-completes-paths.md`. Plain files should
not use up the scan limit so quickly. At the least, the text should distinguish "only the first 200 folders are shown"
from "this folder has too many entries to list".

R-BMT37 asks for one bounded directory level per request and explains the limits.

Confidence: confirmed from source; not run. Suggested bucket: other, because it needs a large folder and the full path
can still be typed.

This entry came from the whole-product user-experience review.
