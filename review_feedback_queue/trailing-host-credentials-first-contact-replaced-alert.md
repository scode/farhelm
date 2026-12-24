# Host credentials section falsely claims a host was "replaced or reinstalled" on ordinary first contact

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

If you open Host settings → Credentials for a newly added host before its first connection finishes, and the host then
connects and reports its ID for the first time, Farhelm shows a red alert falsely claiming "This host was replaced or
reinstalled while settings were open" (and "Saved and delivered before the host changed" if a save just completed).

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Host credentials section falsely claims the host was 'replaced or reinstalled' on ordinary first contact when identity transitions from None to Some

Reviewer record `copy-hosts-approvals-and-goldens/f4` (finding, log line 12); location:
`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:900`.

- Reviewed commit: `9236782a9d43bff28bef935e336314d2cd6887aa`
- Suggested bucket: other (false/alarming diagnostic message on a real but bounded first-contact race; no security or
  data-loss impact, and reopening Host settings resolves it).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:489-492`, `self.identity_changed` is set whenever
`view.identity != self.expected_identity`, which triggers both when an existing host's recorded identity changes
(`Some(a) -> Some(b)`, e.g., after Adopt/replacement) AND on ordinary first contact (`None -> Some(id)`), as exercised
by `a_save_refusal_keeps_the_instruction_to_reopen_after_first_contact`
(`crates/gui/farhelm-gui/src/hosts/settings/tests.rs:1868`) and
`first_contact_before_a_save_reply_keeps_the_confirmation` (`crates/gui/farhelm-gui/src/hosts/settings/tests.rs:1931`).

Introduced in `6add9ae0fa3031f713300ec3e064f2615a818e5d` and still present unchanged at
`9236782a9d43bff28bef935e336314d2cd6887aa` (after `#5692`), the error text at
`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:900` was rewritten from `"The host identity changed."` to
`"This host was replaced or reinstalled while settings were open."`, and the confirmed-save status at line `946` from
`"Your choices were saved. Delivery was confirmed for that save."` to `"Saved and delivered before the host changed."`.
On first contact (`self.expected_identity.is_none()`), the host was neither replaced nor reinstalled nor changed —
Farhelm simply learned its identity for the first time — so claiming it was replaced or reinstalled in a danger-styled
alert is false and unnecessarily alarming (especially given host-identity warnings are security-relevant).

How to verify: Inspect `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:259-261,489-492,895-950` and
`crates/gui/farhelm-gui/src/hosts/settings/tests.rs:1868-1940` at `9236782a9d43bff28bef935e336314d2cd6887aa`. Conclusion
is supported directly by source analysis.

Fix: Branch the wording on `self.expected_identity.is_none()` vs `Some(_)` — e.g., when `expected_identity` was `None`,
say "This host connected and reported its ID while settings were open." (and for a completed save, "Saved and delivered
before the host reported its ID."), reserving "This host was replaced or reinstalled while settings were open." for when
a previously known identity actually changed.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-hosts-approvals-and-goldens/f4` (finding), group `copy-hosts-approvals-and-goldens`, findings log line 12

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-hosts-manage-3/f1`, `gui-hosts-manage-4/f2`.

The Tunnels page has the same cause in milder words. `new()` (the store observer) and `settled()` in
`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs` set `identity_changed` whenever `view.identity` differs from the
identity at opening, so null to a first value counts the same as one value to another, and `outcome_lines` (about
line 384) draws a red 'Reopen Host settings to configure tunnels for the new host identity.' A fix should reword both
pages. Freezing the form is right on both (`R-VJ0D4`, `R-KRECB`, `R-1Z8ZE`: null matches only a still unknown identity).

The route is wider than a newly added host whose first connection has not finished. `EnsureHosts` entries and
`POST /api/hosts` insert the row without an identity (`crates/farhelm-helm/src/store.rs:8338`, `:9007`), and settings is
offered on every host in any phase (`crates/gui/farhelm-gui/src/hosts/offers.rs:311`, `:550`), so an offline host listed
this way can come online at any time while its settings are open. The helm's own errors were worded for this case: 'The
host identity changed.', with the doc 'including when first contact filled in a previously unknown identity'
(`store.rs:2582-2593`).

Tests: the credentials tests of first contact check only 'Reopen Host settings' in the alert and pin 'Saved and
delivered before the host changed.', so they do not catch the wrong words.
`tunnels_follow_pushes_until_edited_and_freeze_on_identity_change` says it covers adoption, but `reference_hosts` leaves
the entry's identity unset, so it moves from unknown to known and back; no Tunnels test replaces one known identity with
another. Add that case with the fix. Confirmed from source, not executed.
