# Parked-session Escape test accepts a Stop for the wrong prompt

Reviewed commit: 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

## TLDR

A regression that sends Escape to the wrong message after switching away and back could pass the test intended to check
that behavior.

## Details

Review lifecycle-2/l6 at 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

crates/gui/farhelm-gui/src/terminal/set/tests.rs:9726-9743 says Escape should target "first". sent_prompts at 8935-8943
drains the actual SendPrompt, discarding its ID. The post-return check at 9787-9800 accepts any prompt_id. There is no
host response to establish which message was targeted. Retain the delivered SendPrompt ID via sent_inputs at 8914 and
compare it with the Stop target. Preserve the existing check for no input before presentation. R-DBDAA requires naming
the displayed target. Other direct-agent tests exercise prompt IDs without this parking transition.

Suggested bucket: other, test coverage only. Confidence: confirmed by source, no runtime defect asserted.

Possible coverage: none. Revised after confirming the input helper drops the ID and the fake does not settle the stop.
