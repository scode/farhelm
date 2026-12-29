# On Mac, Settings can close beneath its own tunnel question when an approval card had keyboard focus

Reviewed commit: e534f39ac5d74f08ca438145ba6a9daa364e93b5

## TLDR

A successful closing save can remove Settings from under the tunnel warning opened there. Cancel then leaves no Settings
dialog to return to.

## Details

Review settings-4/l12 at e534f39ac5d74f08ca438145ba6a9daa364e93b5 made this keyboard route available after
f76edf9e3395bd7a3848a71ee1ee9d5283e853e1 (pre-existing child check retained by 15cb208d8d0a210010c1269da05a4d7abaabf75d
and 65a90984e2df4c64f00ac571c172c563b14fbcd8).

Under crates/gui/farhelm-gui/src, settings/credential_tests.rs:199-253 establishes the overlapping credential
replacement and tunnel switch. With Terminal showing, Shift+Cmd+A focuses a pending card's Copy ID without leaving
Settings (main_view.rs:490-496, focus.rs:990-995, R-54J4H). Clicking the uncovered tunnel switch on Mac leaves that
focus in place (components/checkbox.rs:372-374, focus.rs:1644-1649,2440-2445, settings.rs:318, layers.rs:1233-1238).
settings.rs:1750-1775 opens a centered warning via terminal/tunnels.rs:1030-1064. layers.rs:1523,1582-1596 derives no
parent because focus is in the approval region, even though Settings opened the warning. The unanswered warning has
started no preference write. When the credential succeeds, settings/editing.rs:1127-1130,1622-1640 finds no interactive
child (layers.rs:2121-2129) and closes Settings, leaving the warning independent. Give the warning an explicit Settings
owner or track its layer on Settings. Check that Cancel after the save returns to Terminal with card focus before the
switch click. Provenance refinement after comparing commit dates. settings/voice_tests.rs:73-110 covers card focus over
Settings. Raising a warning changes only its stacking flag at layers.rs:2843-2852, leaving its parent unchanged.

Suggested bucket: other, narrow navigation regression with the question still answerable. Confidence: confirmed by
static source only.

Possible coverage: R-56SP9 explicitly keeps Settings open for a dialog it opened. R-2805S protects unrelated card
dialogs, but this question came from Settings.
