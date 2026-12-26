# Uninstall can sit silent for many seconds after the user confirms

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Once the user confirms, uninstall says nothing until it is finished. If Farhelm's background supervisor is slow to stop,
or another install is running, the terminal shows a bare cursor for many seconds. A person who has just agreed to a
deletion will think that it hangs and press Ctrl-C.

## Details

After the question (`crates/farhelm/src/uninstall.rs:164-178`) the next output is the whole report (`:210`). In between,
`lock_and_recheck` waits up to 5 seconds for the installation lock (`TERMINAL_LOCK_WAIT`,
`crates/farhelm-supervisor/src/installation/mod.rs:86`) and up to 15 seconds for each supervisor (`ORDERLY_STOP_GRACE`,
`crates/farhelm-supervisor/src/managed_supervisor.rs:61`), which may use up to 10 seconds to save its terminals.

Fix: print and flush one line before the stop, for example that Farhelm's background service is being stopped and that
this can take up to 15 seconds, and ignore a failed write. Nothing has been removed at that point, so this does not
conflict with the buffered removal report.

Confidence: confirmed from source for the silence and the limits. How often a stop takes several seconds was not
measured.

Suggested bucket: `other`. The wait is bounded and ends by itself.

Possible cover: R-CT0VR buffers progress so that a broken pipe cannot interrupt the removal. The waits come before it.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
