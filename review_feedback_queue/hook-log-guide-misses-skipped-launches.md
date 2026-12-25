# The guide's troubleshooting step for Restart leads to a log that often does not exist

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When Restart stays unavailable, the guide's only troubleshooting step is to open the session's hook log on the host,
which is said to show whether hooks were added, skipped or failed, and why. Farhelm never writes there that hooks were
added or skipped. When no hook ran, there is usually no file at all. The guide also does not say how to find the session
ID that is the file's name. The user cannot tell whether they are looking in the wrong place or at the fault itself.

## Details

The text is in `website/src/content/docs/docs/how-it-works/agent-hook-injection.md:96-107`, "When something goes wrong".

Only two places write the file. The hook process writes about its own run (`crates/farhelm/src/hook.rs:958`), and the
supervisor writes whether it accepted or refused a report that arrived
(`crates/farhelm-supervisor/src/service/report_files.rs:330`). Whether hooks were added to a launch, or skipped and why,
goes only to the supervisor's own log (`service/core.rs:3390-3419`). A launch with hooks turned off, a helper file that
could not be written and an agent that ignored the hook therefore leave no line.

The file is named after the session's bare ID on its host (`hook_log_path`, `service/core.rs:3618`). The guide shows
`<session-id>` without saying where to get it. The custom agent contract page does give a usable name,
`$FARHELM_SESSION_ID`, which is set inside the session's terminals.

To verify, start a session with hooks turned off in a test state folder and look for its file.

Fix: write the added or skipped line, with its reason, to this file at launch, so that the guide becomes true. Otherwise
correct the guide: a missing file means the agent never ran Farhelm's hook, and the reason is in the supervisor's log.
In both cases say that `echo $FARHELM_SESSION_ID` in a terminal tab of the session prints the ID.

Suggested bucket: other. It affects people who are already troubleshooting. Confidence: confirmed from source.

Possible cover: none found. The sentence was not made wrong by a later change as far as the source shows, so this is not
ordinary staleness of the guide.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
