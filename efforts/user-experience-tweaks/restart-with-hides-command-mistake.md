# Restart with hides what is wrong with an edited command or resume command

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens "Restart with…" on a session started from a command line, edits the resume command and drops a required
placeholder. Pressing Restart says "Restart error. Correct the command before restarting". No field is marked and no
reason appears. The message blames the command even when the mistake is in the separate Resume command field. New
answers the same mistake with the field's name and the exact rule.

## Details

`restart_refusal` (`crates/gui/farhelm-gui/src/launcher/request.rs:474-479`) throws away the error from
`CommandLaunch::validate` and returns fixed text. `launch_refusal` shows that error for New, Clone and Replace with
(`request.rs:390-393`), but returns earlier for Restart with. The errors name the field and the rule, for example that
the resume command must hold `{farhelm_args}` once (`crates/farhelm-proto/src/session_launch.rs`, `validate` and
`validate_stored`).

`command_fields` (`crates/gui/farhelm-gui/src/launcher/view.rs:2360-2640`) draws no error beside either field, so the
exact reason appears nowhere in this mode.

To verify, read the two functions; `request_tests.rs` pins the fixed text for a wrongly quoted resume command. A fix
returns the validation error in `restart_refusal`, as the other modes do, and updates that test.

Possible cover: none. R-0GZCQ asks for a concrete, actionable error, which this falls short of.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
