# "New session named X" in the quick switcher can open an old failed launch and drop the name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A launch from New failed after the user had moved on, and they left it alone. Later they open the quick switcher, type
"write docs" and press Enter on "New session named "write docs"". A launcher opens, but it is the old one, with its old
name, folder and error. The name just typed appears nowhere and nothing explains the swap. Someone who fixes the error
shown and presses Launch starts the old task instead of the new one.

## Details

`QuickSwitcher::pick_new` (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:835`) calls
`session_list::open_new`, then `entry::open_new_named` (`launcher/entry.rs:106-111`). That builds a draft with the name,
but `open_with` (`:134-145`) first calls `launch::open_returned` for a waiting New form and returns if one came back, so
the new draft is never used. The comment on `open_new_named` describes this as carried over from the old app. It also
happens after the failed launch's notice was dismissed, because the form is kept. Until pull request 6178 a failed
Clone, Replace with or Restart with came back here too; now only a New form does.

Fix: say in the returned launcher that it is the earlier launch that did not start and that the new name was not used,
or offer the named draft once the old one is settled. The switcher's row could also say that it will reopen the waiting
launch.

To verify, refuse a launch after the user moved on, then pick the row and read the Name field.

Confidence: confirmed from source. Suggested bucket: `other`; the user still has to press Launch, and the old name is
visible.

Possible cover: R-G2CDR has New bring back a waiting New form, because "a fresh draft for the same session and action
would hide the error the user has not seen". That covers which launcher opens, not the silent loss of the name. R-NS099
says that picking the row "opens New with that name". Pull request 6178 reworked this code and kept the behavior for
New.

Found by the whole-product user-experience review. Source reading only; nothing was run.
