# A new terminal tab whose shell fails after a quarter of a second vanishes without a reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If the user's shell startup files end the shell, for example because they start a program that is not installed on that
host, every new terminal tab fails. When the shell dies almost at once, Farhelm says why and shows its last words. When
the startup files first load plugins or a version manager for half a second, the tab appears, may flash some text, and
is gone. No message, notice or output is left, and every retry does the same. The user concludes that Farhelm's
terminals are broken and has nothing to go on.

## Details

Bucket: `other`. It needs a failing startup file, and the agent is unaffected. For the user who has one, every tab fails
without explanation.

Location: `settled_host_tab` (`crates/farhelm-supervisor/src/service/core/host_tabs.rs:790`) watches a new shell for
`TAB_LAUNCH_SETTLE`, 250 ms (`service/terminals.rs:30`). A shell dead by then refuses the open with its last words
(`host_tabs.rs`, the refusal around `:554`). One that dies later is closed automatically by `try_close_tab`
(`service/core.rs:15821`), which discards its screen and only logs the end. The app drops the tab silently.

The constant's comment assumes that "a shell that cannot start is gone in microseconds". Tabs run the user's startup
files, which can take much longer to reach the line that fails. The comment on `tab_scope_prefix` (`core.rs:15665`)
names the same hole for another cause: a tab that "dies too late to be reported and closes without a message".

How to verify: read the code above. A test would use a shell that sleeps for a second, prints an error and exits with 1,
and would see the tab opened and then gone with nothing reported. Existing end-to-end tests in
`crates/farhelm/tests/e2e/host_tabs.rs` cover the immediate death and the silent removal, not this case.

Fix: when a tab's shell exits with a failure soon after opening and the user has typed nothing into it, treat it as a
failed open. Show its last words on the session, as the early refusal does, or keep the tab open with them. Making the
first wait longer would slow down every open and still miss slower files.

Possible cover: R-X6VMT specifies the silent removal, because "a tab's shell exiting is the user being done with the
tab". That reason does not hold for a shell nobody could use yet. R-Y7VXX and R-KX4TH cover only a shell that dies
before the open completes. R-CEY1Z mentions "a new tab closing by itself" only for a failing systemd user manager.

Confidence: confirmed from source for the limit and the silence; how often startup files fail later than 250 ms is not
verified. From the whole-product user-experience review; four reviewers reported it.
