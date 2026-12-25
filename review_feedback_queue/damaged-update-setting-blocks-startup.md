# A damaged file holding only the update setting keeps Farhelm from opening

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm keeps the automatic-updates choice and the date of an update failure in a small file. If that file is damaged,
or belongs to another user after a restore or a run with sudo, the whole app refuses to open. The alert shows a file
path and an internal error. It does not say that deleting the file is safe and only resets the update choice.

## Details

Startup rewrites the file once the helm is ready and gives up on any failure
(`crates/farhelm-desktop/src/lib.rs:793-799`). Reading fails on malformed content or on any error other than a missing
file (`crates/farhelm-desktop/src/state.rs:73-81`), and writing fails when the folder or the file can't be replaced
(`:115-139`). A comment gives the reason for the step: it removes device secrets that older versions stored there, and
it is meant to fail before the window opens.

The updater is milder about the same file. It treats one it can't read as updates off (R-NBFN5), but a damaged file
stops startup first.

To verify, read those places, or put broken JSON into `desktop-client.json` in a development build's state folder.

Fix: move an unreadable file aside, start with automatic updates off as R-NBFN5 asks, and show a notice. At the least
say in the alert that deleting the file resets only the update choice. Keep in mind that a file moved aside may still
hold an old device secret, so removing it may be better.

Confidence: confirmed from source.

Suggested bucket: `other`. The whole app is lost, but the file is replaced safely, so it takes an unusual event to
damage it.

Possible cover: R-NBFN5 covers how the updater reads the file and not this refusal. R-DCCV6 accepts failures from a
broken or full disk, which are not meant here.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
