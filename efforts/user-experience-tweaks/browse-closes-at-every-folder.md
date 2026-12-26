# The launcher's folder browser closes at every folder, so it cannot be walked through

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user on a new SSH host starts in the home folder and wants a project four levels down. They press Browse and choose
"work". Instead of opening that folder, the list disappears and Folder now names it. They have to go back up to the
button, press it, wait for the host, scroll down and choose the next folder, and so on for each level. "Parent" also
just closes the list, which leaves a folder in the field that the user almost never wants. People expect a folder
browser to open the folder they press.

## Details

`take_browsed` (crates/gui/farhelm-gui/src/launcher/view/browse.rs:133-139) resets the browse state and puts the chosen
path in Folder. `browse_choice` (line 262) gives "Use", "Parent" and every child row that same action. The module
documentation states the behavior: nothing descends, so going deeper means browsing again (lines 11-15). It describes it
as carried over from before and gives no user reason. The launcher's browse tests pin that the listing closes.

A fix lets "Parent" and the child rows open that folder and keep the list, while "Use" picks the folder and closes it.
One request per level still satisfies R-BMT37, which asks for one bounded directory level per request. An empty folder
should also say that it has no subfolders; now it shows only "Use" and "Parent".

Keyboard focus belongs in the same fix. After a row is taken, the focused row is gone and `take_browsed` names no new
target, so the general recovery picks the closest remaining control (R-KR9GC). Because the list is at the end of the
form, that is probably a control near the bottom and could be Launch. This last part is inferred from the layout and was
not observed. When the list closes, focus should return to Folder or Browse.

`browse-result-hidden-below-form.md` covers where the list appears and the missing progress. The two multiply each
other, since the whole round is repeated at every level, and one change can solve both.

Confidence: confirmed from source, except for the focus target. Suggested bucket: high, because it is a moderate
obstacle that every user meets on the first launch on a host with no recent folders. It could be other, since the path
can be typed.

This entry came from the whole-product user-experience review.
