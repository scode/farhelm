# A build step that runs out of time shows nothing from its log

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A package download stalls during a snapshot build. After 45 billed minutes the user reads 'the command did not finish
within 45 minutes'. A step that fails quickly shows the end of its log, but this one shows nothing from it, and the
sandbox that holds the log is deleted. Retry repeats the wait and the cost.

## Details

The scripts write to a log inside the sandbox and send its end only when they fail by themselves (`prelude` in
`crates/farhelm-helm/src/tensorlake/build_script.rs`). On a timeout the local ssh process is stopped and a fixed text is
returned (`capture_child`, `crates/farhelm-helm/src/provisioning/backend.rs:2433-2437`; `ShellFailure::TimedOut`,
`crates/farhelm-helm/src/tensorlake/shell.rs:48`). The sandbox is then removed. The limits are at
`crates/farhelm-helm/src/tensorlake/build.rs:176-191`.

To verify, read those places. A fix puts a slightly shorter limit inside the script, so that it ends through its own
failure path, or reads the end of the log with a second short command before the sandbox is removed.

Confidence: confirmed from source.

Suggested bucket: `other`. It is uncommon, but costly and unexplained.

Possible cover: R-B0VDK fixes the limits. Nothing accepts losing the log. The filter for rare glitches does not fit,
because a retry repeats the wait and the bill.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
