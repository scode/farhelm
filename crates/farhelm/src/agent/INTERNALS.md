# The agent CLI: internals

Rules for changing how the agent CLI produces its surface, beyond what its consumers can observe.

## Summary

- R-YJM85: The manual's verb list aligns into two columns only up to a 52-character usage; a longer verb's description
  follows it directly.

## Rules

### R-YJM85: Column alignment in the manual

Why: alignment pads every row to the widest one, and `create`'s full command line would otherwise spend a slice of the
manual's context budget on whitespace.

enforced_by: test:crates/farhelm/src/agent_instructions.rs::one_long_verb_does_not_widen_the_column_for_the_short_ones
