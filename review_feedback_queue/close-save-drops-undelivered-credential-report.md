# Save and close loses the "couldn't deliver to host" report when a later save is refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You replace a token and also have an unsaved custom agent, then close Settings and answer Save. If the token is saved
but does not reach some hosts, and the custom agent is then refused, Settings shows only the custom agent's error. Once
you fix that and close again, Settings closes without pointing to the hosts still using the old token.

## Details

Bucket: `other`. Two failures must coincide, and the host itself still turns amber with the reason.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-MBG7X (CONTRACT/settings-and-preferences.md) also says 'The first failure keeps Settings
open and shows the affected page with its error', which explains the first screen but not the later silent close.

Location: `crates/gui/farhelm-gui/src/settings/editing.rs:910`.

SettingsDialog::loaded lists the credential editor before the custom agent editors
(crates/gui/farhelm-gui/src/settings/editing.rs:659-690), so the loop saves the credential first. edit_finished records
the missed hosts only in save_loop.has_delivery_warnings (editing.rs:917-922). When the next save is refused or fails
its own check, edit_finished drops the loop, and that flag with it, and reveals the custom agent's page
(editing.rs:923-935). The later close starts a new loop, or none, whose flag is false and whose delivery_generation
baseline is taken after the report (dispatch_edit, editing.rs:888; wait_to_close, editing.rs:1306-1312), so finish_loop
closes Settings (editing.rs:944-963). R-MBG7X says a credential replacement that missed hosts while Settings was closing
keeps it open on the Credentials overview; credentials.rs:289-291 says the generation exists to tell a fresh report from
one already seen, but this one counts as seen though its page was never shown. The lines stay on the overview if the
user opens that page before closing.

Verify: follow has_delivery_warnings through edit_finished's refusal arm. No test in
crates/gui/farhelm-gui/src/settings/credential_tests.rs combines a missed delivery with a later refusal.

A fix: remember on the dialog that a report has not been shown until the Credentials overview is drawn with it, and
check that in finish_loop and close_settled.

Confidence: confirmed by source; not run.

Possible cover: R-MBG7X also says 'The first failure keeps Settings open and shows the affected page with its error',
which explains the first screen but not the later silent close.
