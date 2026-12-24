# Holding Enter on Edit in Host settings submits the field it just opened

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A keyboard user who holds Enter slightly too long on Edit sees the destination or alias field open and shut again before
typing. For the destination, Farhelm also sends the old address to the helm as if it had been saved. On a host that owns
containers that send is refused, so an error appears for a change the user never made.

## Details

Bucket: `other`. A brief annoyance and a needless request. Restoring an old address needs an earlier change still
waiting after a timeout, and the user can enter the address again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-9K1CK covers questions and confirmations, not this field. An answer in another batch, on
an untouched destination save reverting a pending change, may be the same helm side effect by another route.

Location: `crates/gui/farhelm-gui/src/hosts/settings.rs:881-900`.

Edit activates on key-down (`activate_on_enter_or_space`, `crates/gui/farhelm-gui/src/components/mod.rs:478-497`,
ignores repeats itself) and `HostSettingsDialog::edit` (`settings.rs:947-967`) moves focus into the new field at the
next frame. The key's auto-repeat then lands in that field. `field_input` (`settings.rs:881-900`) builds it with
`DraftInput::new`, whose submit callback also runs for held repeats (`crates/gui/farhelm-gui/src/drafts.rs:217-219`,
236-245), so `save_field` runs on the untouched field. Alias: it closes as Cancel does. Destination: POST
/api/hosts/{id}/destination goes out with the stored value and the field closes on success; during a launch it shows a
'not started' line. Add host handles the same mechanism for an agent's request
(`crates/gui/farhelm-gui/src/hosts/add.rs:927-934`), and `TextInputEvent::Submitted` documents it
(`crates/gui/farhelm-gui/src/components/text_input.rs:216-227`). Focus starts on the destination's Edit when the dialog
opens.

Effect on the helm, from source: a live connection is not disturbed. reconfigured compares the destination with the row
the connection uses and finds no change (`crates/farhelm-helm/src/manager.rs:1767-1772`, 2290-2362), and the store
reports retargeted = false, so neither place claims nor a sign-in freeze are touched
(`crates/farhelm-helm/src/store.rs:9187-9216`). Two side effects remain. `podman::refuse_referenced_place` runs before
the comparison matters (`store.rs:9147-9148`), so a host that owns Podman resources refuses even its own address. And
the write joins the host's provisioning-lock queue (`crates/farhelm-helm/src/hosts.rs:1166`), so if an earlier
destination change by the user is still waiting there after a timed-out reply (R-MBSGY), this one lands after it and
restores the old address; that needs the user to cancel the refused field and hold Enter on Edit again while the run is
still going, so it is rare.

R-9K1CK covers questions and confirmations, not this field, so no rule is quoted as violated. No test in
`settings/tests.rs` sends a held Enter. Verify: send a held Enter key-down once the opened field is drawn and focused.
Fix: use `DraftInput::with_submit` and ignore held repeats; also closing an untouched destination without sending, as
the alias does, removes the side effects.

Confidence: confirmed by source, not observed running.
