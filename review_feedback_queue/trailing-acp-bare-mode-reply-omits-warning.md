# Bare {} SetConfig reply to a user mode switch emits no warning

Reviewed commit: 171c1d10761252263a8a5484a87537bc1382f8c1

## TLDR

When you switch a direct agent's permission mode mid-session and the agent answers `session/set_config_option` with an
empty `{}` (omitting `configOptions`), Farhelm neither updates the displayed mode (for non-unrestricted modes) nor warns
you that the agent failed to confirm which mode is active. By contrast, a reply that includes `configOptions` with
`mode` missing `currentValue` does emit a warning.

## Details

Bucket: `other`. A well-behaved ACP agent includes `configOptions` in `SetSessionConfigOptionResponse`, and even on a
bare `{}` reply Farhelm does not show a safer mode than reality (unrestricted switches still latch YOLO;
non-unrestricted switches do not clear an unrestricted display).

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `None if is_mode` in `Call::SetConfig` skips `missing_mode_warning` when `!startup`

Reviewer record `antigravity-acp-mode-config/l1` (finding, log line 3); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3421`.

- Reviewed commit: `171c1d10761252263a8a5484a87537bc1382f8c1`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/farhelm-supervisor/src/direct_agent/acp.rs:3421-3429`, the `Ok(result)` arm for `Call::SetConfig` handles
`result.config_options == None` when `is_mode` is true:

```rust
None if is_mode => {
    if startup {
        // A successful RPC supersedes even an
        // earlier report of an asking mode.
        self.state.meta.current_mode = None;
    } else if let Some(switch) = requested_mode {
        self.assume_unrestricted_switch(switch);
    }
}
```

For `startup` (`Guarded`), lines 3467-3470 compensate for bypassing `setting_not_taken` by emitting
`self.unconfirmed_mode_warning(&value)` (`Self::missing_mode_warning(&value)`) before `guard_not_applied` fails setup.
For `!startup` (a user-initiated `SetMode` or `SetConfigOption` on `mode`), nothing emits a warning:

1. For a non-unrestricted mode (for example switching from `default` to `auto` or `plan`, or from `yolo` to `auto`),
   `assume_unrestricted_switch` returns `false`, `self.state.meta.current_mode` stays unchanged, and no notice is
   emitted, so the user's switch appears silently ignored.
2. For an unrestricted mode (for example `yolo`), `assume_unrestricted_switch` conservatively sets `current_mode` and
   latches YOLO, still with no warning, whereas a reply listing `mode` without `currentValue` (`Some(options)` at lines
   3410-3419) emits `missing_mode_warning` through `setting_not_taken`.

This disagrees with `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-A6JEC` ("An answer to any setting change
(a launch's or a clear's setup step, or the user's own) that reports the option at another value, or omits the option or
the value, is a warning saying what the agent reports, and the session keeps what it reported") and `CONTRACT/global.md`
`R-0GZCQ`.

Caveat: If the agent already sent a `config_option_update` announcing the requested mode before replying `{}`,
`self.state.meta.current_mode` already matches `&value`; decide whether to warn on any unsuperseded bare `{}` reply for
`mode` (matching the reply-level contract in `R-A6JEC` and `unstated`) or only when the active mode was not confirmed to
match `value`.

How to verify: Inspect `crates/farhelm-supervisor/src/direct_agent/acp.rs:3400-3475` and
`crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:1801-1806`
(`bare_user_mode_replies_do_not_guess_other_switches`) and `1640-1657`
(`both_mode_inputs_latch_on_unrestricted_switches`, which checks `missing_mode_warning` for `unstated`/`withdrawn` but
not `bare`).

Fix: In the `None if is_mode` arm when `!startup` and `accepted` (`requested_mode.is_some()`), emit
`out.notice(NoticeKind::Warning, Self::missing_mode_warning(&value))` (aligning with `unstated` and
`setting_not_taken`).

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `antigravity-acp-mode-config/l1` (finding), group `antigravity-acp-mode-config`, findings log line 3
