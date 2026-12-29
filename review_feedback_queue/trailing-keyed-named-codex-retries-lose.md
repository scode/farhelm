# Keyed named Codex retries can lose access to an existing result after a template folder edit

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

An agent retrying a successful create after losing the reply can get a missing conversation error instead of the
original session ID.

## Details

Review codex-10/l3 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Source analysis only. Consider the same explicit host, key, named thread and template, edited only to point at another
valid folder. The first session still exists. crates/farhelm-helm/src/agent_requests.rs:2304-2348 calls approve_launch
before dispatching the key. Lines 2927-2935 require inspection in the new folder.
crates/farhelm-supervisor/src/service/core/resume_goal.rs:72-79,163,293-295 require a matching capture there. If the
thread is captured only in the original folder this fails before the target can compare the unchanged agent digest.
CONTRACT/agent-cli-launch.md:332-340 promises replay through template edits. This is a settled request, not an
interrupted launch. Check the existing template-edit retry test against this call order. After normal command approval
and YOLO checks, allow a lookup limited to settled results by key and digest before requiring fresh inspection for any
actual launch.

Suggested bucket: other, a narrow recovery failure without evidence of duplicate creation or lost work. Confidence:
confirmed by source.

Possible coverage: Codex-2 l2 reports a related current-admission check before keyed replay. Consolidate if its remedy
covers inspection as well. R-WAKXR and R-WS66A concern failed resolution or changed pending attempts. Both folders and
the template resolve here. R-93YG7 applies before opening a conversation, which returning a settled result does not do.

Revision: corrected the capture lookup line references against the range end. Synthesis:
crates/farhelm-helm/src/agent_requests.rs:10393-10445 exercises command templates, so the goal preflight never runs.
R-KA324 at crates/farhelm-supervisor/src/service/core/CONTRACT.md:477-480 explicitly distinguishes a settled replay from
opening the thread. R-MPB3Y preserves approval on retry.
