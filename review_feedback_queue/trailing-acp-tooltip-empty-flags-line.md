# Guarded Antigravity (ACP) tooltips show an empty 'Flags: ' line

Reviewed commit: d3fe68d45d4a568c0d24bd777a032611ca23cfa4

## TLDR

In the launcher and on session-row tooltips, hovering the permission badge for a Guarded Antigravity (ACP) session
appends a dangling empty 'Flags: ' paragraph because Guarded ACP sessions pass no permission flags.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### permission_help appends an empty 'Flags: ' paragraph for Guarded Antigravity (ACP) on launcher and session-row tooltips

Reviewer record `g23/f6` (finding); location: crates/gui/farhelm-gui/src/permission/words.rs:110-113 (commit d3fe68d45).

- **Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: Hovering Guarded permissions for Antigravity (ACP) in the launcher (segment, help button, composer search)
  or hovering a Guarded Antigravity (ACP) session's shield in the sidebar shows a broken, blank `Flags: ` paragraph with
  nothing after the colon.
- **Details**: Under `crates/farhelm-proto/src/launch/CONTRACT.md` `R-50PZM`,
  `LaunchHarness::AntigravityAcp.guarded_flags()` intentionally returns `&[]`
  (`crates/farhelm-proto/src/launch.rs:587-603`) because its Guarded mode is set over ACP rather than via CLI flags.
  Commit `d3fe68d45` added the `LaunchHarness::AntigravityAcp` arm to `guarded_mode` in
  `crates/gui/farhelm-gui/src/permission/words.rs:154-157` explaining that Guarded is set over the protocol, but left
  `permission_help` (`crates/gui/farhelm-gui/src/permission/words.rs:110-113`) unconditionally formatting `Flags: `:
  ```rust
  if permission == Some(LaunchPermission::Guarded) {
      help.push_str("\n\nFlags: ");
      help.push_str(&harness.guarded_flags().join(" "));
  }
  ```
  Because `guarded_flags()` is empty for `AntigravityAcp`,
  `permission_help(LaunchHarness::AntigravityAcp, Some(LaunchPermission::Guarded))` emits
  `"...\n\nFlags: \n\nFarhelm starts the agent..."`. This affects every caller of `permission_help`:
  1. `crates/gui/farhelm-gui/src/launcher/words.rs:42` -> `launcher/view/choices.rs:586` (Guarded segment hover help)
     and `launcher/search.rs:404` (`Permissions: Guarded` search row help).
  2. `crates/gui/farhelm-gui/src/launcher/view/choices.rs:645` (permission `?` help button).
  3. `crates/gui/farhelm-gui/src/session_list/row_marks.rs:199` (session row permission shield hover help and accessible
     description).
  - **How to verify**: Call
    `crate::permission::words::permission_help(LaunchHarness::AntigravityAcp, Some(LaunchPermission::Guarded))` and
    inspect the returned string; it contains `"\n\nFlags: \n\n"`.
  - **Fix**: In `crates/gui/farhelm-gui/src/permission/words.rs:110-113`, guard the `Flags:` paragraph on non-empty
    flags (`let flags = harness.guarded_flags(); if !flags.is_empty() { ... }`), and add a unit test asserting that
    `permission_help` omits `Flags:` for `LaunchHarness::AntigravityAcp` while keeping it for harnesses with CLI flags.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g23/f6` (finding, verified), group `g23-gui-launcher-sessions-settings`, findings log line 11
