# Recent setup rows have new element ids

A recent setup's row in the session launcher is now identified by the setup it shows, `launcher-recent-<hash>`, instead
of by its position. The docs screenshot script for starting a session still names `launcher-recent-0` and
`launcher-recent-2`, so it stops finding those rows until it looks them up another way (the list options whose id starts
with `launcher-recent-`, in order). `launcher-recent-heading` and `launcher-recents` are fixed ids and did not change.

- Look at: `scripts/docs-shots/start-a-session.py`, R-WHFSN in `CONTRACT/launcher-composer.md`.
- Probably affects: the "Start a session" screenshots.
