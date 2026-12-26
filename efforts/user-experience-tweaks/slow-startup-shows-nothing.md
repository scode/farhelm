# While Farhelm waits at startup, nothing appears on screen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm does all its preparation before it opens a window. If the user's shell takes ten seconds to start, or the
background service has to be replaced after an update or doesn't answer, nothing appears in the meantime. The user can't
tell a slow start from a failed one. They click again or force the app to quit, and the wait begins again at the next
launch.

## Details

`run` first asks the login shell for its PATH, with a limit of 30 seconds (`crates/farhelm-desktop/src/lib.rs:201-203`,
`crates/farhelm-desktop/src/login_path.rs:19`). It then waits for the background service, including up to 35 seconds for
one that does not answer, 15 for stopping it and 35 for a new one (`crates/farhelm-desktop/src/lib.rs:655-698`), then up
to 30 seconds for the helm (`:729-734`) and 30 for this computer's connection (`:786-791`). The window opens only after
that (`:241`). None of these steps shows anything.

The same wait follows `Restart to update`: the window closes, and the new version goes through all of it before it
appears.

To verify, read that order, or start a development build with a shell file that sleeps.

Fix: after two or three seconds show a small window that says that Farhelm is starting and names the step, for example
waiting for your shell. The PATH has to be set while the program has a single thread (`:168-172`), so such a window has
to come from a helper process, or the lookup has to move into one.

Confidence: confirmed from source for the order and the limits. How long usual shells take, and what the Mac's Dock
shows meanwhile, was not observed.

Suggested bucket: `other`. It ends by itself, and a failure is explained. For people with slow shell files it returns at
every launch.

Possible cover: R-0Q0JE, R-H3HCV and R-GNYSX specify the lookup and its limit, and R-CDH7S and R-M2ZZ2 the other waits.
None says that waiting without a sign is accepted.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
