# Blank resume commands in the compatibility rule

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

The detailed compatibility rule can still be read as requiring an explicit safety choice when an agent clears a saved
resume command.

## Details

Later partial fix. Manual, test, R-6W088 and R-ZZXEG summary now qualify nonblank resume commands. The R-ZZXEG detail
still makes a general refusal statement, referring to the narrower R-HC4R4. No blank-field reset established. See
`crates/farhelm/src/agent_instructions.rs` (render), `crates/farhelm/src/agent_instructions.rs`
(the_manual_asks_for_a_yolo_answer_with_a_templates_resume_command), `SHARED/running-sessions.md` (R-6W088: The
compatibility decision for what sessions hold), `crates/farhelm/src/agent/CONTRACT.md` (Summary, R-ZZXEG),
`crates/farhelm/src/agent/CONTRACT.md` (R-ZZXEG: What agents were taught).

### Evidence at the reviewed revision

Later partial fix. Manual, test, R-6W088 and R-ZZXEG summary now qualify nonblank resume commands. The R-ZZXEG detail
still makes a general refusal statement, referring to the narrower R-HC4R4. No blank-field reset established. See
`crates/farhelm/src/agent_instructions.rs` (render), `crates/farhelm/src/agent_instructions.rs`
(the_manual_asks_for_a_yolo_answer_with_a_templates_resume_command), `SHARED/running-sessions.md` (R-6W088: The
compatibility decision for what sessions hold), `crates/farhelm/src/agent/CONTRACT.md` (Summary, R-ZZXEG),
`crates/farhelm/src/agent/CONTRACT.md` (R-ZZXEG: What agents were taught).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l3` at `crates/farhelm/src/agent_instructions.rs:227`.

Correction after tracing l13. A blank field is accepted at edit time but is not an explicit reset. A subsequent agent
launch with that field still present must pass crates/farhelm-proto/src/session_launch.rs:231-243.
SHARED/running-sessions.md:44-47,180-182 and crates/farhelm/src/agent/CONTRACT.md:206-209,651-652 describe the refusal
without saying nonblank. Both cite the narrower exception in CONTRACT/agent-cli-launch.md:485-490.
crates/farhelm/src/agent_instructions.rs:227-229,689-699 teaches and tests the blanket requirement.
crates/farhelm/src/main.rs:1234-1238,2613-2616 passes the blank string,
crates/farhelm-helm/src/agent_requests.rs:3502-3515 only requires an answer for nonblank values, and :16060-16074
explicitly accepts a space. Qualify the guidance, assertion and compatibility statements together. Explicit reset is
distinct from omission, so no separate unset finding. Source only.

Suggested bucket: other, inaccurate guidance with no established user loss.

Confidence: confirmed.

Possible cover: R-HC4R4, R-6W088, R-ZZXEG.

Proposed drop: none.
