# A stray file inside the app makes uninstall refuse without saying what to do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Uninstall refuses when anything the installer did not write is inside Farhelm.app. macOS itself can leave such a file
when someone looks inside the app in Finder. The user reads one technical line with two paths. It does not say that
nothing was removed, whether the file may be deleted, or that running uninstall again afterwards works.

## Details

The refusals come from `reject_unexpected_but_temporaries` (`crates/farhelm/src/uninstall/app.rs:117-142`),
`reject_unexpected` and the loop over `Versions` (`:222-228`), and pass unchanged through `ownership::inspect` to the
terminal. Only the installer's own temporary files are exempt, so a `.DS_Store` is not.

To verify, read those functions, or put a file into the `Contents` folder of a test bundle.

Fix: end the message with what to do, for example: nothing was removed; move the file out of the app if you want to keep
it, or delete it, then run uninstall again. Accepting a regular `.DS_Store`, as installer temporaries are accepted,
would remove the likeliest case.

Confidence: confirmed from source for the refusal and its words. That Finder creates such a file here is likely, not
observed.

Suggested bucket: `other`. A dead end on an uncommon route, and nothing is lost.

Possible cover: R-X6NCV specifies the refusal and R-K6457 asks for an actionable one. The guide on the website says to
fix what the message names and run it again.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
