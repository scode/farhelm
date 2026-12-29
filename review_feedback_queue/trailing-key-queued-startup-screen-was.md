# A key queued after a startup screen was captured can give that screen a new activity time

Reviewed commit: e026edce81ed4784e44ffdc3179937b92279b7f0

## TLDR

Typing during Restart can make old startup output look like fresh work even when the key produces no output.

## Details

Review lifecycle-7/l8 at e026edce81ed4784e44ffdc3179937b92279b7f0

Static ordering under crates/farhelm-supervisor/src/service. Take a restarting terminal already sampled as Working by
change counting, with a changed startup frame and no resize or idle. ticker.rs:1844 captures the text before :1864
acquires the activity lock. In between, connection.rs:518-534 via ticker.rs:741-757 can queue input, clear
restart_settling and arm publish_next_activity. The already captured frame now passes :835-853,882 and :290-298 as a
real change. :1877-1909 consumes the first-output flag and publishes a fresh timestamp even if the agent never writes
again. CONTRACT/session-status-row.md:885-895 excludes startup. service/status/CONTRACT.md:96-99,434-447 requires the
first activity after input. Preserve the settling state at capture or sequence the capture against input, making a
pre-input frame a baseline without consuming the next publication. Compare ticker.rs:6126-6160, where the frame spanning
input is unchanged.

Suggested bucket: other, wrong age and potentially delayed publication of genuine output. Confidence: confirmed source
ordering, timing not observed.

Possible coverage: misc-5/l9 shares the ordering but needs a resize and concerns idle-to-working classification. This
case needs neither, affects the Restart-specific age and immediate publication flag, and can share a fix. R-4WQD3
accepts gaps for undetected work, idle and supervisor reload, none required here.
