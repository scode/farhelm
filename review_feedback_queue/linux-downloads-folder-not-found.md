# On Linux without a configured Downloads folder, no file can be saved, and the message does not say why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a small Linux desktop that never set up the usual folders, the user clicks a file to download it and reads "Download
failed: native Downloads save is unavailable". Having a folder named Downloads in their home directory does not help.
Every download and every open fails like this, and nothing says that a folder setting is missing, so the feature seems
broken on Linux.

## Details

At startup the desktop app asks `dirs::download_dir()` (`crates/farhelm-desktop/src/lib.rs:720`). On Linux that reads
the DOWNLOAD entry of the user-dirs configuration and has no fallback. Without it the app sets up no saving at all, and
the helm answers "native Downloads save is unavailable" or "native file opening is unavailable"
(`crates/farhelm-helm/src/downloads.rs:174`, `:167`).

Fix: fall back to `Downloads` in the home directory and create it when needed, as saving already does for a configured
folder. Failing that, say that Farhelm could not find a Downloads folder and that `xdg-user-dirs-update` sets one. To
verify, follow the missing case from `lib.rs:720` to the refusal.

Confidence: confirmed from source for the path and the words; how many Linux desktops lack the entry is not known.
Suggested bucket: `other`. It affects a minority, but the feature is entirely missing for them.

Possible cover: none found. A comment at `lib.rs:720` says that an unavailable folder refuses a save, and gives no
reason. R-0GZCQ asks for a concrete, actionable error.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
