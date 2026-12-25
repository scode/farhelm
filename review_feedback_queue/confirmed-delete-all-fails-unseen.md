# A confirmed Delete all that fails shows nothing on screen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

To free a full disk, the user presses Delete all in Trash and confirms. The dialog closes as if it worked. If a host
then refuses a folder, because a session still uses it, or does not answer, nothing appears: no message, no badge, no
color on the button. The count simply stays. Only hovering over the Trash button or opening Trash again tells the user
that some checkouts were not deleted.

## Details

The question's answer closes the dialog once the requests are sent
(`crates/gui/farhelm-gui/src/trash/dialog.rs:228-234`). The outcomes come later to `TrashButton::deleted`
(`trash.rs:675-712`), which only stores a notice. `has_refusals` (`trash/listing.rs:582-586`) is used only in the
button's help (`:622`). `TrashButton::render` (`trash.rs:755-833`) draws the same icon and count either way, and the
name a screen reader gets leaves the failure out.

The window does not announce it as a failed action either (`session_list/outcome.rs:118` lists it among work shown
elsewhere), and the bell covers only background removals that got stuck (`crates/farhelm-helm/src/notices.rs:476-525`).

A fix shows a notice such as "Some trashed checkouts on build-box weren't deleted" with Open Trash when a bulk delete
ends with refusals, or puts a visible warning mark on the button and in its accessible name.

Confidence: confirmed from source.

Suggested bucket: `high`. A confirmed bulk action fails almost silently, on an ordinary route.

Possible cover: `R-WC0GZ` specifies the hover help and the next opening of Trash, without saying that this is enough or
why. `R-0GZCQ` requires failed operations to show an actionable error, and dialogs not to close as though a failed
operation had succeeded. `trash-help-cuts-off-failure-sentence.md` is about that hover help being cut.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
