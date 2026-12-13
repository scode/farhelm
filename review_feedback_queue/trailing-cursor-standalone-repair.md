# The Cursor repair hint leaves standalone command templates unusable

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

Following the advice for repairing a saved Cursor command can still leave it unable to launch alone.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `retire/r23`, log line 67, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/farhelm-helm/src/agent_requests.rs:3521-3528`

TLDR: Following the new advice to remove the Cursor declaration lets you save a formerly working command template, but
it still fails when launched alone. The command also needs its Farhelm argument marker removed, and any resume command
must be cleared.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. The new refusal tells the caller “For a command, omit --agent on
create or remove the saved agent type in the Templates dialog.” Its own examples at
agent_requests.rs:9114-9122,11562-11574,11615-11625,11653-11658 carry a standalone command with the required marker. GUI
templates/fields.rs:165-171 removes only the declaration and custom ID. Proto launcher.rs:686-716 checks placeholder
placement at save, so this still saves. Agent use assembles the command at helm agent_launch.rs:325-359 and
sessions.rs:2767-2774. Proto session_launch.rs:220-242 refuses the remaining marker or resume text without a
declaration. Suggest qualifying the refusal with the two edits needed for standalone use, and check the help against
that existing example. Preserve partial templates for stacking.

Bucket other.

Confidence confirmed by source only. Caveats: this is an incomplete remedy, not an admission bug. Another template or
draft may supply a suitable declaration. The later refusal explains the next correction.

possible_cover: related to r13 but distinct from editing a shortcut. proposed_drop: no. Basis: R-ZZXEG
crates/farhelm/src/agent/CONTRACT.md:644-645 requires “a refusal with a remedy” for a template write.

R-4Y697 CONTRACT/session-creation.md:104-105,444-448 requires the marker even for a type that adds no arguments and
refuses it without a declaration.

R-1EEKC CONTRACT/templates.md:420-423 and R-MDN9D helm launches/CONTRACT.md:492-496 expressly defer assembled checks to
launch. No data loss or security impact established. Cross-check: GUI templates/editor.rs:515-517 calls Field::remove.
Proto session_launch.rs:185 calls validate_stored on the assembled command. Proto launcher.rs:1867-1909 tests
replacement by another declaration, while helm templates.rs:281-294 repairs the structured template and deletes the
command one. Neither verifies standalone use after following the removal advice. The distinction is between making a
definition savable and restoring its former standalone use. Additional source check:
crates/farhelm-helm/src/sessions_tests.rs:5092-5108 explicitly describes “Removing its declaration and correcting its
placeholders” and provides a successful command fixture without the marker or resume text. This illustrates the complete
remedy and does not test the incomplete hint. No change to severity.

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions and templates through the same retired-agent handling
as Cursor. During triage, check whether this finding applies to Grok (old) as well and widen the outcome if so.
