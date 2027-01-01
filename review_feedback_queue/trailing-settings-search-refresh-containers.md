# Searching Settings for “refresh containers” misses the new Refresh beside Containers not on this helm

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Users searching for the new Refresh button by its label or its help cannot find the container leftovers group that
contains it.

## Details

Review report recipes-2/l7 on 1c22e4615365b64b833b31c41207660812464b5b

CONTRACT/settings-and-preferences.md:88–96,465–475,491–502 (R-JTDBW, R-2KR14) covers label and help searches and directs
this group to scroll into view. CONTRACT/environments-containers.md:183–186 (R-DNXMR) adds the second Refresh.
crates/gui/farhelm-gui/src/settings/containers.rs:781–787,828–836 renders the fixed label and help. In
crates/gui/farhelm-gui/src/settings/search.rs:137–151 every term must occur within the entry. Lines 208,369–382 supply
only “podman”, section and group labels and prose from containers.rs:102–110. None contains “refresh”. Compare the terms
“refresh containers” against both entries. Share the tooltip with the existing Leftovers entry and check the result
reveals the group. The top button already lacked indexing before this commit. The new button and its group association
are the change.

Suggested bucket: other, discoverability only.

Confidence: confirmed by source for the missing result. The requirement interprets a permanent group action’s label and
hover help as searchable under R-JTDBW.

Possible cover: Discovery pass 2 checked settings-1/l7, credentials-1/l2 and commands-2/l2. Shared cause is separately
maintained static search metadata, with four independent omissions. Batch the fixes and query assertions, without
changing Entry::matches. The Hosts introduction needs a Top entry (settings.rs:2070–2075, settings/search.rs:287–317),
Topic needs extra help (settings/ntfy.rs:1473–1478, settings/search.rs:610–624), and SoundWaiting needs the static
blocked sentence without generated names (settings/choices.rs:551–554,911–916, settings/ntfy.rs:372–379,
settings/search.rs:126–134). None of those edits alone supplies the missing container group terms. R-2KR14 calls for
group reveal, so this does not require a separate button result or focus change.

Proposed drop: none.
