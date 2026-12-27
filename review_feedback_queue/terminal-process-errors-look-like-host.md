# Delete, create and tab errors call an internal process a host and show ids

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

One of a session's terminals hangs. The user presses Delete and reads "this session's terminal host at PATH.sock cannot
be read (...), so Farhelm cannot tell whether the session's main program or a terminal tab is running there, so nothing
was deleted. Check the session and try again." In Farhelm a host is a machine, so this sounds as if the machine had a
problem, while its other sessions work. There is nothing to check, and trying again gives the same answer for as long as
the process hangs.

Other errors of this kind name a tab or a session by a long id that the app shows nowhere. After a failed start, the
launcher asks the user to delete session ID, "kept as a launching record".

## Details

Bucket: `other`. The states are rare and nothing is lost, but the text is all the user has to go on.

All paths are under `crates/farhelm-supervisor/src/service/`:

- `session_hosts.rs:996` (`untold`): the socket path, and "terminal tab ID's host". The next arm's comment says "No tab
  id: the app hides this tab and never shows ids"; - `session_hosts.rs:750` and `819`: another terminal's tag, printed
  as a Rust debug value; - `handlers.rs:1321`: appends "Check the session and try again." to every such reason; -
  `handlers.rs:1494` to `1504`: "could not check this session's hosts", "killing process tree", "could not confirm that
  this session's terminal hosts ended"; - `core.rs`, around 12600: the failed create. `retain_unconfirmed_create` in the
  same file names the session by its title, because a bare id is accepted nowhere; - `core/host_tabs.rs:1018`: tab
  Close.

The helm and the window pass these texts on unchanged.

Fix: say "a background terminal process of this session does not respond" and never "host". Name sessions by title, and
leave tab ids and debug values out. Say that the session was kept. Advise another try only when the cause can pass
(`Unavailability::may_pass`), and otherwise name what helps, such as ending that process on the machine, with its number
when known. Keep the socket path for the log or the end of the message. The app's separate warning for a single
session's Delete addresses how to get past the refusal. It excludes bulk Delete and environment sessions.

Rules: R-S2AWK defines a host as a machine. R-0GZCQ asks for an actionable error. R-6GBV1 calls these processes and
their sockets an implementation detail. R-1P2ZG (`service/sweep/CONTRACT.md`) lists the states as a known gap and says
nothing about the words.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
