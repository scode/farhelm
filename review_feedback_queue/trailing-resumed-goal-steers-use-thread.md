# Resumed goal steers use thread media support even when an early reroute was lost

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

A recording or image sent into work already running at resume can be sent as native media to a model whose support
Farhelm has never confirmed.

## Details

Review codex-4/l4 at 88d4fd3346988017f7e2ef337539e8392c5fb834 introduced the capability selection. The path became
reachable with 0fcde06d911de46b735b07c786aebe2ddb8c9473 (#7000). Synthesis adds the full hash to distinguish the resume
caller from the original capability selection.

In crates/farhelm-supervisor/src/direct_agent/codex/, open.rs:200-206 restores only the early goal ID and
settings.rs:432 resets the reroute. open.rs:545-571 covers this exact lost reroute for context only.
settings.rs:478-494,579-586,853 use thread defaults for steering and advertise audio despite context_interrupted.
crates/gui/farhelm-gui/src/direct_agent/view.rs:4890-4915 allows the send. input.rs:486-500 uses the same stale evidence
to build turn/steer. Violates R-H7VBZ and R-HCKBW. Extend the existing early-goal test's expectations to media. Keep
steering capabilities unknown until a matching route is established, including across adoption, or retain the early
reroute. Leave new starts independent.

Suggested bucket: other. Incorrect media dispatch on an unusual resume, with no demonstrated loss. Confidence: confirmed
by source for the dispatch decision. Provider response unobserved.

Possible coverage: context rules address the meter only.
