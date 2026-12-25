# An older Farhelm opened on newer data gives database numbers and no way out

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who goes back to an earlier Farhelm, which the website describes, or who opens an old copy of the app, gets an
alert and no window. The alert talks about database version numbers, or gives only an exit status. It does not say that
this copy is older than the data, that nothing is damaged, or that installing the newer version again fixes it. The
attempt also stops the background service that was running. Agents keep running, but the user can reach none of them, on
this computer or on remote ones.

## Details

The two refusals are at `crates/farhelm-helm/src/store.rs:6108-6111` and
`crates/farhelm-supervisor/src/store.rs:2858-2861`. Both read
`... has schema version N, but this build only understands version M; refusing to open it rather than risk misreading it`.
The helm's text reaches the alert whole (`crates/farhelm-desktop/src/lib.rs:741`, `:220`, `:1794-1828`). The
supervisor's text goes to `supervisor.log`, and the alert shows an exit status. That half is the queue entry
`supervisor-exit-reason-only-in-log.md`. Its planned fix quotes the sentence above, so the user would still not learn
what to do.

Order at startup: `plan_local_supervisor` (`crates/farhelm-desktop/src/lib.rs:958-973`) answers Replace when the app's
own supervisor runs another program. Startup checks that the older program runs at all, stops the newer supervisor and
starts the older one, which then refuses. A comment there says that a launch that would refuse anyway must not have
stopped the supervisor that was serving the user. The data version is not among the checks before the stop. The sessions
themselves survive (R-5519D).

The app cannot repair itself, because its updater starts only after startup has succeeded
(`crates/farhelm-desktop/src/lib.rs:277`). The helm's data version has changed in nearly every minor release so far, so
going back one minor release normally ends here.

To verify, read those paths, or give each store a database whose version is one higher and read the error.

Fix: before stopping anything, read the versions of both databases and refuse with one plain sentence, for example: this
Farhelm is older than the one that last used your data; your sessions and settings are untouched; install the latest
version with this command. Give both stores the same remedy, with the numbers as detail. The website's update page
(`website/src/content/docs/docs/using/update-and-uninstall.md:47-49`) offers `FARHELM_VERSION` with no caution. One
sentence there is the only help for releases that are already out.

Confidence: confirmed from source for the texts, their route to the alert and the order of the steps. Which of the two
alerts appears depends on the pair of releases.

Suggested bucket: `high`. The app does not open at all and nothing names the way out, but only for people who go back a
version. It is not `highest`: the data is refused, not damaged, and deleting it would be the user's own guess.

Possible cover: R-K25S1, R-14F9Q and R-X436N make downgrades unsupported or one-way, and none accepts an alert without a
remedy. R-0GZCQ asks for a concrete, actionable error. `older-supervisor-says-database-needs-upgrade.md` is about
another wrong message, for a supervisor started by hand beside a newer one.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
