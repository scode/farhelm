# The configured dictation test passes if the sequence swallows F8 after disarming

Reviewed commit: 11e57bd21aa21efdb76d9599c54fe8d34e23d2fb

## TLDR

The test can miss a regression where the dictation shortcut dismisses template entry but never triggers dictation.

## Details

Review settings-2/l4 at 11e57bd21aa21efdb76d9599c54fe8d34e23d2fb

Under crates/gui/farhelm-gui/src/, templates/INTERNALS.md:341-352 cites this test for R-RQRZR's pass-through guarantee.
templates/armed_tests.rs:677-690 only checks F7 leaves capture armed, F8 ends it (322-329) and zero terminal input
(test_support.rs:1043-1049). Trace templates/armed.rs:377-381,386-390 and actions.rs:714-730,1256-1289. Ending capture
explicitly disarms it irrespective of whether the handler consumes the current key. Consuming the configured key after
ending instead of passing it through would skip actions.rs:1016 yet satisfy all those assertions. The Ctrl+C check
covers a different classification. Assert a voice-specific effect such as a fake microphone start or the expected
controller refusal. This is a coverage defect only, not a claim that the current handler swallows F8.

Suggested bucket: other, test coverage only. Confidence: confirmed through source.

Possible coverage: none
