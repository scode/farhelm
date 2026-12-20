Check `tensorlake-sandboxes.md`, `stop-restart-resume.mdx` and `session-list.mdx` together. The distinction is who owns
the sandbox. Sessions on a session-owned Tensorlake host get Stop and suspend. Bulk Stop skips them and leaves them
marked, but still stops sessions on standalone Tensorlake hosts without suspending the host. It also skips sessions
whose host details Farhelm can't verify. If the host list is still loading or failed to load, bulk Stop is unavailable
even for ordinary hosts.
See `CONTRACT/destructive-consent.md` (R-X4PSX) and `CONTRACT/session-list.md` (R-RY01J).
