# With GROK_HOME set in the shell's startup file, Farhelm installs its hooks where Grok does not look

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps Grok's configuration in a folder of their own by setting GROK_HOME in their shell's startup file. They
accept Farhelm's offer to set up Restart for Grok. Farhelm writes its hook file into the default folder, where this Grok
never looks, and treats the setup as done. Restart never becomes available. The notification only asks for feedback, and
nothing names the folder that was used.

## Details

The hook folder is taken from the supervisor's own environment
(`crates/farhelm-supervisor/src/service/core.rs:6913-6925`). Farhelm starts sessions through the user's login shell,
which does read the startup file, so the two can differ. The comment on `setup_vendor_hooks` (near `core.rs:16555`)
knows this: the login shell can choose a different home later. A supervisor started as a service or by the desktop app
usually does not have the variable.

A successful write is recorded as installed, so the explanation of the greyed Restart falls back to the normal timing
(`crates/farhelm-proto/src/lib.rs`, near line 1170). The notification (`service/notifications.rs:227-240`) says that
Farhelm has not received the ID and asks for feedback. The Grok guide mentions a custom folder only for the case that
the supervisor has GROK_HOME set. The live tests set the variable for both sides and so do not meet the mismatch.

To verify, set GROK_HOME only in the login shell's startup file of a test account, accept the setup, start Grok and
submit a prompt.

Fix: name the file Farhelm wrote in the notification and in Restart's explanation for Grok, and say that Grok must read
that folder. Better, compare the folders in the step that already runs inside the login shell, and install there or
report the mismatch.

Suggested bucket: other. It needs a custom Grok folder, and Grok itself keeps working. Confidence: confirmed from
source, provided that the supervisor does not have the variable, which depends on how it was started.

Possible cover: R-4RW2Y specifies that the folder comes from the supervisor's own environment. It does not call the
mismatch accepted. R-RW2D3 accepts gaps in tracking for Grok, and this is a setup that is reported as done and cannot
work.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
