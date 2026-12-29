# A local tunnel error can appear beside a stale instruction to retry a busy recipe save

Reviewed commit: f2a010120c22efe71f3290db85f5e2f4c8cbdc7c

## TLDR

If Save was blocked by a build, a later Save with an invalid tunnel can still blame another save and say to try again.
That advice persists even after correcting the port.

## Details

Review misc-7/l6 at f2a010120c22efe71f3290db85f5e2f4c8cbdc7c rewrote this local refusal path, retaining the stale line
from the original local validation flow at cee227c9ed22478ae59aa550e13386db591b5ecf.

Source only. Paths under crates/gui/farhelm-gui/src/. settings/recipe_editor_tests.rs:749-769 demonstrates the shipped
build, Edit, Save sequence that leaves the editor editable and records a busy refusal. settings/recipes/build.rs:440
uses the same recipe key. After the build settles, adding an empty tunnel and saving reaches
settings/recipes/editor.rs:632-646, which sets the new error and returns before started at :700-716. The footer at
:894-922 independently renders both the new error and the previous busy reason. Editing hides only the draft-bound error
(:535-539). settings/refused.rs:13-17 says the line explains only the latest refused press. Clear the previous Save
refusal via Refused::clear(SAVE) on local failure. Check the existing busy-build scenario followed by a blank tunnel
Save, verifying the field alert alone remains and no write goes out.

Suggested bucket: other, an uncommon misleading retry message. Confidence: confirmed from source, not executed.

Possible coverage: settings/refused.rs:13-17 explains retaining a past-tense message after the blocker finishes, but
explicitly ends that lifetime on another refused press. R-NFHE1 governs wording only.
