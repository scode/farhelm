# Two parking tests can pass with focus outside the restored form

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The tests would miss a user returning to an open question and typing with focus elsewhere.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-5/l12` at `crates/gui/farhelm-gui/src/terminal/set/tests.rs:6704`.

crates/gui/farhelm-gui/src/terminal/set/tests.rs:6617-6632 promise focus after returning from another session. The
common check at :6679-6685,6701-6704 asserts only that the dock is drawn and question_input_state exists. That accessor
at crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:367-372 checks engagement and presence, never focus.
The generic harness at src/test_support.rs:107-112,308-310 and src/focus.rs:2337-2352 accepts any drawn focus with no
modal. Trace a handoff to the transcript instead of the text field. Both checks would still pass. Assert the text field
focus_handle is focused after return as :6277 already does in open_form. In the refused Submit case also check no
response was sent, since an incorrectly sent response would itself keep the stream parked.

Suggested bucket: other, coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
