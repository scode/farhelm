# Linux sessions need the systemd user manager

On Linux, a new session, Restart and a new terminal tab are now refused when the host account's systemd user manager
does not work (R-CEY1Z, R-FNKWQ, `CONTRACT/process-cleanup.md`, `CONTRACT/hosts-supported-setup.md`). There is no
process-tree fallback for new launches anymore.

- The agent wrappers page, "What happens on Stop", still describes Linux hosts without a user manager. That case is left
  only for sessions an earlier release started there, until they are restarted.
- The page on stopping, restarting and resuming says a Restart of an idle session runs on one click. It can now also be
  refused for this reason, with nothing stopped.
- Running `farhelm supervisor run` by hand no longer gets a Linux host without a user manager working, and host setup no
  longer suggests it.
