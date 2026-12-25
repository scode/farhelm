# Adding a Mac whose Farhelm app is closed says to update it instead of opening it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has Farhelm on a Mac mini and wants to add it from their laptop. The mini was restarted and its app has not
been opened since. Add host says that remote setup, Update and uninstall are not supported on a Mac with the desktop app
installed, and to update Farhelm from the app there. They conclude that the Mac cannot be added, or find the app already
up to date and are stuck. If the app were open, Add host would have used it.

## Details

`parse_macos_reach_output` (`crates/farhelm-helm/src/provisioning/backend.rs:4353-4355`) has one sentence for setup,
Update and Uninstall. The search for a running supervisor comes first and accepts the app's own, and the website says
that such a Mac can be added. Nothing starts that supervisor at login (R-QG9WJ).

Verify: read the sentence and its callers. Fix: word it per action. For Add: 'The Farhelm app is installed on that Mac
but isn't running. Open it there, then add the host again.'

Suggested bucket: `other`, because there is a clear way forward, only it is not named.

Confidence: Confirmed from source for the text. That opening the app is enough follows from the rules and was not run.

Possible cover: R-5SQ6A requires the refusal and forbids suggesting that a supervisor be started by hand. It does not
forbid saying to open the app.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
