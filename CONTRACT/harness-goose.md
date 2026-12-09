+++
kind = "harness"
scope = "Goose: OpenRouter model suggestions, permission modes, persisted reporter extension, sub-agents may replace the resume target"
+++

# Goose

Goose's launch choices and the Goose-specific limits of conversation tracking. R-4DPD7 also covers Pi's and OMP's model
choice, which the three share. The cross-harness Restart promises are in the sessions-restart part.

## Summary

**Launch choices**

- R-4DPD7: Goose, Pi and OMP use their own configured model when none is chosen; explicit OpenRouter choices get seven
  suggestions (list in detail) plus literal custom IDs.
- R-K1R78: Goose offers thinking off/low/medium/high/max and modes yolo (preselected), approve, smart approve and chat;
  an omitted permission means YOLO and sets `GOOSE_MODE=auto`.

**Conversation tracking**

- R-WZ2W2: A Goose named start can report only when the conversation carries Farhelm's saved reporter; a named Goose
  Restart with clears the old capture in the relaunch (abort rules and accepted gap in detail).
- R-F0MC1: A native Goose sub-agent, or a nested Goose run inheriting the reporter, can replace the session's Resume
  target (accepted).

## Rules

### R-4DPD7: OpenRouter models for Goose, Pi and OMP

For an explicit OpenRouter choice, Farhelm suggests `z-ai/glm-5.3-flash`, `x-ai/grok-4.5`, `x-ai/grok-4.6`,
`z-ai/glm-5.3`, `openai/gpt-6-luna`, `openai/gpt-6.2-sol` and `openai/gpt-6.2-astra`. A literal custom OpenRouter ID
remains available after selecting one of these harnesses.

enforced_by: test:crates/farhelm-helm/src/launches.rs::goose_and_pi_compile_their_native_openrouter_contracts,
test:crates/farhelm-helm/src/launches.rs::omp_compiles_its_native_openrouter_contract_with_an_explicit_approval_mode

### R-K1R78: Goose thinking and modes

Goose requests `off`, `low`, `medium`, `high` or `max` thinking and offers `yolo` (preselected), `approve`,
`smart approve` and `chat` modes. An omitted Goose permission means YOLO and explicitly sets `GOOSE_MODE=auto`.

enforced_by: test:crates/farhelm-helm/src/launches.rs::goose_maps_every_permission_without_unsolicited_overrides,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_tl_reset_of_gooses_permission_launches_yolo

### R-WZ2W2: Goose named starts

Goose can report a named start when the selected conversation carries the reporter Farhelm saved when it started that
conversation. A named Goose Restart with clears the old capture in the relaunch, so plain Restart becomes available only
when Farhelm accepts the selected conversation's report. A definitive pre-spawn abort restores the old capture; an
ambiguous failure leaves it cleared.

Accepted gap: a Goose conversation started outside Farhelm has no such capture path.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_goose_restart_clears_live_capture_and_restores_it_on_definitive_failure,
review

### R-F0MC1: Goose sub-agents can replace the Resume target

An accepted exception to Restart resuming exactly the session's own conversation (R-3VMY2): Goose's reporter does not
tell a native Goose sub-agent, or a nested Goose run that inherits the reporter, from the session's foreground
conversation, so such a run can replace the session's Resume target.

enforced_by: review
