# Direct-agent streams: internals

How the direct-agent stream's types are tested.

## Summary

- R-BXCXR: Every message type has one sample per variant that encodes, decodes and round-trips; an exhaustive match in
  the tests fails to compile when a variant is added without one.

## Rules

### R-BXCXR: One sample per variant

The helm's attention hook keeps its own tag list for input messages and is held to the same rule by its own exhaustive
test.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::every_output_variant_is_covered,
test:crates/farhelm-proto/src/direct_agent/tests.rs::every_input_variant_round_trips,
test:crates/farhelm-helm/src/attention.rs::every_direct_agent_input_variant_has_a_known_tag
