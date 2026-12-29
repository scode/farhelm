# Ctrl+C silently misses the running turn when a steer rejection beats the stop to the supervisor

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

During a running Codex turn, pressing Ctrl+C just after sending a message can leave work running while the app acts as
though it asked the turn to stop.

## Details

Review codex-5/l3 at 88d4fd3346988017f7e2ef337539e8392c5fb834

At crates/gui/farhelm-gui/src/direct_agent/view.rs:5140-47,5166-87,5320-26 an in-flight steer gets a prompt stop with
the displayed turn as fallback. Lines 5413-26 set stopping for that turn and 4894-98 then block more steering. In
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:623-31,653-57 a refused steer leaves the submission slot
without entering turn.prompts. If refusal wins before the stop is processed but the GUI still awaits the private
refusal, 922-40 falls through to input_turn (307-13) and silently returns. The displayed turn remains active. Compare
the opposite order tested in ctrl_c_stops_the_turn_before_the_steer_answer. R-ATSYP expects Ctrl+C to stop the shown
turn. For Steer with an open turn, send StopTarget::Turn for Ctrl+C directly, keeping Escape's prompt semantics.
Synthesis comparison: codex-4 l3 starts with an interrupt that reached Codex. Here no interrupt was submitted.
view.rs:3901-04 processes PromptRefused without clearing the turn's stopping state, which 4148 retains while the same
turn remains open. A later fresh press can target the turn at 5320-28 after the returned draft has been cleared. The
existing stop-before-reply test (codex/tests.rs:729-761) checks only the other ordering.

Suggested bucket: high, a stop can silently fail during continued work. Confidence: confirmed by source, no execution.

Possible coverage: R-HCKBW makes a stale prompt-only stop inert, but this key also targets the still-live turn.
