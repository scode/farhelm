# A failed download does not say which file failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent prints three output files and the user clicks each one. One download fails and the line reads "Download failed:
host disconnected during download", with no file name. The others then finish without a word, because a success does not
replace a failure. The user has to compare Downloads with the terminal to find out which file is missing, and may fetch
the wrong one again.

## Details

`FileLinks::download` keeps any number of saves at once in a map. When one ends, its task calls `saved`
(`crates/gui/farhelm-gui/src/terminal/files/download.rs:145`) with the result and not the path, so the failure line
(`:171-176`) can only say "Download failed: " and the reason. The reasons do not name the file either. `copy_failed`
(`files/copy.rs:285`) has the same gap. `show` (`:184`) drops a success that finishes while a failure shows.

Fix: pass the path into `saved` and `copy_failed` and put the file's name in the sentence, as "Saved to …" does. To
verify, start two saves, fail one, finish the other, and read the line.

Confidence: confirmed from source. Suggested bucket: `other`: it needs overlapping transfers, and Downloads shows the
truth.

Possible cover: R-GJ3JZ (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`) accepts, with a reason, that a success
behind a failure is not shown. It does not mention the missing name, which is what makes the hidden success confusing.
`plans/queue/files-arrive-whole.md`, PR 10, names the file only in the notice for a user who moved to another session or
tab.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
