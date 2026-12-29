# An older saved choice can make /clear omit the currently confirmed Codex model and effort

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

Clearing a conversation can unexpectedly switch models when the current model is outside the picker and the session has
a previous saved selection.

## Details

Review codex-4/l11 at 88d4fd3346988017f7e2ef337539e8392c5fb834

crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2421-2425 (R-BWGME) requires current settings on clear, using
saved choices only when current evidence is missing. In
crates/farhelm-supervisor/src/direct_agent/codex/settings.rs:112-120,698-706,720-728 a valid unsolicited settings update
can establish a different active model without changing a saved pair. Discovery skips hidden rows (345-347). With a
completed list, trace open.rs:59-76 for a clear. settings.rs:374-383 chooses the active pair correctly but 398-405
returns before sending either field merely because a saved pair exists or the launch used exact overrides. The identical
active model passes through without that unrelated history. A differing reply can then replace the saved pair at
open.rs:309 and settings.rs:435-441. Distinguish current settings from saved menu selections when applying the catalog
check.

Suggested bucket: other. Conditional settings drift on clear with a fallback warning. Confidence: confirmed from source
for omitted overrides. Whether the provider chooses different defaults depends on configuration.

Possible coverage: R-A6JEC allows fallback on opening but does not require suppressing confirmed live settings because
of an unrelated saved choice.
