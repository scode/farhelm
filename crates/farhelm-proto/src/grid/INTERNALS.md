# Grid streams: internals

Rules for changing the grid format's golden fixtures.

## Summary

- R-S12KR: Binary grid fixtures pair bytes with JSON descriptions (fixed-seed corpus, malformed records); there is no
  tolerated binary category within the locked protocol version.

## Rules

### R-S12KR: Binary fixtures

The proto crate's tests validate every fixture, input fixtures and refusals included, and fail when checked-in bytes
drift from the encoder. The GUI's grid model replays every accepted output fixture, read in place rather than copied, so
it can never be checked against a stale corpus.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::binary_fixtures_match_the_rust_encoder_and_refusal_premises,
test:crates/farhelm-proto/src/grid_tests.rs::the_fixture_directory_holds_exactly_the_listed_fixtures,
test:crates/gui/farhelm-grid-model/tests/fixtures.rs::every_accepted_output_fixture_survives_the_model
