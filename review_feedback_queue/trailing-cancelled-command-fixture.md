# The mid-turn fake reports cancelled background work as completed

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

The test agent calls cancelled background work complete, masking the distinction in tests.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s13`, log line 58, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-fixtures/src/fake_acp.rs:548-557`

TLDR The test agent can report success for a background command stopped by an interrupt, so it cannot validate how
cancellation looks end to end. :410-421 transfers running commands on supersession. :485-495,529-536,612-614,636-638 a
cancelled wait sets the stop reason, but :551-557 unconditionally emits “completed” for every carried tool before
answering the prompt. acp.rs:2044-2050 removes such IDs before end_turn :1564-1572 can mark them cancelled.

R-7SXR6 CONTRACT/harness-antigravity.md:229-231 and spec-lore/HISTORY.md:1306-12 describe an ended command, specifically
“A `session/cancel` instead reported the command failed and ended its process.” Use a failed update or leave
cancellation for the driver, check a replacement that itself waits and is interrupted.

Bucket other, confirmed test-only mismatch.

possible_cover R-20YJ5 crates/CONTRACT.md:51-52 excludes fixtures from shipment. The existing end-to-end case checks
ordinary completion only and the later 453f7e5eeff9b78ed802ad2599ef2cdb984493b8 cancellation test feeds the driver
directly. proposed_drop false. Synthesis f677bd92fbe8e8a2e05117c293808c31e9ce5f61: fixture
fake_acp.rs:45-54,410-422,529-557,605-621 retains this behavior. Supervisor acp.rs:2146-2148 consumes explicit
completions before :1654-1662. acp/tests.rs:1754-1775 directly checks the missing-update fallback with one call. It
neither validates the fake's parity nor relies on this incorrect outcome. Test realism limitation only, not a failure of
that test or evidence about a shipped agent. Other retained, proposed_drop false.
