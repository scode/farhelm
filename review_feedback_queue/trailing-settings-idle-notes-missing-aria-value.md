# Settings idle-suspend and Tensorlake billing notes omit aria_value on Role::Label

Reviewed commit: 38236e9883e094f3b71fa5fce629ac85758738e7

## TLDR

Screen readers on macOS and Linux cannot read the billing and idle-timeout notes under Settings -> Hosts' auto-suspend
picker or Settings -> Tensorlake's creation switch, because both warning paragraphs expose only an accessible label and
omit the accessible value that AccessKit reads for static text labels (borderline `high`/`other`).

## Details

Bucket: `high` (borderline `high`/`other`). What keeps it in `high`: both nodes were explicitly added to expose billing
and idle-suspension disclosures to assistive technology on macOS and Linux (`R-R6TZG`), matching existing `Role::Label`
missing-`aria_value` accessibility findings in `high`. What would move it down to `other`: triage may treat
screen-reader-only omissions on Settings explanatory notes as `other` if the control labels and tooltips cover the
primary interaction.

From the trailing review of `2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00` (run
`c892217e-7277-435f-8406-07b33623bd35`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `settings-idle-help` and `tensorlake-usage-note` set `Role::Label` without `aria_value`

Reviewer record `auto-suspend-gui/f1` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/settings/choices.rs:144`.

- Reviewed commit: `38236e9883e094f3b71fa5fce629ac85758738e7`
- Suggested bucket: `high` (borderline `high`/`other`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In commit `38236e9883e094f3b71fa5fce629ac85758738e7`, two help/warning paragraphs were wired into the accessibility tree
with `Role::Label` and `.aria_label(...)` but without `.aria_value(...)`:

1. `crates/gui/farhelm-gui/src/settings/choices.rs:143-148` (`settings-idle-help`): wraps
   `choices::help(IDLE_AUTO_SUSPEND.help, cx)` (a bare `div().child(text.into())`) with
   `.id("settings-idle-help").role(Role::Label).aria_label(IDLE_AUTO_SUSPEND.help)`. The inline comment explicitly says
   the picker's short tooltip omits the billing warning and gives the full note its own accessible name.
2. `crates/gui/farhelm-gui/src/settings/tensorlake.rs:280-285` (`tensorlake-usage-note`): wraps
   `choices::help(USAGE_CREDITS_NOTE, cx)` with
   `.id("tensorlake-usage-note").role(Role::Label).aria_label(USAGE_CREDITS_NOTE)`.

As documented across the crate (`crates/gui/farhelm-gui/src/host_text.rs:491-494`,
`crates/gui/farhelm-gui/src/settings/card.rs:114-124`, `crates/gui/farhelm-gui/src/approvals/card.rs:617-620`,
`crates/gui/farhelm-gui/src/terminal/tunnels.rs:1001-1003,1087-1088`), AccessKit's macOS adapter reads the `value` of a
`Role::Label` and its Linux adapter derives the spoken name of a static `Role::Label` from `value`. In the same commit,
`crates/gui/farhelm-gui/src/hosts/setup.rs:470,487` handled this through `gpui::text!(id = ..., ...)` (whose
`node.value` is asserted in `crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs:957-969`), and
`crates/gui/farhelm-gui/src/settings/card.rs:115-124` (`card::help`) already sets `.aria_value(text.clone())`. By
contrast, `settings/tests.rs:2784` and `settings/tensorlake_tests.rs:525` only checked `node.label`, so the missing
`node.value` went uncaught.

This violates `CONTRACT/keyboard-focus.md` `R-R6TZG` ("Consent, warning and status text in the desktop app is available
to assistive technology").

How to verify: Inspect `frame(cx)` nodes for `settings-idle-help` and `tensorlake-usage-note` in `settings/tests.rs` and
`settings/tensorlake_tests.rs` and confirm `node.value` is `None` while `node.role == Some(Role::Label)`.

Fix: Add `.aria_value(IDLE_AUTO_SUSPEND.help)` to `settings-idle-help` in
`crates/gui/farhelm-gui/src/settings/choices.rs:144-148` and `.aria_value(USAGE_CREDITS_NOTE)` to
`tensorlake-usage-note` in `crates/gui/farhelm-gui/src/settings/tensorlake.rs:280-285` (or render through `card::help` /
`gpui::text!` while preserving `aria_label` and `HELP_LINE_HEIGHT`), and assert `node.value` in both unit tests.

### Provenance

Trailing code review of `2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00` (run
`c892217e-7277-435f-8406-07b33623bd35`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `auto-suspend-gui/f1` (finding), group `auto-suspend-gui`, findings log line 8
