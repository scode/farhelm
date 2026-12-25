# Tensorlake setup needs the tl command-line tool but does not say how to get it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A first-time user saves an API key, presses Create SSH key and gets a command that begins with 'tl sbx ssh keys add'.
They paste it into a terminal and read that the command is not found. Settings says only to run it where 'Tensorlake's
tl CLI is signed in'. Neither Settings nor Farhelm's docs say what that is, where to get it or how to sign in. The
dashboard, where the API key comes from, is not linked either.

## Details

The help texts are plain sentences without links: `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:293` for the
dashboard and `crates/gui/farhelm-gui/src/settings/tensorlake_ssh_key.rs:75-77` for the command. The only Tensorlake
link in the app's provider texts is the pricing page (`crates/gui/farhelm-gui/src/environment_ui.rs:410`). The docs
repeat the sentence without a link (`website/src/content/docs/docs/using/tensorlake-sandboxes.md:31-34`). R-DG6BQ makes
this command the only way to register the key, so every Tensorlake user meets it. The help also says 'the command below'
before any command exists.

To verify, read those strings. A fix links the dashboard's key page and Tensorlake's instructions for installing and
signing in to `tl`, in Settings and in the docs, and shows the registration sentence only when there is a command.

Confidence: confirmed from source.

Suggested bucket: `other`. It interrupts a first setup, but the tool can be found by searching.

Possible cover: R-DG6BQ specifies the command and its wording and does not accept the missing directions. The plans
`settings-links-at-control` and `sandbox-launcher-polish` add links into Settings, not to Tensorlake.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
