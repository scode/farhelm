# A failed update names an internal step and doesn't say whether Farhelm still works

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An update can stop halfway, for example because the disk is full. The message names a step in the installer's own terms,
gives the system's error, and always offers the same advice: run the installer again, which fails again. It does not
answer the user's first question, whether Farhelm still works. By design it does. A user who doesn't know that may
delete the app.

## Details

Every general failure goes through `fail`, which has two copies
(`crates/farhelm-supervisor/src/installation/install.rs:200-208` and `:310-318`). It joins a step name, such as
`flushing MacOS`, `replacing the forwarder` or `writing installer ownership metadata`, to the system's error and adds
`Re-run the installer to retry.`

Two cases mislead more. Failures that come after the new version is in place, such as removing old versions
(`:887-938`), still say that installing the app failed. When a file at `~/.local/bin/farhelm` can't be moved aside
(`:1137-1146`), the system's reason is dropped, and the text does not say that the app itself was installed.

To verify, read `fail` and its callers.

Fix: for a failed update add that Farhelm still opens. For a full disk say to free space first, and for a permission
error name the folder. Use separate words once the app is in place. Keep the step name as detail at the end.

Confidence: confirmed from source; nothing was run.

Suggested bucket: `other`. The failure is reported with the system's reason. What is missing is reassurance and useful
advice.

Possible cover: R-0GZCQ asks for concrete, actionable errors. R-T36TS says that running again finishes the job, and
R-DGQCS that a stopped update leaves a working app. R-DCCV6 accepts not recovering from a full disk; it says nothing
about the words.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
