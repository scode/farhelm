# With an old Muse, Farhelm never says that updating Muse would make Restart work

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm can follow conversations only in Muse 1.4.14 or newer. On a host with an older Muse, the session runs normally
but Restart never becomes available. The app says it becomes available after the first prompt, and a notification later
says to check a custom command or send feedback. Neither mentions the version, which is the one thing the user could
fix. The guide promises that Restart will explain why it cannot resume.

## Details

The requirement and the promise are in `website/src/content/docs/docs/agents/muse.md:41` and `:67-68`. The notification
is `hook_silent_text` (`crates/farhelm-supervisor/src/service/notifications.rs:203-253`), and the help of the greyed
button is built in `crates/gui/farhelm-gui/src/session_list/restart.rs:263-285` and `:355-377`. None of them names a
Muse version.

To verify, read these texts beside the guide. The behavior of an old Muse, that it starts and never reports, is taken
from the guide and from R-95QEF and was not observed.

Fix: add to the Muse notification and to the help, for example, "or update Muse: conversation tracking needs 1.4.14 or
newer". Farhelm does not need to look at the installed version for this.

Suggested bucket: other. The session works, and the missing Restart is announced. Confidence: confirmed from source for
the words.

Possible cover: R-95QEF (`CONTRACT/harness-muse.md`) says that for such a Muse "Restart explains why it is unavailable",
which these words do not do. R-YMM23 accepts not checking the version. R-RW2D3 accepts gaps in tracking for agents other
than Claude Code and Codex, and this is wrong advice about such a gap.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
