# A failed archive download ends the installer with a raw curl line and no advice

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The longest step of the install has no failure message of its own. The user sees a progress bar and then something like
`curl: (28) Operation timed out`, and has to guess whether Farhelm is half installed and what to do. On a very slow
connection the download is cut off after ten minutes while it is still moving, and each new attempt starts from zero, so
it never succeeds.

## Details

`scripts/install.sh:1050-1054` calls `curl_get` with no failure path, so the script simply ends. `curl_get` (`:269-279`)
allows 600 seconds for each attempt. The archives are retried three times, each time from the start. Unpacking (`:569`)
is equally bare, so a full disk shows only the line of the tool that failed.

The app archive of v0.47.0 is listed at about 36 MB, which needs roughly 60 kB per second for ten minutes. The app's
background updates run the same script and meet the same limit.

To verify, read those lines.

Fix: end each of these failures with a message saying that nothing was installed and to run the same command again, and
for a full disk to free space first. Replace the total time limit with a limit on stalling (`--speed-limit` with
`--speed-time`).

Confidence: confirmed from source for the missing message and the limits. The archive size was read from the release
listing by the reviewer.

Suggested bucket: `other`. Few connections stay that slow, and nothing installed is damaged.

Possible cover: R-DCCV6 accepts that a full disk is not recovered from. It does not accept a failure without words, and
it does not concern downloads.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
