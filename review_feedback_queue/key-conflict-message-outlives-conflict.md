# "You entered two different Tensorlake keys" stays after the user resolves the conflict

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Closing Settings with a different new key typed in each of the two key forms shows a red message asking you to pick one.
If you do so by deleting or correcting the text in a field, the message stays although there is no longer a conflict.
With the Credentials field emptied, nothing on that page can remove it.

## Details

Bucket: `other`. A misleading message; the draft handling is right and no key is chosen for the user.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-4/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-MBG7X (CONTRACT/settings-and-preferences.md) says two different keys leave Settings open
on Credentials with a message, not how long it stays.

Location: `crates/gui/farhelm-gui/src/settings.rs:1971`.

reveal_key_conflict sets key_conflict (crates/gui/farhelm-gui/src/settings/editing.rs:993) and the Credentials page
draws the message whenever the flag is set (settings.rs:1971). The flag is cleared only by discard_page
(crates/gui/farhelm-gui/src/settings/editing.rs:733), start_loop (editing.rs:835) and a configuration import
(settings.rs:2047). An edit of either field does not clear it, nor does the form's Clear, which also empties its typed
key (crates/gui/farhelm-gui/src/settings/tensorlake_key.rs, clear()). page_answers offers Save and Discard only while
the page has a dirty form. The state can be recomputed at any time by keys_disagree() (editing.rs:987), which render
does not ask.

Route: type key A in Tensorlake and key B in Credentials, Close, Save, then delete the text in the Credentials field.
The message goes only after a Save or Discard on some other page, the closing question's Save, or reopening Settings.

How to verify: extend closing_with_two_different_key_drafts_never_chooses_one
(crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs:294) by emptying the Credentials field and asserting
settings-key-conflict is gone; the test ends once the message shows.

Fix: draw the message only while the flag is set and the two drafts still disagree.

Confidence: confirmed from source, not run.

Possible cover: the close rules in CONTRACT/settings-and-preferences.md:422 say two different keys leave Settings open
on Credentials with a message, not how long it stays.
