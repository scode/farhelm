# Tunnel consent refusal inside warning omits aria_value needed by macOS assistive technology (R-R6TZG)

Reviewed commit: 22f84c4b71d7f15b181d626d50a799b202325de6

## TLDR

When saving tunnel consent fails inside the Mac tunnel warning dialog, the error message is missing the accessibility
value that macOS screen readers read for static text (and is no longer marked as an alert), so assistive technology
users may not hear why allowing tunnels failed.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tunnel consent refusal inside warning omits aria_value needed by macOS assistive technology (R-R6TZG)

Reviewer record `tunnels-notices-and-consent/f1` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/terminal/tunnels.rs:983`.

Reviewed commit: 22f84c4b71d7f15b181d626d50a799b202325de6 (reviewed at tip eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: When saving tunnel consent
fails inside the Mac tunnel warning dialog, the error message is missing the accessibility value that macOS screen
readers read for static text (and is no longer marked as an alert), so assistive technology users may not hear why
allowing tunnels failed. Details: Commit 22f84c4b (#5580) moved failed tunnel consent save reporting out of Settings'
tunnel failure line (which used choices::host_failure_line with Role::Alert,
crates/gui/farhelm-gui/src/settings/choices.rs:586-601) and out of the terminal tunnel notice (which used Role::Alert,
crates/gui/farhelm-gui/src/terminal/tunnels.rs:1136) into the tunnel warning dialog itself via refusal_line
(crates/gui/farhelm-gui/src/terminal/tunnels.rs:983-985):

fn refusal_line(reason: &HostText) -> HostSentence { HostSentence::new(CONSENT_REFUSAL_ID).host(reason) }

Prompt::reason (crates/gui/farhelm-gui/src/prompt.rs:924-932) renders that HostSentence inside a plain div with no role,
so the only accessibility node is HostSentence's own Role::Label (crates/gui/farhelm-gui/src/host_text.rs:990-995),
which sets aria_value ONLY when `.with_live_value()` is called.

Just 15 lines below refusal_line, consent_question (crates/gui/farhelm-gui/src/terminal/tunnels.rs:998-1001) and
HostSentence::with_live_value (crates/gui/farhelm-gui/src/host_text.rs:479-485) explicitly document why static Label
text in the Mac-only tunnel warning needs `.with_live_value()`:

- tunnels.rs:998-1001: "Give each paragraph its own label, including the value AccessKit uses for static text on the
  Mac."
- host_text.rs:479-481: "Give the label the same escaped words as its accessible name and value. AccessKit's macOS
  adapter reads the value, and its Linux adapter derives the spoken name of a Label from that value. This applies to
  static text too, such as the tunnel warning."
- tunnels.rs:1085-1087 (assert_accessible_warning) asserts `node.value.as_deref() == Some(text)` for every Role::Label
  in the tunnel warning.

Why it is wrong: Violates R-R6TZG ("Consent, warning and status text in the desktop app is available to assistive
technology"): the tunnel consent warning is Mac-only (R-6D9A7), and omitting `.with_live_value()` leaves node.value as
None on the refusal Label while also losing the Role::Alert semantics the refusal previously had in Settings and
Terminal. The new tests in settings/tests.rs, approvals/tunnel_tests.rs, direct_agent/tests.rs, and
terminal/attached/tests.rs only check `label`/`label_of` (node.label) rather than node.value or Role::Alert. Note:
supported by source analysis; no test was executed. Caveats: The refusal still exposes aria_label, so only AT adapters
that read AXValue/value on static text (specifically AccessKit's macOS adapter, as documented in host_text.rs:479-481)
or rely on an Alert role miss it. How to verify: Inspect the driver_nodes entry for element_id ==
Some("tunnel-consent-refused") after a refused consent save in any of the consent refusal tests and observe
`node.value == None` (and `node.role == Some(Role::Label)` with no Role::Alert ancestor). Fix: Add `.with_live_value()`
in `refusal_line` (crates/gui/farhelm-gui/src/terminal/tunnels.rs:984), and consider wrapping `Prompt::reason`
(crates/gui/farhelm-gui/src/prompt.rs:924-932) in `Role::Alert` (or exposing `with_live_value()` consistently for
fallible prompt refusals) and asserting `node.value` in tests.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tunnels-notices-and-consent/f1` (finding), group `tunnels-notices-and-consent`, findings log line 11
