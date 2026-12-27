# The first damaged message after a gap bypasses recovery and can strand a newly issued clear

Reviewed commit: 24177c057fedfea17ac33bf18eec9c4e53578356

## TLDR

After reconnecting across missing output, the very next clear can hang with all subsequent prompts waiting if its reply
is damaged.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l13` at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:467`.

Source only. An idle run can have a gap covering only stderr.
crates/farhelm-supervisor/src/direct_agent/runtime.rs:1198-1226 sets stdout skipping even then. With no intervening
stdout newline, a new clear can be requested and written (acp.rs:3132ff, runtime.rs:2272-2289). Its complete
newline-terminated but damaged first reply is dropped at runtime.rs:459-470 because is_whole_json_object requires
successful parsing. The new on_stdout_line path at 1100-1102 and acp.rs:5268-5302 never see it. No warning or clear
settlement follows. This does not depend on an inherited intent or its offset. Compare runtime/tests.rs:6726ff with
6336ff. Route a recognizable damaged envelope at this boundary to loss recovery, distinguishing a cut suffix from a
possible new message, without interpreting the fragment as a successful reply.

Suggested bucket: high because a clear and held prompts can wait indefinitely.

Confidence: confirmed in source for this ordering, no runtime observation.

Possible cover: R-2G0T3 at CONTRACT.md:1148-1150,1198-1206 and R-BWGME:1744 require whole-line handling and recovery.
The partial-line exception does not describe a fresh damaged line after a stderr-only gap.

Proposed drop: none
