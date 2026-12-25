# The consent text for Grok and Antigravity hooks makes a promise that uninstalling breaks

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Before Farhelm installs its hooks for Grok or Antigravity, it says that they stay installed and that outside Farhelm
they "quietly do nothing". That holds only while the Farhelm program is there. After an uninstall the agent still runs a
hook whose program is gone.

## Details

Bucket: `other`. Uninstall now names the files and says how to delete them, so the user is told at the moment it
matters. Only the earlier promise is wrong.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, which added it to this file
after the rest had been triaged. The rest, that uninstall didn't mention the files at all, is settled in
`TRIAGE_OUTCOMES_ARCHIVE.md` under this file's name.

Location: `crates/gui/farhelm-gui/src/hook_setup.rs`, `consent()`

The sentence is "Outside Farhelm, {agent} still invokes them, and they quietly do nothing." The text that says which
file to delete (`removal()`) is in the same app, so it goes with the uninstall.

Two fixes are possible. The text can say that the hooks need Farhelm to stay installed and should be deleted when it is
uninstalled. Or the installed hook command can end quietly when the program is missing, with Antigravity's empty answer,
which would make the promise true. Confirmed from source. What Grok and Antigravity show when a hook's program is
missing is still unverified.
