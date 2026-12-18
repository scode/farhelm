---
kind: changed
---

On Linux, restarting a session no longer makes a later Delete look through every process on the host. When Farhelm can
confirm cleanup through the session's systemd groups alone, Delete ends what they hold, as it already did for a session
never restarted, so programs that moved out of those groups can keep running.

Context for curation: earlier releases kept the whole-host process scan on Delete for a restarted session because a
Restart before 0.39.0 could move a session out of an old tmux terminal and leave tabs nothing listed any more. With the
upgrade floor at 0.39.0, whose update ended the old terminals, Delete no longer keeps that scan; an unscoped program an
old tab left that the 0.39.0 update could not attribute can now outlive Delete (an accepted gap). A session with no
terminal recorded, and any host without systemd scopes (macOS included), still gets the full scan. Whether the scan was
slow enough for anyone to notice is not measured; this may fit better in the folded full list than as a highlight.
