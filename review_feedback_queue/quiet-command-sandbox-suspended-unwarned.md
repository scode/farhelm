# The auto-suspend help does not say that a quiet command in the main terminal counts as idle

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts a long training run or test suite in a sandbox session's main terminal. It writes to a file and prints
nothing. The help beside the auto-suspend setting says that commands in extra shell tabs do not keep the sandbox awake,
so they take the main terminal to be safe. The session turns Idle a few seconds after the output stops, and 30 minutes
later the sandbox is frozen. In the morning the job has done half an hour of work.

## Details

`generic_reading` (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:462`) reads a plain command or shell as
idle after a few unchanged screens, and Idle allows suspension
(`crates/farhelm-helm/src/environment/auto_suspend.rs:26-35`). The help is `IDLE_AUTO_SUSPEND`
(`crates/gui/farhelm-gui/src/environment_ui.rs:1679-1690`), and the docs name only extra shell tabs as well
(`website/src/content/docs/docs/using/tensorlake-sandboxes.md:236-242`).

To verify, read the two texts beside the reading. A fix is one sentence in both: a session whose terminal shows no new
output counts as idle even if a program is still running, so turn the timer off for long quiet jobs.

Confidence: confirmed from source.

Suggested bucket: `other`. Nothing is destroyed, Resume continues the job, and the remedy is wording.

Possible cover: R-0AT2H accepts that 'a quiet active session can still freeze'. It does not accept leaving the user
untold: its sentence about disclosure asks only for the warning about shell tabs.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
