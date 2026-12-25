# Opening Farhelm from a terminal on a Mac gives all later sessions that terminal's variables

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens Farhelm from a terminal, for example with `open -a Farhelm`, while that terminal has variables set for one
project, such as an API key, `AWS_PROFILE` or an active Python environment. From then on every session and terminal tab
on that Mac has them, in every project. Quitting Farhelm and opening it from Spotlight does not help. If the user
deletes an `export ANTHROPIC_API_KEY=...` line from their startup file to go back to their subscription, a new terminal
window no longer has the key, but new Farhelm sessions still do. Nothing shows where it comes from.

## Details

Confidence: confirmed from source from the app's environment to the sessions. That `open` hands the terminal's
environment to the app is likely: the code says so for `open -n` (`crates/farhelm-desktop/src/lib.rs:1278-1287`,
R-NGYT5), and it was not run here. Suggested bucket: `other`, because the installer tells users to open the app from
Spotlight or the Applications folder, which gives a clean environment. When it happens, it is hard to find.

The app starts its background service with its own environment and removes only a handful of Farhelm variables
(`crates/farhelm-desktop/src/lib.rs:1409-1444`). The service keeps running after the app quits, and later app launches
reuse it. `host_child_env` (`crates/farhelm-supervisor/src/service/core/host_launch.rs:136-165`) copies the service's
whole environment to every agent and tab, sets the terminal variables, and removes the six names in `NOT_INHERITED`
(`host_launch.rs:108-115`). The login shell then runs on top. Startup files can add or replace a variable, but a line
deleted from them leaves the inherited value.

An update replaces the service. Restart to update opens the next app with `open -n`, which again passes the old app's
environment on, with only PATH corrected, so the values can survive that too.

How to verify: in a terminal, export a made-up variable, open the app from there with no service running, quit it, open
it from Spotlight, and print the variable in a new session.

Fix: on a Mac, start the service from a small known set (HOME, USER, LOGNAME, SHELL, TMPDIR, SSH_AUTH_SOCK, the language
variables and the like) and let the login shell supply the rest. Tests and development runs that rely on inherited
variables would need an explicit way to pass them.

Rules that might seem to cover it: R-C1KZ2 specifies that the service's environment is the first layer, and R-C9ZH7 says
that a reused service keeps its environment. Neither accepts this consequence. R-G7PC5 (startup file edits apply to the
next launch) and R-06JRG (as if connected over SSH) promise the opposite. The plan
`plans/queue/app-starts-and-explains.md`, PR 5, changes the same function but removes only the variables that identify a
Farhelm session.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
